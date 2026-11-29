//! REST API route registration and dispatch (`PLAT-API`, `FR-CLD-001`).

pub mod auth;
pub mod health;
pub mod jobs;
pub mod metrics;
pub mod openapi;

use axum::Router;
use axum::routing::{get, post};

use crate::state::AppState;

/// Assembles the complete Axum router tree with all registered routes.
pub fn create_router() -> Router<AppState> {
    Router::new()
        // Top-level aliases for container orchestration and observability
        .route("/health", get(health::health_handler))
        .route("/metrics", get(metrics::metrics_handler))
        // Versioned API endpoints (/api/v1)
        .route("/api/v1/health", get(health::health_handler))
        .route("/api/v1/doctor", get(health::doctor_handler))
        .route("/api/v1/metrics", get(metrics::metrics_handler))
        .route("/api/v1/openapi.json", get(openapi::openapi_handler))
        // Multi-tenant auth, API key lifecycle, and resource quotas (FR-CLD-001, ADR-010)
        .route(
            "/api/v1/auth/keys",
            post(auth::create_api_key_handler).get(auth::list_api_keys_handler),
        )
        .route(
            "/api/v1/auth/keys/{id}",
            get(auth::get_api_key_handler).delete(auth::revoke_api_key_handler),
        )
        .route(
            "/api/v1/auth/tenant/quota",
            get(auth::get_tenant_quota_handler).put(auth::update_tenant_quota_handler),
        )
        // Job management, streaming, and chunked transfer endpoints
        .route(
            "/api/v1/jobs",
            post(jobs::submit_job_handler).get(jobs::list_jobs_handler),
        )
        .route("/api/v1/jobs/upload", post(jobs::upload_job_handler))
        .route(
            "/api/v1/jobs/{id}",
            get(jobs::get_job_handler).delete(jobs::cancel_job_handler),
        )
        .route("/api/v1/jobs/{id}/cancel", post(jobs::cancel_job_handler))
        .route(
            "/api/v1/jobs/{id}/events",
            get(jobs::stream_job_events_handler),
        )
        .route(
            "/api/v1/jobs/{id}/result",
            get(jobs::download_result_handler),
        )
        .route(
            "/api/v1/jobs/{id}/download",
            get(jobs::download_result_handler),
        )
}
