/// Typed Dart bindings surface mirroring `crates/flutter-bridge` v2 (`api.rs` / `models.rs`).
///
/// Generated-parity contract target for `crates/flutter-bridge/flutter_rust_bridge.yaml`.
/// Re-run `flutter_rust_bridge_codegen generate --config-file crates/flutter-bridge/flutter_rust_bridge.yaml`
/// once the codegen binary is available to emit native C/Dart FFI glue.
library;

import 'dart:async';
import 'frb_models.dart';

/// Cooperative cancellation handle mirroring `file_core::CancellationToken`.
class FrbCancellationToken {
  bool _isCancelled = false;
  final _listeners = <void Function()>[];

  bool get isCancelled => _isCancelled;

  /// Marks this token cancelled and notifies registered listeners synchronously.
  void cancel() {
    if (_isCancelled) return;
    _isCancelled = true;
    for (final listener in List<void Function()>.from(_listeners)) {
      listener();
    }
    _listeners.clear();
  }

  /// Registers a callback invoked immediately if already cancelled, else upon `cancel()`.
  void onCancelled(void Function() callback) {
    if (_isCancelled) {
      callback();
    } else {
      _listeners.add(callback);
    }
  }
}

/// Broadcast event stream mirroring `crates/flutter-bridge` v2 `ProgressBus`.
class FrbProgressBus {
  final _controller = StreamController<FrbProgressEvent>.broadcast();

  /// Stream of live progress events across all submitted jobs.
  Stream<FrbProgressEvent> get stream => _controller.stream;

  /// Publishes a single typed progress event to all active subscribers.
  void emit(FrbProgressEvent event) {
    if (!_controller.isClosed) {
      _controller.add(event);
    }
  }

  /// Filters the broadcast stream to a single job ID.
  Stream<FrbProgressEvent> streamForJob(String jobId) {
    return stream.where((event) => event.jobId == jobId);
  }

  /// Closes the underlying broadcast stream controller.
  Future<void> close() async {
    if (!_controller.isClosed) {
      await _controller.close();
    }
  }
}

/// Extended FRB v2 contract exposing ProgressBus subscriptions and bus telemetry.
abstract class FrbV2BridgeContract {
  /// Subscribes to the bridge-wide broadcast ProgressBus stream.
  Stream<FrbProgressEvent> subscribeProgress();

  /// Queries live ProgressBus active-job, history, and subscriber counts.
  Future<FrbProgressBusStats> progressBusStats();

  /// Decodes a raw JSON `FrbProgressEvent` emitted across FFI.
  FrbProgressEvent decodeProgressEvent(Map<String, dynamic> json) => FrbProgressEvent.fromJson(json);

  /// Encodes a batch request into canonical snake_case JSON matching Rust `serde`.
  Map<String, dynamic> encodeBatchRequest(FrbBatchRequest request) => request.toJson();
}
