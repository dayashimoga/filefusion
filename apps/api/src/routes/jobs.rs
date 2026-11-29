//! Job submission, polling, event streaming, and artifact download routes (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::Extension;
use axum::body::Body;
use axum::extract::{Multipart, Path as AxumPath, Query, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Json, Response};
use futures_util::stream::{self, Stream};
use serde::Deserialize;
use tokio::io::AsyncReadExt;

use crate::auth::AuthenticatedTenant;
use crate::jobs::{JobExecutionPayload, execute_background_job};
use crate::middleware::RequestId;
use crate::models::{
    ApiEnvelope, ApiErrorEnvelope, ApiKeyScope, JobCancelResponse, JobDetailResponse, JobStatus,
    JobSummary, SubmitJobRequest, SubmitJobResponse,
};
use crate::state::AppState;

/// Optional query filter for job listings.
#[derive(Debug, Deserialize)]
pub struct JobListQuery {
    /// Optional status filter (`queued`, `running`, `completed`, `failed`, `cancelled`).
    pub status: Option<JobStatus>,
}

/// Pure-Rust standard Base64 decoder.
pub fn decode_base64(s: &str) -> Result<Vec<u8>, &'static str> {
    let clean = s.trim();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for &b in clean.as_bytes() {
        if b == b'=' || b.is_ascii_whitespace() {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("Invalid base64 character"),
        } as u32;
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

/// Asynchronous job submission endpoint (`POST /api/v1/jobs`).
///
/// Accepts JSON body with inline base64 or empty data. Supports `Idempotency-Key` header.
#[utoipa::path(
    post,
    path = "/api/v1/jobs",
    request_body = SubmitJobRequest,
    responses(
        (status = 201, description = "Job accepted and queued for execution", body = ApiEnvelope<SubmitJobResponse>),
        (status = 200, description = "Idempotent hit: existing job returned", body = ApiEnvelope<SubmitJobResponse>),
        (status = 400, description = "Invalid payload or base64 decoding error", body = ApiErrorEnvelope),
        (status = 413, description = "Payload size exceeds server memory limit", body = ApiErrorEnvelope)
    ),
    tag = "Jobs"
)]
pub async fn submit_job_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    headers: HeaderMap,
    Json(payload): Json<SubmitJobRequest>,
) -> Response {
    // 1. Verify caller has write scope
    if !tenant.has_scope(ApiKeyScope::Write) {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-AUTH-FORBIDDEN",
            "Write scope required for job submission",
            "Authorization",
            Some("Use an API key with 'write' scope.".to_string()),
        );
        return (StatusCode::FORBIDDEN, Json(err_env)).into_response();
    }

    // 2. Verify tenant action whitelist
    if !tenant.can_execute_action(&payload.action) {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-AUTH-FORBIDDEN",
            format!(
                "Tenant '{}' is not authorized to execute action '{}'",
                tenant.tenant_id, payload.action
            ),
            "Authorization",
            Some("Request action whitelist expansion in tenant quota.".to_string()),
        );
        return (StatusCode::FORBIDDEN, Json(err_env)).into_response();
    }

    // 3. Check tenant active concurrent jobs quota
    let (active_jobs, storage_used) = state.job_registry.get_tenant_usage(&tenant.tenant_id).await;
    if active_jobs >= tenant.quota.max_active_jobs {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-RES-LIMIT-EXCEEDED",
            format!(
                "Tenant concurrent jobs quota exceeded ({}/{})",
                active_jobs, tenant.quota.max_active_jobs
            ),
            "ResourceLimits",
            Some("Wait for active jobs to complete or request higher quota tier.".to_string()),
        );
        return (StatusCode::TOO_MANY_REQUESTS, Json(err_env)).into_response();
    }

    let idempotency_key = headers.get("idempotency-key").and_then(|h| h.to_str().ok());

    let raw_bytes = match payload.data_base64.as_deref() {
        Some(b64) => match decode_base64(b64) {
            Ok(bytes) => bytes,
            Err(e) => {
                let err_env = ApiErrorEnvelope::new(
                    req_id.0,
                    "FF-ERR-IO-CORRUPT",
                    format!("Base64 decoding failed: {e}"),
                    "Validation",
                    Some("Ensure data_base64 contains valid standard base64 data.".to_string()),
                );
                return (StatusCode::BAD_REQUEST, Json(err_env)).into_response();
            }
        },
        None => Vec::new(),
    };

    // 4. Check tenant storage quota
    if storage_used.saturating_add(raw_bytes.len() as u64) > tenant.quota.max_storage_bytes {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-RES-LIMIT-EXCEEDED",
            format!(
                "Tenant storage quota exceeded (limit {} bytes)",
                tenant.quota.max_storage_bytes
            ),
            "ResourceLimits",
            Some("Clean up old artifacts or request storage quota expansion.".to_string()),
        );
        return (StatusCode::PAYLOAD_TOO_LARGE, Json(err_env)).into_response();
    }

    let max_bytes = state.config.max_memory_mb * 1024 * 1024;
    if raw_bytes.len() as u64 > max_bytes {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-RES-LIMIT-EXCEEDED",
            format!(
                "Payload size ({} bytes) exceeds server limit ({} MB)",
                raw_bytes.len(),
                state.config.max_memory_mb
            ),
            "ResourceLimits",
            Some("Reduce payload size or submit via streaming multipart endpoint.".to_string()),
        );
        return (StatusCode::PAYLOAD_TOO_LARGE, Json(err_env)).into_response();
    }

    let bytes_in = raw_bytes.len() as u64;
    let (record, is_hit) = state
        .job_registry
        .create_or_get_job(
            tenant.tenant_id,
            payload.action.clone(),
            payload.filename.clone(),
            bytes_in,
            idempotency_key,
        )
        .await;

    if is_hit {
        let response_body = SubmitJobResponse {
            job_id: record.id,
            status: record.status,
            message: Some("Existing job returned from idempotency key".to_string()),
            created_at: record.created_at,
            idempotent_hit: true,
        };
        return (
            StatusCode::OK,
            Json(ApiEnvelope::success(req_id.0, response_body)),
        )
            .into_response();
    }

    // Write input bytes to disk staging
    let staging_path = state
        .job_registry
        .staging_dir()
        .join(format!("{}_input_{}", record.id, payload.filename));

    if let Err(e) = tokio::fs::write(&staging_path, &raw_bytes).await {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-IO-WRITE",
            format!("Failed to stage input file to disk: {e}"),
            "Storage",
            Some("Check server storage availability and write permissions.".to_string()),
        );
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(err_env)).into_response();
    }

    let cancel_rx = record.cancel_tx.subscribe();
    let payload_spec = JobExecutionPayload {
        job_id: record.id.clone(),
        action: payload.action,
        filename: payload.filename,
        input_path: staging_path,
        options: payload.options,
    };
    let registry = Arc::clone(&state.job_registry);
    let job_manager = Arc::clone(&state.job_manager);

    // Spawn async background processing
    tokio::spawn(async move {
        execute_background_job(payload_spec, registry, job_manager, cancel_rx).await;
    });

    let response_body = SubmitJobResponse {
        job_id: record.id,
        status: record.status,
        message: Some("Job queued for execution".to_string()),
        created_at: record.created_at,
        idempotent_hit: false,
    };

    (
        StatusCode::CREATED,
        Json(ApiEnvelope::success(req_id.0, response_body)),
    )
        .into_response()
}

