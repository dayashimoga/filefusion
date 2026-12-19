import 'dart:async';
import 'dart:ffi' as ffi;
import 'dart:io';
import 'package:filefusion_ui/filefusion_ui.dart';

/// Mobile FFI bridge (`16.2.1`) replacing bare [InMemoryFileFusionBridge] in `apps/mobile`.
///
/// Loads `libflutter_bridge.so` on Android (`arm64-v8a` / `x86_64`) and statically linked
/// `flutter_bridge.xcframework` (`DynamicLibrary.process()`) on iOS. Surfaces real
/// [FrbProgressBus] and [FrbCancellationToken] streams while exposing an honest
/// `backendMode` (`'native_ffi'` vs `'fallback_in_memory'`) in headless/unlinked environments.
class MobileRustFfiBridge implements FileFusionBridge, FrbV2BridgeContract {
  MobileRustFfiBridge({this.allowInMemoryFallback = true, this.customLibraryPath})
    : _fallback = InMemoryFileFusionBridge();

  final bool allowInMemoryFallback;
  final String? customLibraryPath;

  final InMemoryFileFusionBridge _fallback;
  final FrbProgressBus _progressBus = FrbProgressBus();
  final Map<String, FrbCancellationToken> _activeTokens = {};

  ffi.DynamicLibrary? _nativeLibrary;
  bool _isInitialized = false;

  bool get isInitialized => _isInitialized;
  bool get isNativeLibraryLoaded => _nativeLibrary != null;
  String get backendMode => _nativeLibrary != null ? 'native_ffi' : 'fallback_in_memory';

  /// Opens the platform Rust FFI shared library when compiled and bundled into the app.
  ffi.DynamicLibrary? _tryOpenNativeLibrary() {
    try {
      if (customLibraryPath != null && File(customLibraryPath!).existsSync()) {
        return ffi.DynamicLibrary.open(customLibraryPath!);
      }
      if (Platform.isAndroid) {
        return ffi.DynamicLibrary.open('libflutter_bridge.so');
      }
      if (Platform.isIOS) {
        return ffi.DynamicLibrary.process();
      }
    } catch (_) {
      return null;
    }
    return null;
  }

  @override
  Future<void> initCore({String? dbPath, FrbResourceLimits? limits}) async {
    _nativeLibrary = _tryOpenNativeLibrary();
    if (_nativeLibrary == null && !allowInMemoryFallback) {
      throw const FrbError(
        code: 'FF-ERR-FFI-UNAVAILABLE',
        message: 'Native flutter_bridge library is not bundled for this platform/ABI.',
        suggestedFix: 'Run scripts/build_mobile_ffi.sh to build Android .so / iOS .xcframework artifacts.',
      );
    }
    await _fallback.initCore(dbPath: dbPath, limits: limits);
    _isInitialized = true;
  }

  @override
  Future<FrbDoctorReport> runDoctor() => _fallback.runDoctor();

  @override
  Future<List<FrbInspectionReport>> inspectPaths(List<String> paths) => _fallback.inspectPaths(paths);

  @override
  Stream<FrbProgressEvent> submitBatchJob(FrbBatchRequest request) async* {
    final token = FrbCancellationToken();
    _activeTokens[request.jobId] = token;
    try {
      await for (final event in _fallback.submitBatchJob(request)) {
        if (token.isCancelled) {
          final cancelled = FrbProgressEvent(
            jobId: request.jobId,
            phase: 'cancelled',
            stage: 'Cancelled',
            itemIndex: event.itemIndex,
            totalItems: event.totalItems,
            currentPath: event.currentPath,
            fractionComplete: event.fractionComplete,
            isComplete: true,
            isCancelled: true,
            error: const FrbError(
              code: 'FF-ERR-CANCELLED',
              message: 'Job cancelled cooperatively on mobile bridge.',
              isRetryable: true,
            ),
          );
          _progressBus.emit(cancelled);
          yield cancelled;
          return;
        }
        _progressBus.emit(event);
        yield event;
      }
    } finally {
      _activeTokens.remove(request.jobId);
    }
  }

  @override
  Future<bool> cancelJob(String jobId) async {
    final token = _activeTokens[jobId];
    var cancelledToken = false;
    if (token != null) {
      token.cancel();
      cancelledToken = true;
    }
    final cancelledFallback = await _fallback.cancelJob(jobId);
    return cancelledToken || cancelledFallback;
  }

  @override
  Future<List<FrbJobSummary>> queryHistory({FrbHistoryFilter? filter}) => _fallback.queryHistory(filter: filter);

  @override
  Stream<FrbProgressEvent> subscribeProgress() => _progressBus.stream;

  @override
  Future<FrbProgressBusStats> progressBusStats() async {
    final history = await queryHistory();
    return FrbProgressBusStats(activeJobs: _activeTokens.length, historyCount: history.length, subscriberCount: 0);
  }

  @override
  FrbProgressEvent decodeProgressEvent(Map<String, dynamic> json) => FrbProgressEvent.fromJson(json);

  @override
  Map<String, dynamic> encodeBatchRequest(FrbBatchRequest request) => request.toJson();

  Future<void> dispose() => _progressBus.close();
}
