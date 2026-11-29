//! In-memory asynchronous job registry, idempotency tracking, and lifecycle management
//! (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use file_core::{JobStage, ProgressEvent};
use tokio::sync::{RwLock, broadcast};

use crate::models::{JobDetailResponse, JobStatus, JobSummary};

/// Converts unix timestamp in seconds to ISO 8601 UTC string (`YYYY-MM-DDTHH:MM:SSZ`).
#[must_use]
pub fn format_unix_to_iso(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let time_of_day = secs % 86400;
    let hours = time_of_day / 3600;
    let mins = (time_of_day % 3600) / 60;
    let s = time_of_day % 60;

    // Howard Hinnant's algorithm
    let z = days + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02}T{hours:02}:{mins:02}:{s:02}Z")
}

/// Returns the current UTC time as an ISO 8601 string.
#[must_use]
pub fn current_iso_timestamp() -> String {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format_unix_to_iso(now)
}

/// In-memory representation of a tracked job.
#[derive(Debug, Clone)]
pub struct JobRecord {
    /// Unique identifier for the job (`job_<timestamp>_<counter>`).
    pub id: String,
    /// Owning tenant identifier.
    pub tenant_id: String,
    /// Action executed by the job.
    pub action: String,
    /// Original filename of the input file.
    pub filename: String,
    /// Current execution status.
    pub status: JobStatus,
    /// Progress completion percentage (0.0..=100.0).
    pub progress: f32,
    /// Active pipeline stage name.
    pub stage: String,
    /// Human-readable detail or status note.
    pub detail: Option<String>,
    /// Input byte size.
    pub bytes_in: u64,
    /// Output byte size, if completed.
    pub bytes_out: Option<u64>,
    /// Estimated remaining duration in milliseconds.
    pub eta_ms: Option<u64>,
    /// ISO 8601 creation timestamp.
    pub created_at: String,
    /// ISO 8601 last updated timestamp.
    pub updated_at: String,
    /// ISO 8601 completion timestamp, if finished.
    pub completed_at: Option<String>,
    /// Filesystem path to the resulting output artifact, if generated.
    pub result_path: Option<PathBuf>,
    /// MIME content type of the result artifact.
    pub result_content_type: String,
    /// Error description if the job failed.
    pub error: Option<String>,
    /// Cancellation broadcast channel sender.
    pub cancel_tx: broadcast::Sender<()>,
    /// Live progress event broadcast sender.
    pub events_tx: broadcast::Sender<ProgressEvent>,
}

impl JobRecord {
    /// Converts the record to a high-level summary.
    #[must_use]
    pub fn to_summary(&self) -> JobSummary {
        let result_url = if self.status == JobStatus::Completed {
            Some(format!("/api/v1/jobs/{}/result", self.id))
        } else {
            None
        };

        JobSummary {
            job_id: self.id.clone(),
            status: self.status,
            action: self.action.clone(),
            filename: self.filename.clone(),
            progress: self.progress,
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
            completed_at: self.completed_at.clone(),
            result_url,
            error: self.error.clone(),
        }
    }

    /// Converts the record to a detailed status report.
    #[must_use]
    pub fn to_detail(&self) -> JobDetailResponse {
        let result_url = if self.status == JobStatus::Completed {
            Some(format!("/api/v1/jobs/{}/result", self.id))
        } else {
            None
        };

        JobDetailResponse {
            job_id: self.id.clone(),
            status: self.status,
            action: self.action.clone(),
            filename: self.filename.clone(),
            progress: self.progress,
            stage: self.stage.clone(),
            detail: self.detail.clone(),
            bytes_in: self.bytes_in,
            bytes_out: self.bytes_out,
            eta_ms: self.eta_ms,
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
            completed_at: self.completed_at.clone(),
            result_url,
            error: self.error.clone(),
        }
    }
}

/// Thread-safe registry and coordinator for asynchronous jobs.
#[derive(Debug)]
pub struct JobRegistry {
    jobs: RwLock<HashMap<String, JobRecord>>,
    idempotency_map: RwLock<HashMap<String, String>>,
    counter: AtomicU64,
    staging_dir: PathBuf,
}

impl JobRegistry {
    /// Creates a new JobRegistry with the given disk staging directory.
    #[must_use]
    pub fn new(staging_dir: PathBuf) -> Self {
        // Ensure staging directory exists
        let _ = std::fs::create_dir_all(&staging_dir);

        Self {
            jobs: RwLock::new(HashMap::new()),
            idempotency_map: RwLock::new(HashMap::new()),
            counter: AtomicU64::new(1),
            staging_dir,
        }
    }