/// Chunked multipart streaming file upload endpoint (`POST /api/v1/jobs/upload`).
pub async fn upload_job_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if !tenant.has_scope(ApiKeyScope::Write) {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-AUTH-FORBIDDEN",
            "Write scope required for job upload",
            "Authorization",
            Some("Use an API key with 'write' scope.".to_string()),
        );
        return (StatusCode::FORBIDDEN, Json(err_env)).into_response();
    }

    let idempotency_key = headers.get("idempotency-key").and_then(|h| h.to_str().ok());

    let mut action = "compress".to_string();
    let mut filename = "unnamed.bin".to_string();
    let mut options: Option<serde_json::Value> = None;
    let mut staged_bytes: Vec<u8> = Vec::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let field_name = field.name().unwrap_or("").to_string();
        if field_name == "action" {
            if let Ok(text) = field.text().await {
                action = text;
            }
        } else if field_name == "options" {
            if let Ok(text) = field.text().await {
                options = serde_json::from_str(&text).ok();
            }
        } else if field_name == "file" {
            if let Some(f_name) = field.file_name() {
                filename = f_name.to_string();
            }
            if let Ok(bytes) = field.bytes().await {
                staged_bytes = bytes.to_vec();
            }
        }
    }

    if !tenant.can_execute_action(&action) {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-AUTH-FORBIDDEN",
            format!(
                "Tenant '{}' is not authorized to execute action '{}'",
                tenant.tenant_id, action
            ),
            "Authorization",
            Some("Request action whitelist expansion in tenant quota.".to_string()),
        );
        return (StatusCode::FORBIDDEN, Json(err_env)).into_response();
    }

    let (active_jobs, storage_used) = state.job_registry.get_tenant_usage(&tenant.tenant_id).await;
    if active_jobs >= tenant.quota.max_active_jobs {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-RES-LIMIT-EXCEEDED",
            format!(
                "Tenant concurrent jobs quota exceeded ({}/{})",
                active_jobs, tenant.quota.max_active_jobs
            ),
            "ResourceLimits",
            Some("Wait for active jobs to complete.".to_string()),
        );
        return (StatusCode::TOO_MANY_REQUESTS, Json(err_env)).into_response();
    }

    if storage_used.saturating_add(staged_bytes.len() as u64) > tenant.quota.max_storage_bytes {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-RES-LIMIT-EXCEEDED",
            format!(
                "Tenant storage quota exceeded (limit {} bytes)",
                tenant.quota.max_storage_bytes
            ),
            "ResourceLimits",
            Some("Clean up old artifacts or request storage quota expansion.".to_string()),
        );
        return (StatusCode::PAYLOAD_TOO_LARGE, Json(err_env)).into_response();
    }

    let bytes_in = staged_bytes.len() as u64;
    let (record, is_hit) = state
        .job_registry
        .create_or_get_job(
            tenant.tenant_id,
            action.clone(),
            filename.clone(),
            bytes_in,
            idempotency_key,
        )
        .await;

    if is_hit {
        let response_body = SubmitJobResponse {
            job_id: record.id,
            status: record.status,
            message: Some("Existing job returned from idempotency key".to_string()),
            created_at: record.created_at,
            idempotent_hit: true,
        };
        return (
            StatusCode::OK,
            Json(ApiEnvelope::success(req_id.0, response_body)),
        )
            .into_response();
    }

    let staging_path = state
        .job_registry
        .staging_dir()
        .join(format!("{}_input_{}", record.id, filename));

    if let Err(e) = tokio::fs::write(&staging_path, &staged_bytes).await {
        let err_env = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-IO-WRITE",
            format!("Failed to stage multipart file: {e}"),
            "Storage",
            Some("Verify disk storage availability.".to_string()),
        );
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(err_env)).into_response();
    }

    let cancel_rx = record.cancel_tx.subscribe();
    let payload_spec = JobExecutionPayload {
        job_id: record.id.clone(),
        action,
        filename,
        input_path: staging_path,
        options,
    };
    let registry = Arc::clone(&state.job_registry);
    let job_manager = Arc::clone(&state.job_manager);

    tokio::spawn(async move {
        execute_background_job(payload_spec, registry, job_manager, cancel_rx).await;
    });

    let response_body = SubmitJobResponse {
        job_id: record.id,
        status: record.status,
        message: Some("Job queued via multipart upload".to_string()),
        created_at: record.created_at,
        idempotent_hit: false,
    };

    (
        StatusCode::CREATED,
        Json(ApiEnvelope::success(req_id.0, response_body)),
    )
        .into_response()
}

