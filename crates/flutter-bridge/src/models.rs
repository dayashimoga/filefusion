//! Data Transfer Objects (DTOs) for the Flutter FFI Bridge.
//!
//! Maps Rust core inspection reports, doctor diagnostics, job states,
//! progress events, and error taxonomies to stable schemas per `docs/CONTRACTS.md` §5.1.

use file_core::{ErrorCode, FileFusionError, FileInspectionReport, ResourceLimits};
use serde::{Deserialize, Serialize};

/// Bounded resource limits configured from the Flutter UI or defaults.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbResourceLimits {
    /// Maximum memory allocation budget in megabytes.
    pub max_memory_mb: u64,
    /// Number of concurrent worker threads.
    pub max_workers: usize,
    /// Maximum expansion ratio limit (zip bomb protection).
    pub max_expansion_ratio: u32,
    /// Maximum uncompressed payload bytes.
    pub max_uncompressed_bytes: u64,
    /// Maximum nested container recursion depth.
    pub max_archive_depth: u8,
    /// Maximum subprocess timeout in seconds.
    pub subprocess_timeout_secs: u64,
}

impl Default for FrbResourceLimits {
    fn default() -> Self {
        let core = ResourceLimits::default();
        Self {
            max_memory_mb: core.max_memory_mb,
            max_workers: core.max_workers,
            max_expansion_ratio: core.max_expansion_ratio,
            max_uncompressed_bytes: core.max_uncompressed_bytes,
            max_archive_depth: core.max_archive_depth,
            subprocess_timeout_secs: core.subprocess_timeout_secs,
        }
    }
}

impl FrbResourceLimits {
    /// Converts these limits to the internal `file_core::ResourceLimits` type.
    #[must_use]
    pub fn into_core_limits(self) -> ResourceLimits {
        ResourceLimits {
            max_memory_mb: self.max_memory_mb,
            max_workers: self.max_workers,
            max_expansion_ratio: self.max_expansion_ratio,
            max_uncompressed_bytes: self.max_uncompressed_bytes,
            max_archive_depth: self.max_archive_depth,
            subprocess_timeout_secs: self.subprocess_timeout_secs,
        }
    }
}

/// Structured error payload returned to Flutter per `docs/CONTRACTS.md` §1.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, thiserror::Error)]
#[error("[{code}] {message}")]
pub struct FrbError {
    /// Canonical machine error code (e.g., `FF-ERR-IO-NOT-FOUND`).
    pub code: String,
    /// Human-readable explanation.
    pub message: String,
    /// Optional remediation suggestion.
    pub suggested_fix: Option<String>,
    /// Whether the operation is safe to retry.
    pub is_retryable: bool,
}

impl From<FileFusionError> for FrbError {
    fn from(err: FileFusionError) -> Self {
        Self {
            code: format!("{:?}", err.diagnostic.code),
            message: err.diagnostic.message,
            suggested_fix: err.diagnostic.remediation,
            is_retryable: err.diagnostic.retryable,
        }
    }
}

impl FrbError {
    /// Creates a generic internal invariant error.
    #[must_use]
    pub fn internal(msg: impl Into<String>) -> Self {
        Self {
            code: format!("{:?}", ErrorCode::IntInvariant),
            message: msg.into(),
            suggested_fix: None,
            is_retryable: false,
        }
    }

    /// Creates an uninitialized core error.
    #[must_use]
    pub fn not_initialized() -> Self {
        Self {
            code: "FF-ERR-UNINITIALIZED".to_string(),
            message: "Core engine is not initialized. Call initCore first.".to_string(),
            suggested_fix: Some(
                "Invoke FileFusionBridge.initCore() on application startup.".to_string(),
            ),
            is_retryable: false,
        }
    }
}

/// Doctor diagnostic report assessing system toolchains and hardware acceleration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbDoctorReport {
    /// Target host operating system / architecture platform string.
    pub platform: String,
    /// Active Rust runtime version.
    pub rust_version: String,
    /// OS details and distribution.
    pub os_info: String,
    /// Available capability descriptors.
    pub available_codecs: Vec<FrbCodecInfo>,
    /// Detected Tier 2 external system CLI adapters.
    pub external_tools: Vec<FrbToolInfo>,
    /// Detected hardware acceleration capabilities.
    pub hardware_accel: Vec<String>,
    /// Overall system health indicator.
    pub all_healthy: bool,
}

/// Codec or capability metadata returned by doctor diagnostics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbCodecInfo {
    /// Name of the capability.
    pub name: String,
    /// Target format identifier.
    pub format: String,
    /// Processing tier.
    pub tier: String,
    /// License classification.
    pub license: String,
}

/// External tool diagnostic status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbToolInfo {
    /// Name of the external CLI binary (e.g. "ffmpeg", "tesseract").
    pub name: String,
    /// Whether the tool was discovered on PATH.
    pub installed: bool,
    /// Discovered version string if available.
    pub version: Option<String>,
    /// Resolved absolute binary path if available.
    pub path: Option<String>,
}

