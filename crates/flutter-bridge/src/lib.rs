//! `flutter-bridge` — FFI translation layer for `FileFusion` Flutter UI.
//!
//! Provides safe typed DTOs and entrypoint coordination connecting Flutter
//! Desktop and Mobile applications to `JobManager`, `file-core`, and `codec-registry`.
//!
//! Enforces `#![forbid(unsafe_code)]` and zero business logic per `MOD-RULE-03`.

#![forbid(unsafe_code)]

pub mod api;
pub mod models;

pub use api::FlutterBridge;
pub use models::{
    FrbBatchRequest, FrbCodecInfo, FrbDoctorReport, FrbError, FrbHistoryFilter,
    FrbInspectionReport, FrbJobSummary, FrbProgressBusStats, FrbProgressEvent, FrbResourceLimits,
    FrbToolInfo,
};

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::assert_is_empty
)]
mod tests {
    use super::*;
    use std::fs;

    #[tokio::test]
    async fn test_bridge_lifecycle_and_doctor() {
        let bridge = FlutterBridge::new();
        assert!(!bridge.is_initialized());

        // Doctor can run before core initialization
        let doctor = bridge.run_doctor().expect("doctor should succeed");
        assert!(!doctor.platform.is_empty());
        assert!(!doctor.available_codecs.is_empty());

        // Initialize in-memory
        bridge
            .init_core(None, Some(FrbResourceLimits::default()))
            .expect("init_core should succeed");
        assert!(bridge.is_initialized());

        // Inspect temporary test file
        let tmp = std::env::temp_dir().join(format!("ff_frb_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let sample = tmp.join("test.txt");
        fs::write(&sample, b"Hello FileFusion Flutter Bridge!").expect("write");

        let reports = bridge
            .inspect_paths(&[sample.to_string_lossy().to_string()])
            .expect("inspect_paths");
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].format.to_lowercase(), "plaintext");
        assert_eq!(reports[0].size_bytes, 32);
        assert!(!reports[0].is_spoofed);

        // Cancel job query
        let cancelled = bridge.cancel_job("non-existent-job").expect("cancel_job");
        assert!(!cancelled);

        // Query history
        let history = bridge
            .query_history(FrbHistoryFilter::default())
            .expect("query_history");
        assert!(history.is_empty());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn test_submit_batch_job_stream() {
        let bridge = FlutterBridge::new();
        bridge.init_core(None, None).expect("init_core");

        let tmp = std::env::temp_dir().join(format!("ff_frb_batch_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let file1 = tmp.join("item1.txt");
        let file2 = tmp.join("item2.txt");
        fs::write(&file1, b"item 1").expect("write");
        fs::write(&file2, b"item 2").expect("write");

        let mut rx = bridge
            .submit_batch_job(FrbBatchRequest {
                job_id: "test-batch-001".to_string(),
                action: "inspect".to_string(),
                input_paths: vec![
                    file1.to_string_lossy().to_string(),
                    file2.to_string_lossy().to_string(),
                ],
                output_dir: None,
                target_format: None,
                preset_name: None,
                options_json: None,
            })
            .expect("submit");

        let mut events = Vec::new();
        while let Some(evt) = rx.recv().await {
            let is_done = evt.is_complete;
            events.push(evt);
            if is_done {
                break;
            }
        }

        assert!(!events.is_empty());
        let last = events.last().expect("last event");
        assert!(last.is_complete);
        assert!(!last.is_cancelled);
        assert_eq!(last.phase, "done");
        assert_eq!(last.fraction_complete, 1.0);
        assert_eq!(last.total_bytes, 12);

        // Allow task tail to persist summary receipt
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        let history = bridge
            .query_history(FrbHistoryFilter {
                limit: Some(10),
                status: Some("Completed".to_string()),
                action: Some("inspect".to_string()),
            })
            .expect("query_history");
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].job_id, "test-batch-001");
        assert_eq!(history[0].successful_items, 2);

        let stats = bridge.progress_bus_stats().expect("stats");
        assert_eq!(stats.history_count, 1);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn test_progress_bus_broadcast_and_v2_roundtrip() {
        let bridge = FlutterBridge::new();
        bridge.init_core(None, None).expect("init_core");
        let mut bus_rx = bridge.subscribe_progress();

        let stats = bridge.progress_bus_stats().expect("stats");
        assert_eq!(stats.subscriber_count, 1);

        let mut rx = bridge
            .submit_batch_job(FrbBatchRequest {
                job_id: "bus-empty-001".to_string(),
                action: "inspect".to_string(),
                input_paths: Vec::new(),
                output_dir: None,
                target_format: None,
                preset_name: None,
                options_json: None,
            })
            .expect("submit empty");

        let direct_evt = rx.recv().await.expect("direct event");
        let bus_evt = bus_rx.recv().await.expect("bus event");
        assert_eq!(direct_evt.job_id, "bus-empty-001");
        assert_eq!(direct_evt, bus_evt);
        assert!(bus_evt.is_complete);
    }

    #[test]
    fn test_dto_json_roundtrip() {
        let limits = FrbResourceLimits::default();
        let json = serde_json::to_string(&limits).expect("serialize");
        let back: FrbResourceLimits = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(limits, back);

        let err = FrbError::not_initialized();
        let json_err = serde_json::to_string(&err).expect("serialize err");
        let back_err: FrbError = serde_json::from_str(&json_err).expect("deserialize err");
        assert_eq!(err, back_err);

        let evt = FrbProgressEvent {
            job_id: "evt-1".to_string(),
            phase: "verify".to_string(),
            stage: "Verifying".to_string(),
            item_index: 1,
            total_items: 2,
            bytes_processed: 512,
            total_bytes: 1024,
            current_path: "sample.pdf".to_string(),
            fraction_complete: 0.5,
            eta_ms: Some(1200),
            is_complete: false,
            is_cancelled: false,
            error: None,
            output_path: Some("sample_out.pdf".to_string()),
        };
        let evt_json = serde_json::to_string(&evt).expect("serialize evt");
        let evt_back: FrbProgressEvent = serde_json::from_str(&evt_json).expect("deserialize evt");
        assert_eq!(evt, evt_back);
    }
}
