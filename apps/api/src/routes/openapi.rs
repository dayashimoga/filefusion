//! OpenAPI 3.1 schema generation and endpoint (`PLAT-API`, `FR-CLD-001`).

use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use utoipa::OpenApi;

use crate::models::{
    ApiCapabilityItem, ApiErrorDetail, ApiErrorEnvelope, ApiKeyScope, ApiKeySummary,
    CreateApiKeyRequest, CreateApiKeyResponse, DoctorResponse, HealthResponse, JobCancelResponse,
    JobDetailResponse, JobStatus, JobSummary, MetricsResponse, RevokeApiKeyResponse,
    SubmitJobRequest, SubmitJobResponse, TenantQuota, TenantUsageResponse,
    UpdateTenantQuotaRequest,
};
use crate::routes::{auth, health, jobs, metrics};

/// Top-level OpenAPI specification definition for FileFusion REST API.
#[derive(OpenApi)]
#[openapi(
    paths(
        health::health_handler,
        health::doctor_handler,
        metrics::metrics_handler,
        jobs::submit_job_handler,
        jobs::list_jobs_handler,
        jobs::get_job_handler,
        jobs::cancel_job_handler,
        jobs::download_result_handler,
        auth::create_api_key_handler,
        auth::list_api_keys_handler,
        auth::get_api_key_handler,
        auth::revoke_api_key_handler,
        auth::get_tenant_quota_handler,
        auth::update_tenant_quota_handler,
    ),
    components(
        schemas(
            HealthResponse,
            DoctorResponse,
            ApiCapabilityItem,
            MetricsResponse,
            ApiErrorEnvelope,
            ApiErrorDetail,
            SubmitJobRequest,
            SubmitJobResponse,
            JobSummary,
            JobDetailResponse,
            JobCancelResponse,
            JobStatus,
            ApiKeyScope,
            CreateApiKeyRequest,
            CreateApiKeyResponse,
            ApiKeySummary,
            RevokeApiKeyResponse,
            TenantQuota,
            TenantUsageResponse,
            UpdateTenantQuotaRequest,
        )
    ),
    tags(
        (name = "Health & Diagnostics", description = "System health, readiness and engine discovery probes"),
        (name = "Observability", description = "Operational telemetry and performance counters"),
        (name = "Jobs", description = "Asynchronous job submission, status polling, and chunked result streaming"),
        (name = "Authentication & Quotas", description = "Multi-tenant auth, API key lifecycle, and resource quotas")
    ),
    info(
        title = "FileFusion REST API",
        version = "0.1.0-alpha.1",
        description = "High-performance file transformation, compression, and document intelligence REST API (PLAT-API).",
        license(name = "Apache-2.0 OR MIT", url = "https://github.com/dayashimoga/filefusion")
    )
)]
pub struct ApiDoc;

/// Handler for `GET /api/v1/openapi.json`.
pub async fn openapi_handler() -> Response {
    match ApiDoc::openapi().to_pretty_json() {
        Ok(json_str) => {
            let mut resp = (StatusCode::OK, json_str).into_response();
            resp.headers_mut().insert(
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            resp
        }
        Err(err) => {
            let err_json = format!(
                r#"{{"error": "Failed to serialize OpenAPI spec: {}"}}"#,
                err
            );
            let mut resp = (StatusCode::INTERNAL_SERVER_ERROR, err_json).into_response();
            resp.headers_mut().insert(
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            resp
        }
    }
}