/// List jobs endpoint (`GET /api/v1/jobs`).
#[utoipa::path(
    get,
    path = "/api/v1/jobs",
    responses(
        (status = 200, description = "List of tracked jobs matching query", body = ApiEnvelope<Vec<JobSummary>>)
    ),
    tag = "Jobs"
)]
pub async fn list_jobs_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    Query(query): Query<JobListQuery>,
) -> Json<ApiEnvelope<Vec<JobSummary>>> {
    let jobs = state
        .job_registry
        .list_jobs(&tenant.tenant_id, query.status)
        .await;
    Json(ApiEnvelope::success(req_id.0, jobs))
}

/// Status polling endpoint (`GET /api/v1/jobs/{id}`).
#[utoipa::path(
    get,
    path = "/api/v1/jobs/{id}",
    responses(
        (status = 200, description = "Detailed job telemetry and progress", body = ApiEnvelope<JobDetailResponse>),
        (status = 404, description = "Job identifier not found", body = ApiErrorEnvelope)
    ),
    params(
        ("id" = String, Path, description = "Job identifier")
    ),
    tag = "Jobs"
)]
pub async fn get_job_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    AxumPath(job_id): AxumPath<String>,
) -> Response {
    match state.job_registry.get_job(&job_id).await {
        Some(job) if job.tenant_id == tenant.tenant_id || tenant.has_scope(ApiKeyScope::Admin) => {
            Json(ApiEnvelope::success(req_id.0, job.to_detail())).into_response()
        }
        _ => {
            let err_body = ApiErrorEnvelope::new(
                req_id.0,
                "FF-ERR-IO-NOT-FOUND",
                format!("Job with ID '{job_id}' not found"),
                "NotFound",
                Some("Verify the job ID from your submission response.".to_string()),
            );
            (StatusCode::NOT_FOUND, Json(err_body)).into_response()
        }
    }
}

