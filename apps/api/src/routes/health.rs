//! Health and environment diagnostic route handlers (`PLAT-API`, `FR-CLD-001`).

use std::time::SystemTime;

use axum::Extension;
use axum::extract::State;
use axum::response::Json;

use crate::middleware::RequestId;
use crate::models::{ApiCapabilityItem, ApiEnvelope, DoctorResponse, HealthResponse};
use crate::state::AppState;

/// Health probe endpoint handler (`GET /health` and `GET /api/v1/health`).
#[utoipa::path(
    get,
    path = "/api/v1/health",
    responses(
        (status = 200, description = "Service is operational and ready", body = ApiEnvelope<HealthResponse>)
    ),
    tag = "Health & Diagnostics"
)]
pub async fn health_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
) -> Json<ApiEnvelope<HealthResponse>> {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let payload = HealthResponse {
        status: "UP".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: state.uptime_seconds(),
        timestamp_utc: now,
    };

    Json(ApiEnvelope::success(req_id.0, payload))
}

/// Engine capability doctor probe endpoint handler (`GET /api/v1/doctor`).
#[utoipa::path(
    get,
    path = "/api/v1/doctor",
    responses(
        (status = 200, description = "Engine diagnostics and capability assessment", body = ApiEnvelope<DoctorResponse>)
    ),
    tag = "Health & Diagnostics"
)]
pub async fn doctor_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
) -> Json<ApiEnvelope<DoctorResponse>> {
    let report = job_manager::run_doctor_probe();

    let capabilities = report
        .capabilities
        .into_iter()
        .map(|c| ApiCapabilityItem {
            id: c.id,
            available: c.available,
            tier: format!("{:?}", c.tier),
            spdx: c.spdx,
            note: c.note,
        })
        .collect();

    let payload = DoctorResponse {
        workspace_version: report.workspace_version,
        host_os: report.host_os,
        host_arch: report.host_arch,
        logical_cpus: report.logical_cpus,
        max_memory_mb: state.config.max_memory_mb,
        capabilities,
    };

    Json(ApiEnvelope::success(req_id.0, payload))
}