/// High-level inspection report for a local file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FrbInspectionReport {
    /// Path of the inspected file.
    pub path: String,
    /// Normalized format name (e.g., "png", "pdf", "zip").
    pub format: String,
    /// Domain category (Image, Document, Archive, etc.).
    pub domain: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Canonical MIME type string.
    pub mime: String,
    /// Whether an extension spoofing mismatch was detected.
    pub is_spoofed: bool,
    /// Detected true format extension from magic bytes.
    pub detected_extension: Option<String>,
    /// Actual filename extension on disk.
    pub actual_extension: Option<String>,
    /// SHA-256 hex digest.
    pub sha256: String,
    /// BLAKE3 hex digest.
    pub blake3: String,
    /// Shannon entropy in bits per byte (0.0 - 8.0).
    pub entropy: f64,
    /// Recommended smart optimization action.
    pub recommended_action: Option<String>,
    /// Container streams/members summary.
    pub streams_summary: Vec<String>,
}

impl FrbInspectionReport {
    /// Builds an `FrbInspectionReport` from an input path and core `FileInspectionReport`.
    #[must_use]
    pub fn from_report(path: impl Into<String>, rep: &FileInspectionReport) -> Self {
        let domain = rep
            .classification
            .as_ref()
            .map_or_else(|| "Unknown".to_string(), |c| format!("{:?}", c.domain));
        let rec_action = rep.recommended_actions.first().map(|a| a.title.clone());
        let streams = rep
            .streams
            .iter()
            .map(|s| format!("{:?} ({})", s.kind, s.codec.as_deref().unwrap_or("unknown")))
            .collect();
        let detected_ext = rep
            .detected_format
            .canonical_extensions()
            .first()
            .copied()
            .map(str::to_string);
        let entropy = rep
            .classification
            .as_ref()
            .map_or(0.0, |c| f64::from(c.entropy_milli_bits) / 1000.0);

        Self {
            path: path.into(),
            format: format!("{:?}", rep.detected_format),
            domain,
            size_bytes: rep.byte_size,
            mime: rep.mime_type.clone(),
            is_spoofed: rep.spoofing_mismatch,
            detected_extension: detected_ext,
            actual_extension: rep.extension_claimed.clone(),
            sha256: rep.digests.sha256.clone(),
            blake3: rep.digests.blake3.clone(),
            entropy,
            recommended_action: rec_action,
            streams_summary: streams,
        }
    }
}

/// Submission payload for a batch processing job from Flutter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbBatchRequest {
    /// Unique client-generated or server-generated job identifier.
    pub job_id: String,
    /// Action verb ("compress", "convert", "workflow", "inspect", "dedup").
    pub action: String,
    /// List of input file/directory paths.
    pub input_paths: Vec<String>,
    /// Optional target output directory.
    pub output_dir: Option<String>,
    /// Optional target format (for conversions).
    pub target_format: Option<String>,
    /// Optional preset name (for optimizations).
    pub preset_name: Option<String>,
    /// Optional JSON-encoded action options.
    pub options_json: Option<String>,
}

/// Real-time progress event streamed to Flutter during job execution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FrbProgressEvent {
    /// Associated job identifier.
    pub job_id: String,
    /// Lifecycle phase (`"inspect"`, `"process"`, `"verify"`, `"done"`, `"cancelled"`).
    #[serde(default = "default_phase")]
    pub phase: String,
    /// Current execution stage description.
    pub stage: String,
    /// 0-based index of current item.
    pub item_index: usize,
    /// Total items in this batch job.
    pub total_items: usize,
    /// Cumulative bytes processed so far.
    #[serde(default)]
    pub bytes_processed: u64,
    /// Total bytes across queued items (0 if unknown).
    #[serde(default)]
    pub total_bytes: u64,
    /// Path of the file currently being processed.
    pub current_path: String,
    /// Normalized fraction complete (0.0 to 1.0).
    pub fraction_complete: f64,
    /// Estimated remaining time in milliseconds when available.
    #[serde(default)]
    pub eta_ms: Option<u64>,
    /// Whether the batch job has concluded.
    pub is_complete: bool,
    /// Whether termination was caused by cooperative cancellation.
    #[serde(default)]
    pub is_cancelled: bool,
    /// Any error encountered for this item or job.
    pub error: Option<FrbError>,
    /// Output file path if produced.
    pub output_path: Option<String>,
}

fn default_phase() -> String {
    "process".to_string()
}

/// Live telemetry snapshot of the bridge `ProgressBus` and active job registry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbProgressBusStats {
    /// Number of currently running jobs with registered cancellation tokens.
    pub active_jobs: usize,
    /// Total job receipts retained in the bridge history ledger.
    pub history_count: usize,
    /// Active broadcast stream subscribers.
    pub subscriber_count: usize,
}

/// High-level summary of a historical job run.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbJobSummary {
    /// Job identifier.
    pub job_id: String,
    /// Action executed.
    pub action: String,
    /// Terminal status string ("Completed", "Failed", "Cancelled").
    pub status: String,
    /// Total items in batch.
    pub total_items: usize,
    /// Successfully processed items count.
    pub successful_items: usize,
    /// Failed items count.
    pub failed_items: usize,
    /// Created epoch timestamp in milliseconds.
    pub created_at_epoch_ms: u64,
    /// Completed epoch timestamp in milliseconds.
    pub completed_at_epoch_ms: Option<u64>,
    /// Final output artifact path if produced.
    #[serde(default)]
    pub output_path: Option<String>,
    /// Error summary if the job failed or was cancelled.
    #[serde(default)]
    pub error_message: Option<String>,
}

/// Query filter for retrieving job history.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrbHistoryFilter {
    /// Maximum entries to return.
    pub limit: Option<usize>,
    /// Filter by job status.
    pub status: Option<String>,
    /// Filter by action verb.
    pub action: Option<String>,
}
