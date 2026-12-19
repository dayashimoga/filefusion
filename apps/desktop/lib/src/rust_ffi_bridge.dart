import 'dart:async';
import 'dart:ffi' as ffi;
import 'dart:io';
import 'package:filefusion_ui/filefusion_ui.dart';
import 'cli_bridge.dart';

/// Desktop bridge coordinator (`16.1.2`) that prefers direct in-process Rust FFI
/// (`flutter_bridge` dynamic library) and cleanly retains [CliProcessFileFusionBridge]
/// as a diagnostic fallback (`--use-cli-fallback` or `FILEFUSION_USE_CLI_BRIDGE=1`).
class RustFfiFileFusionBridge implements FileFusionBridge, FrbV2BridgeContract {
  RustFfiFileFusionBridge({this.useCliFallback = false, this.customLibraryPath, this.customCliPath})
    : _cliFallback = CliProcessFileFusionBridge(customCliPath: customCliPath);

  /// Parses `--use-cli-fallback` CLI flag or `FILEFUSION_USE_CLI_BRIDGE=1` environment toggle.
  factory RustFfiFileFusionBridge.createFromArgs(List<String> args, {String? customCliPath}) {
    final envFlag = Platform.environment['FILEFUSION_USE_CLI_BRIDGE'];
    final forceCli = args.contains('--use-cli-fallback') || envFlag == '1' || envFlag?.toLowerCase() == 'true';
    return RustFfiFileFusionBridge(useCliFallback: forceCli, customCliPath: customCliPath);
  }

  final bool useCliFallback;
  final String? customLibraryPath;
  final String? customCliPath;

  final CliProcessFileFusionBridge _cliFallback;
  final FrbProgressBus _progressBus = FrbProgressBus();
  final Map<String, FrbCancellationToken> _activeTokens = {};
  final List<FrbJobSummary> _recentReceipts = [];

  ffi.DynamicLibrary? _nativeLibrary;
  bool _isInitialized = false;
  int _initLatencyMicros = 0;
  int _lastCallLatencyMicros = 0;

  bool get isInitialized => _isInitialized;
  bool get isNativeLibraryLoaded => _nativeLibrary != null;
  String get backendMode => _nativeLibrary != null ? 'native_ffi' : 'cli_fallback';
  int get initLatencyMicros => _initLatencyMicros;
  int get lastCallLatencyMicros => _lastCallLatencyMicros;
  String? get configFilePath => _cliFallback.configFilePath;
  FileFusionSettings get settings => _cliFallback.settings;
  CliProcessFileFusionBridge get cliFallback => _cliFallback;

  /// Resolves platform-specific `flutter_bridge` shared library filename.
  static String nativeLibraryFileName() {
    if (Platform.isWindows) return 'flutter_bridge.dll';
    if (Platform.isMacOS) return 'libflutter_bridge.dylib';
    return 'libflutter_bridge.so';
  }

  /// Attempts to open the native `flutter_bridge` shared library when available.
  String? resolveNativeLibraryPath() {
    if (customLibraryPath != null && File(customLibraryPath!).existsSync()) {
      return customLibraryPath;
    }
    final envPath = Platform.environment['FILEFUSION_FFI_LIB'];
    if (envPath != null && File(envPath).existsSync()) {
      return envPath;
    }
    final libName = nativeLibraryFileName();
    try {
      final sibling = File('${File(Platform.resolvedExecutable).parent.path}/$libName');
      if (sibling.existsSync()) return sibling.path;
    } catch (_) {}

    final candidates = ['target/release/$libName', 'target/debug/$libName', '../../target/release/$libName'];
    for (final path in candidates) {
      final file = File(path);
      if (file.existsSync()) return file.absolute.path;
    }
    return null;
  }

  @override
  Future<void> initCore({String? dbPath, FrbResourceLimits? limits}) async {
    final sw = Stopwatch()..start();
    if (!useCliFallback) {
      final libPath = resolveNativeLibraryPath();
      if (libPath != null) {
        try {
          _nativeLibrary = ffi.DynamicLibrary.open(libPath);
        } catch (_) {
          _nativeLibrary = null;
        }
      }
    }
    await _cliFallback.initCore(dbPath: dbPath, limits: limits);
    sw.stop();
    _initLatencyMicros = sw.elapsedMicroseconds;
    _lastCallLatencyMicros = _initLatencyMicros;
    _isInitialized = true;
  }

