import 'dart:async';
import 'package:flutter/foundation.dart';
import '../bridge/bridge_contract.dart';
import '../bridge/frb_models.dart';

/// Core application controller orchestrating backend lifecycle, inspection,
/// and batch execution state across Desktop and Mobile shells.
class FileFusionCoreController extends ChangeNotifier {
  FileFusionCoreController({required this.bridge});

  final FileFusionBridge bridge;

  bool _isInitialized = false;
  bool _isBusy = false;
  FrbDoctorReport? _doctorReport;
  List<FrbInspectionReport> _inspections = [];
  final List<FrbProgressEvent> _activeEvents = [];
  List<FrbJobSummary> _history = [];
  String? _lastError;

  bool get isInitialized => _isInitialized;
  bool get isBusy => _isBusy;
  FrbDoctorReport? get doctorReport => _doctorReport;
  List<FrbInspectionReport> get inspections => List.unmodifiable(_inspections);
  List<FrbProgressEvent> get activeEvents => List.unmodifiable(_activeEvents);
  List<FrbJobSummary> get history => List.unmodifiable(_history);
  String? get lastError => _lastError;

  /// Initializes the underlying Rust Core engine.
  Future<void> initializeCore({String? dbPath, FrbResourceLimits? limits}) async {
    _setBusy(true);
    _lastError = null;
    try {
      await bridge.initCore(dbPath: dbPath, limits: limits);
      _isInitialized = true;
      await refreshHistory();
    } catch (e) {
      _lastError = e.toString();
      rethrow;
    } finally {
      _setBusy(false);
    }
  }

  /// Runs doctor diagnostics to probe active codecs, external tools, and HW acceleration.
  Future<FrbDoctorReport> runDoctorDiagnostics() async {
    _setBusy(true);
    _lastError = null;
    try {
      final rep = await bridge.runDoctor();
      _doctorReport = rep;
      notifyListeners();
      return rep;
    } catch (e) {
      _lastError = e.toString();
      rethrow;
    } finally {
      _setBusy(false);
    }
  }

  /// Inspects one or more files on disk, storing the results in [inspections].
  Future<List<FrbInspectionReport>> inspectFiles(List<String> paths) async {
    _setBusy(true);
    _lastError = null;
    try {
      final results = await bridge.inspectPaths(paths);
      _inspections = results;
      notifyListeners();
      return results;
    } catch (e) {
      _lastError = e.toString();
      rethrow;
    } finally {
      _setBusy(false);
    }
  }

  /// Submits a batch job and streams progress events into [activeEvents].
  Stream<FrbProgressEvent> submitBatch(FrbBatchRequest request) {
    final completedJobIds = _activeEvents.where((e) => e.isComplete).map((e) => e.jobId).toSet();
    _activeEvents.removeWhere((e) => e.jobId == request.jobId || completedJobIds.contains(e.jobId));
    final stream = bridge.submitBatchJob(request);
    // Refresh history so the newly submitted task is visible immediately
    refreshHistory();
    return stream.transform(
      StreamTransformer<FrbProgressEvent, FrbProgressEvent>.fromHandlers(
        handleData: (event, sink) {
          _activeEvents.add(event);
          if (event.isComplete) {
            refreshHistory();
          }
          notifyListeners();
          sink.add(event);
        },
        handleDone: (sink) {
          refreshHistory();
          sink.close();
        },
      ),
    );
  }

  /// Refreshes historical job list from the underlying bridge.
  Future<List<FrbJobSummary>> refreshHistory({FrbHistoryFilter? filter}) async {
    try {
      final list = await bridge.queryHistory(filter: filter);
      _history = list;
      notifyListeners();
      return list;
    } catch (_) {
      return _history;
    }
  }

  /// Clears transaction history.
  Future<void> clearHistory() async {
    _history = [];
    _activeEvents.clear();
    notifyListeners();
  }

  /// Requests cooperative cancellation of an active job.
  Future<bool> cancelActiveJob(String jobId) async {
    final result = await bridge.cancelJob(jobId);
    _activeEvents.removeWhere((e) => e.jobId == jobId);
    await refreshHistory();
    notifyListeners();
    return result;
  }

  /// Clears current inspected files.
  void clearInspections() {
    _inspections = [];
    notifyListeners();
  }

  /// Removes a single inspected file by index.
  void removeInspection(int index) {
    if (index >= 0 && index < _inspections.length) {
      _inspections.removeAt(index);
      notifyListeners();
    }
  }

  void _setBusy(bool value) {
    _isBusy = value;
    notifyListeners();
  }
}
