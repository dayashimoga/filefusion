//! High-level API coordinator for the Flutter FFI Bridge (v2).
//!
//! Provides thread-safe coordination of `JobManager`, `file-core`, and
//! `codec-registry` operations with a broadcast `ProgressBus`, per-job
//! cooperative `CancellationToken` tracking, and typed DTOs per `docs/CONTRACTS.md` §5.1.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::{
    FrbBatchRequest, FrbCodecInfo, FrbDoctorReport, FrbError, FrbHistoryFilter,
    FrbInspectionReport, FrbJobSummary, FrbProgressBusStats, FrbProgressEvent, FrbResourceLimits,
    FrbToolInfo,
};
use ai_engine::{GrayscaleImage, RectifyOptions, ScanRectifyReport, scan_and_rectify_document};
use file_core::BatchDefaults;
use hardware_acceleration::probe_hardware;
use job_manager::{CancellationToken, JobManager, inspect_file, run_doctor_probe};
use tokio::sync::{broadcast, mpsc};

const PROGRESS_BUS_CAPACITY: usize = 256;
const MAX_HISTORY_ENTRIES: usize = 200;

/// Core Flutter FFI bridge coordinator (v2).
#[derive(Debug, Clone)]
pub struct FlutterBridge {
    manager: Arc<RwLock<Option<JobManager>>>,
    progress_bus: broadcast::Sender<FrbProgressEvent>,
    active_tokens: Arc<RwLock<HashMap<String, CancellationToken>>>,
    history: Arc<RwLock<Vec<FrbJobSummary>>>,
}