/// Cancel job endpoint (`DELETE /api/v1/jobs/{id}` and `POST /api/v1/jobs/{id}/cancel`).
#[utoipa::path(
    delete,
    path = "/api/v1/jobs/{id}",
    responses(
        (status = 200, description = "Cancellation status for the job", body = ApiEnvelope<JobCancelResponse>),
        (status = 404, description = "Job identifier not found", body = ApiErrorEnvelope)
    ),
    params(
        ("id" = String, Path, description = "Job identifier")
    ),
    tag = "Jobs"
)]
pub async fn cancel_job_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    AxumPath(job_id): AxumPath<String>,
) -> Response {
    let maybe_job = state.job_registry.get_job(&job_id).await;
    match maybe_job {
        Some(j) if j.tenant_id == tenant.tenant_id || tenant.has_scope(ApiKeyScope::Admin) => {
            if let Some(job) = state.job_registry.cancel_job(&job_id).await {
                let response_body = JobCancelResponse {
                    job_id: job.id,
                    cancelled: job.status == JobStatus::Cancelled,
                    status: job.status,
                    message: job.detail.unwrap_or_else(|| "Job cancelled".to_string()),
                };
                Json(ApiEnvelope::success(req_id.0, response_body)).into_response()
            } else {
                let err_body = ApiErrorEnvelope::new(
                    req_id.0,
                    "FF-ERR-IO-NOT-FOUND",
                    format!("Job with ID '{job_id}' not found for cancellation"),
                    "NotFound",
                    Some("Verify the job ID from your submission response.".to_string()),
                );
                (StatusCode::NOT_FOUND, Json(err_body)).into_response()
            }
        }
        _ => {
            let err_body = ApiErrorEnvelope::new(
                req_id.0,
                "FF-ERR-IO-NOT-FOUND",
                format!("Job with ID '{job_id}' not found for cancellation"),
                "NotFound",
                Some("Verify the job ID from your submission response.".to_string()),
            );
            (StatusCode::NOT_FOUND, Json(err_body)).into_response()
        }
    }
}

/// Server-Sent Events (SSE) progress streaming endpoint (`GET /api/v1/jobs/{id}/events`).
pub async fn stream_job_events_handler(
    State(state): State<AppState>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    AxumPath(job_id): AxumPath<String>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    let job = state
        .job_registry
        .get_job(&job_id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;
    if job.tenant_id != tenant.tenant_id && !tenant.has_scope(ApiKeyScope::Admin) {
        return Err(StatusCode::NOT_FOUND);
    }

    let rx = state
        .job_registry
        .subscribe_events(&job_id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;

    let stream = stream::unfold(rx, |mut receiver| async move {
        match receiver.recv().await {
            Ok(event) => {
                let is_terminal = event.stage == file_core::JobStage::Completed
                    || event.stage == file_core::JobStage::Failed
                    || event.stage == file_core::JobStage::Cancelled;

                let json_data = serde_json::to_string(&event).unwrap_or_default();
                let sse_event = Event::default().event("progress").data(json_data);

                if is_terminal {
                    // Yield final event and terminate stream on next poll
                    Some((Ok(sse_event), receiver))
                } else {
                    Some((Ok(sse_event), receiver))
                }
            }
            Err(_) => None,
        }
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15))))
}