    /// Returns the staging directory for temporary job artifacts.
    #[must_use]
    pub fn staging_dir(&self) -> &Path {
        &self.staging_dir
    }

    /// Creates or retrieves a job with idempotency support.
    ///
    /// Returns `(record, is_idempotent_hit)`.
    pub async fn create_or_get_job(
        &self,
        tenant_id: String,
        action: String,
        filename: String,
        bytes_in: u64,
        idempotency_key: Option<&str>,
    ) -> (JobRecord, bool) {
        // Check idempotency cache first (scoped by tenant)
        let scoped_idem_key = idempotency_key.map(|k| format!("{}:{}", tenant_id, k.trim()));
        if let Some(ref key) = scoped_idem_key {
            let id_map = self.idempotency_map.read().await;
            if let Some(existing_job_id) = id_map.get(key) {
                let jobs = self.jobs.read().await;
                if let Some(job) = jobs.get(existing_job_id) {
                    return (job.clone(), true);
                }
            }
        }

        let now_secs = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let counter_val = self.counter.fetch_add(1, Ordering::Relaxed);
        let job_id = format!("job_{}_{}", now_secs, counter_val);
        let now_iso = current_iso_timestamp();

        let (cancel_tx, _) = broadcast::channel(8);
        let (events_tx, _) = broadcast::channel(64);

        let record = JobRecord {
            id: job_id.clone(),
            tenant_id,
            action,
            filename,
            status: JobStatus::Queued,
            progress: 0.0,
            stage: "Queued".to_string(),
            detail: Some("Job queued for execution".to_string()),
            bytes_in,
            bytes_out: None,
            eta_ms: None,
            created_at: now_iso.clone(),
            updated_at: now_iso,
            completed_at: None,
            result_path: None,
            result_content_type: "application/octet-stream".to_string(),
            error: None,
            cancel_tx,
            events_tx,
        };

        {
            let mut jobs = self.jobs.write().await;
            jobs.insert(job_id.clone(), record.clone());
        }

        if let Some(key) = scoped_idem_key {
            let mut id_map = self.idempotency_map.write().await;
            id_map.insert(key, job_id);
        }

        (record, false)
    }

    /// Returns active job count and total storage bytes used by a tenant.
    pub async fn get_tenant_usage(&self, tenant_id: &str) -> (usize, u64) {
        let jobs = self.jobs.read().await;
        let mut active_count = 0;
        let mut storage_bytes = 0u64;

        for job in jobs.values() {
            if job.tenant_id == tenant_id {
                if job.status == JobStatus::Queued || job.status == JobStatus::Running {
                    active_count += 1;
                }
                storage_bytes = storage_bytes.saturating_add(job.bytes_in);
                if let Some(out) = job.bytes_out {
                    storage_bytes = storage_bytes.saturating_add(out);
                }
            }
        }

        (active_count, storage_bytes)
    }

    /// Retrieves an existing job record by identifier.
    pub async fn get_job(&self, job_id: &str) -> Option<JobRecord> {
        let jobs = self.jobs.read().await;
        jobs.get(job_id).cloned()
    }

    /// Lists tracked jobs for a tenant, optionally filtered by status.
    pub async fn list_jobs(
        &self,
        tenant_id: &str,
        status_filter: Option<JobStatus>,
    ) -> Vec<JobSummary> {
        let jobs = self.jobs.read().await;
        let mut list: Vec<JobSummary> = jobs
            .values()
            .filter(|j| {
                (j.tenant_id == tenant_id || tenant_id == "*")
                    && status_filter.is_none_or(|filter| j.status == filter)
            })
            .map(JobRecord::to_summary)
            .collect();

        // Sort descending by created_at
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    }

    /// Subscribes to live progress events for a specific job.
    pub async fn subscribe_events(
        &self,
        job_id: &str,
    ) -> Option<broadcast::Receiver<ProgressEvent>> {
        let jobs = self.jobs.read().await;
        jobs.get(job_id).map(|j| j.events_tx.subscribe())
    }