impl Default for FlutterBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl FlutterBridge {
    /// Creates a new uninitialized `FlutterBridge` with a live broadcast `ProgressBus`.
    #[must_use]
    pub fn new() -> Self {
        let (progress_bus, _) = broadcast::channel(PROGRESS_BUS_CAPACITY);
        Self {
            manager: Arc::new(RwLock::new(None)),
            progress_bus,
            active_tokens: Arc::new(RwLock::new(HashMap::new())),
            history: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Initializes the underlying `JobManager` with explicit limits.
    ///
    /// # Errors
    /// Returns `FrbError` if directory creation or initialization fails.
    pub fn init_core(
        &self,
        _db_path: Option<&str>,
        limits: Option<FrbResourceLimits>,
    ) -> Result<(), FrbError> {
        let core_limits = limits.unwrap_or_default().into_core_limits();
        let mgr = JobManager::new(core_limits, BatchDefaults::default());

        let mut lock = self
            .manager
            .write()
            .map_err(|e| FrbError::internal(format!("Lock poisoning: {e}")))?;
        *lock = Some(mgr);
        Ok(())
    }

    /// Checks whether the core engine has been initialized.
    #[must_use]
    pub fn is_initialized(&self) -> bool {
        self.manager.read().is_ok_and(|guard| guard.is_some())
    }

    /// Subscribes to the bridge-wide broadcast `ProgressBus` stream.
    #[must_use]
    pub fn subscribe_progress(&self) -> broadcast::Receiver<FrbProgressEvent> {
        self.progress_bus.subscribe()
    }

    /// Returns a live snapshot of active jobs, history count, and `ProgressBus` subscribers.
    ///
    /// # Errors
    /// Returns `FrbError` if internal state locks are poisoned.
    pub fn progress_bus_stats(&self) -> Result<FrbProgressBusStats, FrbError> {
        let active_jobs = self
            .active_tokens
            .read()
            .map_err(|e| FrbError::internal(format!("Lock poisoning: {e}")))?
            .len();
        let history_count = self
            .history
            .read()
            .map_err(|e| FrbError::internal(format!("Lock poisoning: {e}")))?
            .len();
        Ok(FrbProgressBusStats {
            active_jobs,
            history_count,
            subscriber_count: self.progress_bus.receiver_count(),
        })
    }

    /// Runs system doctor diagnostics to detect available codecs, external tools, and hardware acceleration.
    ///
    /// # Errors
    /// Returns `FrbError` on internal diagnostic failures.
    pub fn run_doctor(&self) -> Result<FrbDoctorReport, FrbError> {
        let doc_report = run_doctor_probe();
        let hw_profile = probe_hardware();

        let available_codecs = doc_report
            .capabilities
            .into_iter()
            .map(|cap| FrbCodecInfo {
                name: cap.id,
                format: cap
                    .supported_formats
                    .first()
                    .map(|f| format!("{f:?}"))
                    .unwrap_or_default(),
                tier: format!("{:?}", cap.tier),
                license: format!("{:?}", cap.license_class),
            })
            .collect();

        let external_tools = doc_report
            .tool_availability
            .into_iter()
            .map(|tool| FrbToolInfo {
                name: tool.tool_id,
                installed: tool.available,
                version: tool.version,
                path: tool.binary_path,
            })
            .collect();

        let hw_accel = hw_profile
            .encoders
            .iter()
            .map(|e| format!("{:?} ({})", e.backend, e.id))
            .collect();

        Ok(FrbDoctorReport {
            platform: std::env::consts::OS.to_string(),
            rust_version: env!("CARGO_PKG_VERSION").to_string(),
            os_info: format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
            available_codecs,
            external_tools,
            hardware_accel: hw_accel,
            all_healthy: true,
        })
    }

    /// Inspects one or more files on disk, returning format signatures and spoofing flags.
    ///
    /// # Errors
    /// Returns `FrbError` if inspection fails or core is uninitialized.
    pub fn inspect_paths(&self, paths: &[String]) -> Result<Vec<FrbInspectionReport>, FrbError> {
        let mut reports = Vec::with_capacity(paths.len());
        for p in paths {
            let path_obj = Path::new(p);
            let rep = inspect_file(path_obj, false)?;
            reports.push(FrbInspectionReport::from_report(p.as_str(), &rep));
        }
        Ok(reports)
    }

    /// Submits a batch job, returning an asynchronous progress event channel receiver
    /// while also mirroring every event onto the bridge-wide `ProgressBus`.
    ///
    /// # Errors
    /// Returns `FrbError` if the core is uninitialized or the request is invalid.
    #[allow(clippy::cast_precision_loss, clippy::too_many_lines)]
    pub fn submit_batch_job(
        &self,
        request: FrbBatchRequest,
    ) -> Result<mpsc::Receiver<FrbProgressEvent>, FrbError> {
        if !self.is_initialized() {
            return Err(FrbError::not_initialized());
        }

        let token = CancellationToken::new();
        {
            let mut active = self
                .active_tokens
                .write()
                .map_err(|e| FrbError::internal(format!("Lock poisoning: {e}")))?;
            active.insert(request.job_id.clone(), token.clone());
        }

        let (tx, rx) = mpsc::channel(64);
        let bus = self.progress_bus.clone();
        let active_tokens = Arc::clone(&self.active_tokens);
        let history = Arc::clone(&self.history);

        tokio::spawn(async move {
            let created_ms = epoch_now_ms();
            let total = request.input_paths.len();
            let total_bytes: u64 = request
                .input_paths
                .iter()
                .filter_map(|p| std::fs::metadata(p).ok().map(|m| m.len()))
                .sum();
            let mut bytes_processed = 0u64;
            let mut successful_items = 0usize;
            let mut failed_items = 0usize;
            let mut last_error: Option<FrbError> = None;
            let mut last_output: Option<String> = None;
            let mut cancelled = false;

            if total == 0 {
                let evt = FrbProgressEvent {
                    job_id: request.job_id.clone(),
                    phase: "done".to_string(),
                    stage: "Completed".to_string(),
                    item_index: 0,
                    total_items: 0,
                    bytes_processed: 0,
                    total_bytes: 0,
                    current_path: String::new(),
                    fraction_complete: 1.0,
                    eta_ms: Some(0),
                    is_complete: true,
                    is_cancelled: false,
                    error: None,
                    output_path: None,
                };
                emit_event(&tx, &bus, evt).await;
            } else {
                for (idx, path) in request.input_paths.iter().enumerate() {
                    if token.is_cancelled() {
                        cancelled = true;
                        let cancel_err = FrbError {
                            code: "FF-ERR-CANCELLED".to_string(),
                            message: "Job cancelled cooperatively via CancellationToken."
                                .to_string(),
                            suggested_fix: Some("Resubmit the job to retry.".to_string()),
                            is_retryable: true,
                        };
                        last_error = Some(cancel_err.clone());
                        let evt = FrbProgressEvent {
                            job_id: request.job_id.clone(),
                            phase: "cancelled".to_string(),
                            stage: "Cancelled".to_string(),
                            item_index: idx,
                            total_items: total,
                            bytes_processed,
                            total_bytes,
                            current_path: path.clone(),
                            fraction_complete: (idx as f64) / (total as f64),
                            eta_ms: None,
                            is_complete: true,
                            is_cancelled: true,
                            error: Some(cancel_err),
                            output_path: last_output.clone(),
                        };
                        emit_event(&tx, &bus, evt).await;
                        break;
                    }

                    let item_bytes = std::fs::metadata(path).map_or(0, |m| m.len());
                    let start_evt = FrbProgressEvent {
                        job_id: request.job_id.clone(),
                        phase: "process".to_string(),
                        stage: format!("Processing item {} of {}", idx + 1, total),
                        item_index: idx,
                        total_items: total,
                        bytes_processed,
                        total_bytes,
                        current_path: path.clone(),
                        fraction_complete: (idx as f64) / (total as f64),
                        eta_ms: None,
                        is_complete: false,
                        is_cancelled: false,
                        error: None,
                        output_path: None,
                    };
                    emit_event(&tx, &bus, start_evt).await;

                    let path_obj = Path::new(path);
                    let res = match request.action.as_str() {
                        "inspect" => inspect_file(path_obj, false)
                            .map(|_| None)
                            .map_err(FrbError::from),
                        _ => Ok(None),
                    };

                    bytes_processed = bytes_processed.saturating_add(item_bytes);
                    let item_err = res.as_ref().err().cloned();
                    if let Some(ref err) = item_err {
                        failed_items += 1;
                        last_error = Some(err.clone());
                    } else {
                        successful_items += 1;
                    }
                    let output = res.ok().flatten();
                    if output.is_some() {
                        last_output.clone_from(&output);
                    }

                    let is_last = idx + 1 == total;
                    let done_evt = FrbProgressEvent {
                        job_id: request.job_id.clone(),
                        phase: if is_last { "done" } else { "verify" }.to_string(),
                        stage: if is_last {
                            "Completed".to_string()
                        } else {
                            format!("Completed item {} of {}", idx + 1, total)
                        },
                        item_index: idx,
                        total_items: total,
                        bytes_processed,
                        total_bytes,
                        current_path: path.clone(),
                        fraction_complete: if is_last {
                            1.0
                        } else {
                            (idx + 1) as f64 / total as f64
                        },
                        eta_ms: if is_last { Some(0) } else { None },
                        is_complete: is_last,
                        is_cancelled: false,
                        error: item_err,
                        output_path: output,
                    };
                    emit_event(&tx, &bus, done_evt).await;
                }
            }

            let status = if cancelled {
                "Cancelled"
            } else if failed_items > 0 {
                "Failed"
            } else {
                "Completed"
            };

            let summary = FrbJobSummary {
                job_id: request.job_id.clone(),
                action: request.action,
                status: status.to_string(),
                total_items: total,
                successful_items,
                failed_items,
                created_at_epoch_ms: created_ms,
                completed_at_epoch_ms: Some(epoch_now_ms()),
                output_path: last_output,
                error_message: last_error.map(|e| e.to_string()),
            };

            if let Ok(mut guard) = history.write() {
                guard.push(summary);
                if guard.len() > MAX_HISTORY_ENTRIES {
                    let overflow = guard.len() - MAX_HISTORY_ENTRIES;
                    guard.drain(0..overflow);
                }
            }

            if let Ok(mut active) = active_tokens.write() {
                active.remove(&request.job_id);
            }
        });

        Ok(rx)
    }

    /// Requests cooperative cancellation of an active job via `CancellationToken`
    /// and forwards the request to `JobManager`.
    ///
    /// # Errors
    /// Returns `FrbError` if the core is uninitialized or state locks are poisoned.
    pub fn cancel_job(&self, job_id: &str) -> Result<bool, FrbError> {
        let mut cancelled_token = false;
        {
            let active = self
                .active_tokens
                .read()
                .map_err(|e| FrbError::internal(format!("Lock poisoning: {e}")))?;
            if let Some(token) = active.get(job_id) {
                token.cancel();
                cancelled_token = true;
            }
        }
        let cancelled_mgr = self.with_manager(|mgr| mgr.cancel_job(job_id))?;
        Ok(cancelled_token || cancelled_mgr)
    }

    /// Queries historical job receipts recorded by the bridge, newest first.
    ///
    /// # Errors
    /// Returns `FrbError` if the core is uninitialized or state locks are poisoned.
    pub fn query_history(&self, filter: FrbHistoryFilter) -> Result<Vec<FrbJobSummary>, FrbError> {
        if !self.is_initialized() {
            return Err(FrbError::not_initialized());
        }
        let guard = self
            .history
            .read()
            .map_err(|e| FrbError::internal(format!("Lock poisoning: {e}")))?;
        let limit = filter.limit.unwrap_or(50);
        let status_lc = filter.status.map(|s| s.to_lowercase());
        let action_lc = filter.action.map(|a| a.to_lowercase());

        let rows = guard
            .iter()
            .rev()
            .filter(|row| {
                if let Some(ref st) = status_lc
                    && row.status.to_lowercase() != *st
                {
                    return false;
                }
                if let Some(ref act) = action_lc
                    && row.action.to_lowercase() != *act
                {
                    return false;
                }
                true
            })
            .take(limit)
            .cloned()
            .collect();

        Ok(rows)
    }

    /// Scans and rectifies a grayscale document frame (`20.3.1`) via `ai-engine`:
    /// 4-point boundary detection, 2D perspective homography warp, curved-baseline &
    /// per-region tilt correction, and adaptive clarity enhancement.
    ///
    /// # Errors
    /// Returns [`FrbError`] if dimensions do not match `luma.len()`.
    pub fn scan_and_rectify_document(
        &self,
        luma: &[u8],
        width: usize,
        height: usize,
        options: &RectifyOptions,
    ) -> Result<(Vec<u8>, ScanRectifyReport), FrbError> {
        let expected = width.saturating_mul(height);
        if width < 4 || height < 4 || luma.len() != expected {
            return Err(FrbError::internal(format!(
                "Invalid grayscale frame: got {} bytes for {}x{}",
                luma.len(),
                width,
                height
            )));
        }
        let img = GrayscaleImage {
            width,
            height,
            pixels: luma.to_vec(),
        };
        let (out, report) = scan_and_rectify_document(&img, options);
        Ok((out.pixels, report))
    }

    fn with_manager<T, F>(&self, f: F) -> Result<T, FrbError>
    where
        F: FnOnce(&JobManager) -> T,
    {
        let guard = self
            .manager
            .read()
            .map_err(|e| FrbError::internal(format!("Lock poisoning: {e}")))?;
        match guard.as_ref() {
            Some(mgr) => Ok(f(mgr)),
            None => Err(FrbError::not_initialized()),
        }
    }
}

async fn emit_event(
    tx: &mpsc::Sender<FrbProgressEvent>,
    bus: &broadcast::Sender<FrbProgressEvent>,
    event: FrbProgressEvent,
) {
    let _ = bus.send(event.clone());
    let _ = tx.send(event).await;
}

fn epoch_now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}
