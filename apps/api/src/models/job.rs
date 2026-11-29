//! Job submission, status polling, and result transfer schemas (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Lifecycle execution status of an asynchronous processing job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    /// Job has been accepted and queued for worker execution.
    Queued,
    /// Job is actively executing on the engine orchestrator.
    Running,
    /// Job completed successfully and output artifact is ready.
    Completed,
    /// Job failed during processing; error details available.
    Failed,
    /// Job was cancelled by user request.
    Cancelled,
}

impl JobStatus {
    /// Returns the string representation.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Request payload for submitting an asynchronous processing job.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SubmitJobRequest {
    /// Target action (e.g. `inspect`, `convert`, `compress`, `workflow`, `repair`, `metadata`).
    #[schema(example = "compress")]
    pub action: String,

    /// Name of the input file.
    #[schema(example = "document.pdf")]
    pub filename: String,

    /// Base64-encoded raw binary data for inline submissions.
    #[serde(default, alias = "dataBase64")]
    pub data_base64: Option<String>,

    /// Optional structured configuration parameters or options dictionary.
    #[serde(default)]
    pub options: Option<serde_json::Value>,

    /// Optional priority override (`low`, `normal`, `high`).
    #[serde(default)]
    pub priority: Option<String>,
}

/// Response returned immediately upon job creation.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SubmitJobResponse {
    /// Unique identifier for the created or existing job (`job_<timestamp>_<id>`).
    #[schema(example = "job_1700000000_1")]
    pub job_id: String,

    /// Initial status of the job.
    pub status: JobStatus,

    /// Human-readable operational message.
    pub message: Option<String>,

    /// ISO 8601 UTC creation timestamp.
    #[schema(example = "2026-11-29T10:00:00Z")]
    pub created_at: String,

    /// True if an existing job was returned due to `Idempotency-Key` match.
    pub idempotent_hit: bool,
}

/// High-level summary of a tracked job in listing endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JobSummary {
    /// Unique job identifier.
    #[schema(example = "job_1700000000_1")]
    pub job_id: String,

    /// Current lifecycle status.
    pub status: JobStatus,

    /// Action executed by the job.
    pub action: String,

    /// Original input filename.
    pub filename: String,

    /// Current percentage completed (`0.0..=100.0`).
    pub progress: f32,

    /// ISO 8601 UTC creation timestamp.
    pub created_at: String,

    /// ISO 8601 UTC last update timestamp.
    pub updated_at: String,

    /// ISO 8601 UTC completion timestamp, if finished.
    pub completed_at: Option<String>,

    /// URL path to download the resulting artifact, if completed.
    pub result_url: Option<String>,

    /// Failure error message, if failed.
    pub error: Option<String>,
}

/// Detailed status and diagnostic telemetry for an individual job.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JobDetailResponse {
    /// Unique job identifier.
    #[schema(example = "job_1700000000_1")]
    pub job_id: String,

    /// Current lifecycle status.
    pub status: JobStatus,

    /// Action executed by the job.
    pub action: String,

    /// Original input filename.
    pub filename: String,

    /// Current percentage completed (`0.0..=100.0`).
    pub progress: f32,

    /// Current pipeline stage name.
    pub stage: String,

    /// Human-readable progress detail.
    pub detail: Option<String>,

    /// Input byte size.
    pub bytes_in: u64,

    /// Output byte size, if completed.
    pub bytes_out: Option<u64>,

    /// Estimated remaining duration in milliseconds.
    pub eta_ms: Option<u64>,

    /// ISO 8601 UTC creation timestamp.
    pub created_at: String,

    /// ISO 8601 UTC last update timestamp.
    pub updated_at: String,

    /// ISO 8601 UTC completion timestamp, if finished.
    pub completed_at: Option<String>,

    /// URL path to download the resulting artifact, if completed.
    pub result_url: Option<String>,

    /// Failure error message, if failed.
    pub error: Option<String>,
}

/// Result returned from job cancellation request.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JobCancelResponse {
    /// Unique job identifier.
    pub job_id: String,

    /// Whether the job was actively cancelled.
    pub cancelled: bool,

    /// Resulting status of the job.
    pub status: JobStatus,

    /// Human-readable cancellation status message.
    pub message: String,
}