    /// Signals cancellation of a running or queued job.
    pub async fn cancel_job(&self, job_id: &str) -> Option<JobRecord> {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(job_id) {
            if job.status == JobStatus::Queued || job.status == JobStatus::Running {
                // Signal cancellation to background task
                let _ = job.cancel_tx.send(());

                job.status = JobStatus::Cancelled;
                job.stage = "Cancelled".to_string();
                job.detail = Some("Cancelled by client request".to_string());
                job.updated_at = current_iso_timestamp();
                job.completed_at = Some(job.updated_at.clone());

                // Broadcast terminal cancellation event
                let event = ProgressEvent {
                    job_id: job.id.clone(),
                    item_index: 1,
                    item_total: 1,
                    stage: JobStage::Cancelled,
                    percent: job.progress,
                    bytes_in: job.bytes_in,
                    bytes_out_estimate: None,
                    eta_ms: None,
                    detail: "Job cancelled by request".to_string(),
                };
                let _ = job.events_tx.send(event);
            }
            return Some(job.clone());
        }
        None
    }

    /// Updates execution progress and broadcasts a ProgressEvent to SSE subscribers.
    pub async fn update_progress(
        &self,
        job_id: &str,
        progress: f32,
        stage: &str,
        detail: Option<String>,
        eta_ms: Option<u64>,
        bytes_out: Option<u64>,
    ) {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(job_id) {
            if job.status == JobStatus::Cancelled || job.status == JobStatus::Failed {
                return;
            }

            job.status = JobStatus::Running;
            job.progress = progress.clamp(0.0, 100.0);
            job.stage = stage.to_string();
            job.detail = detail.clone();
            job.eta_ms = eta_ms;
            job.bytes_out = bytes_out.or(job.bytes_out);
            job.updated_at = current_iso_timestamp();

            let job_stage = match stage.to_lowercase().as_str() {
                "queued" => JobStage::Queued,
                "probing" | "scanning" => JobStage::Probing,
                "security" | "securitycheck" => JobStage::SecurityCheck,
                "validating" => JobStage::Validating,
                "committing" | "finalizing" => JobStage::Committing,
                "completed" => JobStage::Completed,
                "failed" => JobStage::Failed,
                "cancelled" => JobStage::Cancelled,
                _ => JobStage::Processing,
            };

            let event = ProgressEvent {
                job_id: job.id.clone(),
                item_index: 1,
                item_total: 1,
                stage: job_stage,
                percent: job.progress,
                bytes_in: job.bytes_in,
                bytes_out_estimate: job.bytes_out,
                eta_ms,
                detail: detail.unwrap_or_else(|| stage.to_string()),
            };

            let _ = job.events_tx.send(event);
        }
    }

    /// Marks a job as completed with its resulting artifact path and output size.
    pub async fn complete_job(
        &self,
        job_id: &str,
        result_path: PathBuf,
        content_type: String,
        bytes_out: u64,
    ) {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(job_id) {
            if job.status == JobStatus::Cancelled {
                return;
            }

            let now_iso = current_iso_timestamp();
            job.status = JobStatus::Completed;
            job.progress = 100.0;
            job.stage = "Completed".to_string();
            job.detail = Some("Processing completed successfully".to_string());
            job.bytes_out = Some(bytes_out);
            job.result_path = Some(result_path);
            job.result_content_type = content_type;
            job.updated_at = now_iso.clone();
            job.completed_at = Some(now_iso);
            job.eta_ms = Some(0);

            let event = ProgressEvent {
                job_id: job.id.clone(),
                item_index: 1,
                item_total: 1,
                stage: JobStage::Completed,
                percent: 100.0,
                bytes_in: job.bytes_in,
                bytes_out_estimate: Some(bytes_out),
                eta_ms: Some(0),
                detail: "Processing complete".to_string(),
            };

            let _ = job.events_tx.send(event);
        }
    }

    /// Marks a job as failed with an error message.
    pub async fn fail_job(&self, job_id: &str, error: String) {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(job_id) {
            if job.status == JobStatus::Cancelled {
                return;
            }

            let now_iso = current_iso_timestamp();
            job.status = JobStatus::Failed;
            job.stage = "Failed".to_string();
            job.detail = Some(error.clone());
            job.error = Some(error.clone());
            job.updated_at = now_iso.clone();
            job.completed_at = Some(now_iso);

            let event = ProgressEvent {
                job_id: job.id.clone(),
                item_index: 1,
                item_total: 1,
                stage: JobStage::Failed,
                percent: job.progress,
                bytes_in: job.bytes_in,
                bytes_out_estimate: None,
                eta_ms: None,
                detail: error,
            };

            let _ = job.events_tx.send(event);
        }
    }
}