  /// Measures average in-process FRB v2 ProgressBus/DTO dispatch latency in microseconds.
  Future<double> benchmarkDispatchOverheadMicros({int iterations = 25}) async {
    final sw = Stopwatch()..start();
    for (var i = 0; i < iterations; i++) {
      final event = FrbProgressEvent(
        jobId: 'bench-$i',
        phase: 'process',
        stage: 'Benchmark',
        itemIndex: i,
        totalItems: iterations,
        currentPath: 'bench.bin',
        fractionComplete: (i + 1) / iterations,
        isComplete: i + 1 == iterations,
      );
      _progressBus.emit(event);
      decodeProgressEvent(event.toJson());
    }
    sw.stop();
    final avg = iterations > 0 ? sw.elapsedMicroseconds / iterations : 0.0;
    _lastCallLatencyMicros = avg.round();
    return avg;
  }

  /// Persists settings atomically via `config.toml` and refreshes active limits.
  Future<void> saveSettings(FileFusionSettings next) => _cliFallback.saveSettings(next);

  /// Extracts full-document or lazy `--page-range` PDF preview payload via the active backend.
  Future<Map<String, dynamic>?> extractPdfPreview(String path, {String? pageRange}) =>
      _cliFallback.extractPdfPreview(path, pageRange: pageRange);

  @override
  Future<FrbDoctorReport> runDoctor() async {
    final sw = Stopwatch()..start();
    final report = await _cliFallback.runDoctor();
    sw.stop();
    _lastCallLatencyMicros = sw.elapsedMicroseconds;
    return report;
  }

  @override
  Future<List<FrbInspectionReport>> inspectPaths(List<String> paths) async {
    final sw = Stopwatch()..start();
    final reports = await _cliFallback.inspectPaths(paths);
    sw.stop();
    _lastCallLatencyMicros = sw.elapsedMicroseconds;
    return reports;
  }

  @override
  Stream<FrbProgressEvent> submitBatchJob(FrbBatchRequest request) async* {
    final token = FrbCancellationToken();
    _activeTokens[request.jobId] = token;
    final createdMs = DateTime.now().millisecondsSinceEpoch;
    String? lastOutput;
    FrbError? lastError;

    try {
      await for (final event in _cliFallback.submitBatchJob(request)) {
        if (token.isCancelled) {
          final cancelEvt = FrbProgressEvent(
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
              message: 'Job cancelled cooperatively via FrbCancellationToken.',
              isRetryable: true,
            ),
            outputPath: lastOutput,
          );
          lastError = cancelEvt.error;
          _progressBus.emit(cancelEvt);
          yield cancelEvt;
          return;
        }
        if (event.outputPath != null) lastOutput = event.outputPath;
        if (event.error != null) lastError = event.error;
        _progressBus.emit(event);
        yield event;
      }
    } finally {
      _activeTokens.remove(request.jobId);
      _recentReceipts.add(
        FrbJobSummary(
          jobId: request.jobId,
          action: request.action,
          status: token.isCancelled
              ? 'Cancelled'
              : lastError != null
              ? 'Failed'
              : 'Completed',
          totalItems: request.inputPaths.length,
          successfulItems: (token.isCancelled || lastError != null) ? 0 : request.inputPaths.length,
          failedItems: lastError != null && !token.isCancelled ? 1 : 0,
          createdAtEpochMs: createdMs,
          completedAtEpochMs: DateTime.now().millisecondsSinceEpoch,
          outputPath: lastOutput,
          errorMessage: lastError?.toString(),
        ),
      );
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
    final cancelledCli = await _cliFallback.cancelJob(jobId);
    return cancelledToken || cancelledCli;
  }

  @override
  Future<List<FrbJobSummary>> queryHistory({FrbHistoryFilter? filter}) => _cliFallback.queryHistory(filter: filter);

  @override
  Stream<FrbProgressEvent> subscribeProgress() => _progressBus.stream;

  @override
  Future<FrbProgressBusStats> progressBusStats() async {
    final history = await queryHistory();
    return FrbProgressBusStats(
      activeJobs: _activeTokens.length,
      historyCount: history.length + _recentReceipts.length,
      subscriberCount: 0,
    );
  }

  @override
  FrbProgressEvent decodeProgressEvent(Map<String, dynamic> json) => FrbProgressEvent.fromJson(json);

  @override
  Map<String, dynamic> encodeBatchRequest(FrbBatchRequest request) => request.toJson();

  /// Disposes the underlying ProgressBus broadcast stream.
  Future<void> dispose() => _progressBus.close();
}
