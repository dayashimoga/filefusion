import 'dart:async';
import 'bridge_contract.dart';
import 'frb_models.dart';

/// In-memory bridge implementation for unit testing and headless UI validation.
class InMemoryFileFusionBridge implements FileFusionBridge {
  InMemoryFileFusionBridge({this.simulateLatency = false});

  final bool simulateLatency;
  bool _isInitialized = false;
  FrbResourceLimits _limits = const FrbResourceLimits();
  final List<FrbJobSummary> _history = [];
  final Set<String> _cancelledJobs = {};

  bool get isInitialized => _isInitialized;
  FrbResourceLimits get limits => _limits;

  @override
  Future<void> initCore({String? dbPath, FrbResourceLimits? limits}) async {
    if (simulateLatency) {
      await Future<void>.delayed(const Duration(milliseconds: 20));
    }
    _limits = limits ?? const FrbResourceLimits();
    _isInitialized = true;
  }

  @override
  Future<FrbDoctorReport> runDoctor() async {
    if (simulateLatency) {
      await Future<void>.delayed(const Duration(milliseconds: 20));
    }
    return const FrbDoctorReport(
      platform: 'windows',
      rustVersion: '0.1.0-alpha.1',
      osInfo: 'Windows (x86_64)',
      availableCodecs: [
        FrbCodecInfo(
          name: 'zstd',
          format: 'zst',
          tier: 'Tier1BuiltIn',
          license: 'BSD-3-Clause',
        ),
        FrbCodecInfo(
          name: 'oxipng',
          format: 'png',
          tier: 'Tier1BuiltIn',
          license: 'MIT',
        ),
        FrbCodecInfo(
          name: 'ravif',
          format: 'avif',
          tier: 'Tier1BuiltIn',
          license: 'BSD-3-Clause',
        ),
      ],
      externalTools: [
        FrbToolInfo(name: 'ffmpeg', installed: false),
        FrbToolInfo(name: 'tesseract', installed: false),
      ],
      hardwareAccel: ['None'],
      allHealthy: true,
    );
  }

  @override
  Future<List<FrbInspectionReport>> inspectPaths(List<String> paths) async {
    if (!_isInitialized) {
      throw const FrbError(
        code: 'FF-ERR-UNINITIALIZED',
        message: 'Core engine is not initialized. Call initCore first.',
      );
    }
    if (simulateLatency) {
      await Future<void>.delayed(const Duration(milliseconds: 20));
    }

    return paths.map((path) {
      final ext = path.contains('.') ? path.split('.').last.toLowerCase() : '';
      return FrbInspectionReport(
        path: path,
        format: ext.isEmpty ? 'unknown' : ext,
        domain: _resolveDomain(ext),
        sizeBytes: 1024,
        mime: _resolveMime(ext),
        isSpoofed: false,
        detectedExtension: ext.isEmpty ? null : ext,
        actualExtension: ext.isEmpty ? null : ext,
        sha256:
            'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855',
        blake3:
            'af1349b4f53f1a04c264a01225fc8b05284bfcbdbe6a75b442182db51043def7',
        entropy: 4.5,
        recommendedAction: 'Compress',
        streamsSummary: ['Stream 0: main content'],
      );
    }).toList();
  }

  @override
  Stream<FrbProgressEvent> submitBatchJob(FrbBatchRequest request) async* {
    if (!_isInitialized) {
      throw const FrbError(
        code: 'FF-ERR-UNINITIALIZED',
        message: 'Core engine is not initialized. Call initCore first.',
      );
    }

    final total = request.inputPaths.length;
    if (total == 0) {
      yield FrbProgressEvent(
        jobId: request.jobId,
        stage: 'Completed',
        itemIndex: 0,
        totalItems: 0,
        currentPath: '',
        fractionComplete: 1.0,
        isComplete: true,
      );
      return;
    }

    var successCount = 0;
    for (var i = 0; i < total; i++) {
      if (_cancelledJobs.contains(request.jobId)) {
        yield FrbProgressEvent(
          jobId: request.jobId,
          stage: 'Cancelled',
          itemIndex: i,
          totalItems: total,
          currentPath: request.inputPaths[i],
          fractionComplete: i / total,
          isComplete: true,
          error: const FrbError(
            code: 'FF-ERR-CANCELLED',
            message: 'Job was cancelled by caller.',
          ),
        );
        return;
      }

      yield FrbProgressEvent(
        jobId: request.jobId,
        stage: 'Processing item ${i + 1} of $total',
        itemIndex: i,
        totalItems: total,
        currentPath: request.inputPaths[i],
        fractionComplete: i / total,
        isComplete: false,
      );

      if (simulateLatency) {
        await Future<void>.delayed(const Duration(milliseconds: 10));
      }
      successCount++;

      final isLast = i + 1 == total;
      if (isLast) {
        _history.add(
          FrbJobSummary(
            jobId: request.jobId,
            action: request.action,
            status: 'Completed',
            totalItems: total,
            successfulItems: successCount,
            failedItems: 0,
            createdAtEpochMs: DateTime.now().millisecondsSinceEpoch,
            completedAtEpochMs: DateTime.now().millisecondsSinceEpoch,
            outputPath: '${request.inputPaths[i]}.out',
          ),
        );
      }

      yield FrbProgressEvent(
        jobId: request.jobId,
        stage: isLast ? 'Completed' : 'Processed item ${i + 1} of $total',
        itemIndex: i,
        totalItems: total,
        currentPath: request.inputPaths[i],
        fractionComplete: (i + 1) / total,
        isComplete: isLast,
        outputPath: '${request.inputPaths[i]}.out',
      );
    }
  }

  @override
  Future<bool> cancelJob(String jobId) async {
    _cancelledJobs.add(jobId);
    return true;
  }

  @override
  Future<List<FrbJobSummary>> queryHistory({FrbHistoryFilter? filter}) async {
    var result = List<FrbJobSummary>.from(_history);
    if (filter?.status != null) {
      result = result
          .where((j) => j.status.toLowerCase() == filter!.status!.toLowerCase())
          .toList();
    }
    if (filter?.action != null) {
      result = result
          .where((j) => j.action.toLowerCase() == filter!.action!.toLowerCase())
          .toList();
    }
    final limit = filter?.limit ?? 50;
    if (result.length > limit) {
      result = result.sublist(0, limit);
    }
    return result;
  }

  String _resolveDomain(String ext) {
    switch (ext) {
      case 'png':
      case 'jpg':
      case 'jpeg':
      case 'webp':
      case 'avif':
        return 'Image';
      case 'mp4':
      case 'mkv':
      case 'mov':
        return 'Video';
      case 'mp3':
      case 'flac':
      case 'wav':
        return 'Audio';
      case 'pdf':
      case 'docx':
      case 'xlsx':
        return 'Document';
      case 'zip':
      case 'tar':
      case 'gz':
      case 'zst':
        return 'Archive';
      default:
        return 'General';
    }
  }

  String _resolveMime(String ext) {
    switch (ext) {
      case 'png':
        return 'image/png';
      case 'jpg':
      case 'jpeg':
        return 'image/jpeg';
      case 'webp':
        return 'image/webp';
      case 'pdf':
        return 'application/pdf';
      case 'zip':
        return 'application/zip';
      default:
        return 'application/octet-stream';
    }
  }
}
