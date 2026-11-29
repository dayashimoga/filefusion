//! Health and environment diagnostic models (`PLAT-API`, `FR-CLD-001`).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// High-level health probe status.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Overall service status (`UP`).
    pub status: String,
    /// Semantic version of the FileFusion API binary.
    pub version: String,
    /// Service uptime in continuous seconds.
    pub uptime_seconds: u64,
    /// Current UTC UNIX timestamp.
    pub timestamp_utc: u64,
}

/// Capability availability summary for `/api/v1/doctor`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiCapabilityItem {
    /// Capability identifier (e.g. `ffmpeg`, `qpdf`).
    pub id: String,
    /// Whether the capability is ready for execution.
    pub available: bool,
    /// Engine tier (Tier 1 Pure Rust vs Tier 2 External Process).
    pub tier: String,
    /// License SPDX identifier.
    pub spdx: String,
    /// Operational description.
    pub note: String,
}

/// Comprehensive engine doctor diagnostic report for `/api/v1/doctor`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DoctorResponse {
    /// Overall workspace version.
    pub workspace_version: String,
    /// Host operating system identifier.
    pub host_os: String,
    /// Host CPU architecture.
    pub host_arch: String,
    /// Count of available logical CPU cores.
    pub logical_cpus: usize,
    /// Configured maximum memory limit in MB.
    pub max_memory_mb: u64,
    /// Status of registered Tier 1 and Tier 2 engines.
    pub capabilities: Vec<ApiCapabilityItem>,
}
