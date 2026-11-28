import 'dart:async';
import 'frb_models.dart';

/// Abstract contract for communicating with the FileFusion Rust core engine.
///
/// Implemented by [NativeFileFusionBridge] for FFI / platform channels and
/// [InMemoryFileFusionBridge] for unit testing and headless UI validation.
abstract class FileFusionBridge {
  /// Initializes the underlying Rust JobManager with optional SQLite persistence and limits.
  Future<void> initCore({String? dbPath, FrbResourceLimits? limits});

  /// Runs doctor diagnostics assessing codec registry, external tools, and hardware acceleration.
  Future<FrbDoctorReport> runDoctor();

  /// Inspects one or more files on disk, returning format signatures, digests, and spoofing flags.
  Future<List<FrbInspectionReport>> inspectPaths(List<String> paths);

  /// Submits a batch processing job, returning a real-time progress event stream.
  Stream<FrbProgressEvent> submitBatchJob(FrbBatchRequest request);

  /// Requests cooperative cancellation of an active job by ID.
  Future<bool> cancelJob(String jobId);

  /// Queries historical job receipts from the SQLite persistence store.
  Future<List<FrbJobSummary>> queryHistory({FrbHistoryFilter? filter});
}
