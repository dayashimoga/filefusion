//! Operational telemetry metrics models (`PLAT-API`, `FR-CLD-001`).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Operational metrics report returned by `GET /api/v1/metrics`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MetricsResponse {
    /// Service uptime in seconds.
    pub uptime_seconds: u64,
    /// Total incoming HTTP requests handled since startup.
    pub total_requests: u64,
    /// Currently in-flight HTTP requests.
    pub active_requests: u64,
    /// Requests rejected due to rate limiting (HTTP 429).
    pub rate_limited_requests: u64,
    /// Number of logical CPUs on host.
    pub logical_cpus: usize,
    /// Resident memory budget in MB.
    pub max_memory_mb: u64,
}
