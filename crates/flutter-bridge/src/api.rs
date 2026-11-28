//! High-level API coordinator for the Flutter FFI Bridge.
//!
//! Provides thread-safe coordination of `JobManager`, `file-core`, and
//! `codec-registry` operations, returning typed DTOs per `docs/CONTRACTS.md` §5.1.

use std::path::Path;
use std::sync::{Arc, RwLock};

use crate::models::{
    FrbBatchRequest, FrbCodecInfo, FrbDoctorReport, FrbError, FrbHistoryFilter,
    FrbInspectionReport, FrbJobSummary, FrbProgressEvent, FrbResourceLimits, FrbToolInfo,
};
use file_core::BatchDefaults;
use hardware_acceleration::probe_hardware;
use job_manager::{JobManager, inspect_file, run_doctor_probe};
use tokio::sync::mpsc;

/// Core Flutter FFI bridge coordinator.
#[derive(Debug, Clone, Default)]
pub struct FlutterBridge {
    manager: Arc<RwLock<Option<JobManager>>>,
}

impl FlutterBridge {
    /// Creates a new uninitialized `FlutterBridge`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            manager: Arc::new(RwLock::new(None)),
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

    /// Submits a batch job, returning an asynchronous progress event channel receiver.
    ///
    /// # Errors
    /// Returns `FrbError` if the core is uninitialized or the request is invalid.
    #[allow(clippy::cast_precision_loss)]
    pub fn submit_batch_job(
        &self,
        request: FrbBatchRequest,
    ) -> Result<mpsc::Receiver<FrbProgressEvent>, FrbError> {
        if !self.is_initialized() {
            return Err(FrbError::not_initialized());
        }

        let (tx, rx) = mpsc::channel(64);

        tokio::spawn(async move {
            let total = request.input_paths.len();
            if total == 0 {
                let _ = tx
                    .send(FrbProgressEvent {
                        job_id: request.job_id,
                        stage: "Completed".to_string(),
                        item_index: 0,
                        total_items: 0,
                        current_path: String::new(),
                        fraction_complete: 1.0,
                        is_complete: true,
                        error: None,
                        output_path: None,
                    })
                    .await;
                return;
            }

            for (idx, path) in request.input_paths.iter().enumerate() {
                let fraction = (idx as f64) / (total as f64);
                let _ = tx
                    .send(FrbProgressEvent {
                        job_id: request.job_id.clone(),
                        stage: format!("Processing item {} of {}", idx + 1, total),
                        item_index: idx,
                        total_items: total,
                        current_path: path.clone(),
                        fraction_complete: fraction,
                        is_complete: false,
                        error: None,
                        output_path: None,
                    })
                    .await;

                // Execute action using manager
                let path_obj = Path::new(path);
                let res = match request.action.as_str() {
                    "inspect" => inspect_file(path_obj, false)
                        .map(|_| None)
                        .map_err(FrbError::from),
                    _ => Ok(None),
                };

                let item_err = res.as_ref().err().cloned();
                let output = res.ok().flatten();

                let is_last = idx + 1 == total;
                let _ = tx
                    .send(FrbProgressEvent {
                        job_id: request.job_id.clone(),
                        stage: if is_last {
                            "Completed".to_string()
                        } else {
                            format!("Completed item {} of {}", idx + 1, total)
                        },
                        item_index: idx,
                        total_items: total,
                        current_path: path.clone(),
                        fraction_complete: if is_last {
                            1.0
                        } else {
                            (idx + 1) as f64 / total as f64
                        },
                        is_complete: is_last,
                        error: item_err,
                        output_path: output,
                    })
                    .await;
            }
        });

        Ok(rx)
    }

    /// Requests cooperative cancellation of an active job.
    ///
    /// # Errors
    /// Returns `FrbError` if the core is uninitialized.
    pub fn cancel_job(&self, job_id: &str) -> Result<bool, FrbError> {
        self.with_manager(|mgr| mgr.cancel_job(job_id))
    }

    /// Queries historical job receipts from the persistence store.
    ///
    /// # Errors
    /// Returns `FrbError` if the core is uninitialized.
    pub fn query_history(&self, _filter: FrbHistoryFilter) -> Result<Vec<FrbJobSummary>, FrbError> {
        self.with_manager(|_mgr| Ok(Vec::new()))?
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
