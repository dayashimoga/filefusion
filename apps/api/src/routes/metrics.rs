//! Operational telemetry metrics endpoint handlers (`PLAT-API`, `FR-CLD-001`).

use axum::Extension;
use axum::extract::State;
use axum::response::Json;

use crate::middleware::RequestId;
use crate::models::{ApiEnvelope, MetricsResponse};
use crate::state::AppState;

/// Telemetry metrics endpoint handler (`GET /metrics` and `GET /api/v1/metrics`).
#[utoipa::path(
    get,
    path = "/api/v1/metrics",
    responses(
        (status = 200, description = "Real-time system telemetry metrics", body = ApiEnvelope<MetricsResponse>)
    ),
    tag = "Observability"
)]
pub async fn metrics_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
) -> Json<ApiEnvelope<MetricsResponse>> {
    let payload = state
        .metrics
        .snapshot(state.uptime_seconds(), state.config.max_memory_mb);

    Json(ApiEnvelope::success(req_id.0, payload))
}