/// Chunked artifact download endpoint (`GET /api/v1/jobs/{id}/result` and `GET /api/v1/jobs/{id}/download`).
#[utoipa::path(
    get,
    path = "/api/v1/jobs/{id}/result",
    responses(
        (status = 200, description = "Chunked binary artifact stream"),
        (status = 404, description = "Job or output artifact not found", body = ApiErrorEnvelope),
        (status = 409, description = "Job has not completed yet", body = ApiErrorEnvelope)
    ),
    params(
        ("id" = String, Path, description = "Job identifier")
    ),
    tag = "Jobs"
)]
pub async fn download_result_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    AxumPath(job_id): AxumPath<String>,
) -> Response {
    let job = match state.job_registry.get_job(&job_id).await {
        Some(j) if j.tenant_id == tenant.tenant_id || tenant.has_scope(ApiKeyScope::Admin) => j,
        _ => {
            let err_body = ApiErrorEnvelope::new(
                req_id.0,
                "FF-ERR-IO-NOT-FOUND",
                format!("Job with ID '{job_id}' not found"),
                "NotFound",
                Some("Check job status endpoint first.".to_string()),
            );
            return (StatusCode::NOT_FOUND, Json(err_body)).into_response();
        }
    };

    if job.status != JobStatus::Completed {
        let err_body = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-JOB-NOT-READY",
            format!(
                "Job '{job_id}' is in '{}' state, not completed.",
                job.status
            ),
            "JobState",
            Some("Poll GET /api/v1/jobs/{id} until status is 'completed'.".to_string()),
        );
        return (StatusCode::CONFLICT, Json(err_body)).into_response();
    }

    let result_path = match job.result_path {
        Some(p) => p,
        None => {
            let err_body = ApiErrorEnvelope::new(
                req_id.0,
                "FF-ERR-IO-NOT-FOUND",
                format!("Result artifact for job '{job_id}' is missing"),
                "Storage",
                Some("Re-run the job.".to_string()),
            );
            return (StatusCode::NOT_FOUND, Json(err_body)).into_response();
        }
    };

    let file = match tokio::fs::File::open(&result_path).await {
        Ok(f) => f,
        Err(e) => {
            let err_body = ApiErrorEnvelope::new(
                req_id.0,
                "FF-ERR-IO-NOT-FOUND",
                format!("Could not open artifact on disk: {e}"),
                "Storage",
                Some("Check server storage availability.".to_string()),
            );
            return (StatusCode::NOT_FOUND, Json(err_body)).into_response();
        }
    };

    let file_len = match file.metadata().await {
        Ok(m) => m.len(),
        Err(_) => 0,
    };

    // Stream the file in 64 KB chunks
    const CHUNK_SIZE: usize = 64 * 1024;
    let stream = stream::unfold(file, move |mut f| async move {
        let mut buffer = vec![0u8; CHUNK_SIZE];
        match f.read(&mut buffer).await {
            Ok(0) => None,
            Ok(n) => {
                buffer.truncate(n);
                Some((Ok::<_, Infallible>(axum::body::Bytes::from(buffer)), f))
            }
            Err(_) => None,
        }
    });

    let body = Body::from_stream(stream);
    let filename = PathBuf::from(&job.filename)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "artifact.bin".to_string());

    let response = Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, job.result_content_type)
        .header(
            CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .header(CONTENT_LENGTH, file_len.to_string())
        .body(body)
        .unwrap_or_else(|_| Response::new(Body::empty()));

    // Apply token-bucket consumption for data transfer
    let _ = state.token_bucket.acquire(&req_id.0, 1.0);

    response
}
