/// Immutable Data Transfer Objects (DTOs) for the Flutter FFI Bridge.
///
/// Mirror schemas defined in `crates/flutter-bridge/src/models.rs` and
/// `docs/CONTRACTS.md` §5.1.
library;

/// Bounded resource limits configured for the core engine.
class FrbResourceLimits {
  const FrbResourceLimits({
    this.maxMemoryMb = 1024,
    this.maxWorkers = 4,
    this.maxExpansionRatio = 100,
    this.maxUncompressedBytes = 4294967296,
    this.maxArchiveDepth = 3,
    this.subprocessTimeoutSecs = 1800,
  });

  final int maxMemoryMb;
  final int maxWorkers;
  final int maxExpansionRatio;
  final int maxUncompressedBytes;
  final int maxArchiveDepth;
  final int subprocessTimeoutSecs;

  factory FrbResourceLimits.fromJson(Map<String, dynamic> json) {
    return FrbResourceLimits(
      maxMemoryMb: (json['max_memory_mb'] as num?)?.toInt() ?? 1024,
      maxWorkers: (json['max_workers'] as num?)?.toInt() ?? 4,
      maxExpansionRatio: (json['max_expansion_ratio'] as num?)?.toInt() ?? 100,
      maxUncompressedBytes: (json['max_uncompressed_bytes'] as num?)?.toInt() ?? 4294967296,
      maxArchiveDepth: (json['max_archive_depth'] as num?)?.toInt() ?? 3,
      subprocessTimeoutSecs: (json['subprocess_timeout_secs'] as num?)?.toInt() ?? 1800,
    );
  }

  Map<String, dynamic> toJson() => {
        'max_memory_mb': maxMemoryMb,
        'max_workers': maxWorkers,
        'max_expansion_ratio': maxExpansionRatio,
        'max_uncompressed_bytes': maxUncompressedBytes,
        'max_archive_depth': maxArchiveDepth,
        'subprocess_timeout_secs': subprocessTimeoutSecs,
      };

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is FrbResourceLimits &&
          runtimeType == other.runtimeType &&
          maxMemoryMb == other.maxMemoryMb &&
          maxWorkers == other.maxWorkers &&
          maxExpansionRatio == other.maxExpansionRatio &&
          maxUncompressedBytes == other.maxUncompressedBytes &&
          maxArchiveDepth == other.maxArchiveDepth &&
          subprocessTimeoutSecs == other.subprocessTimeoutSecs;

  @override
  int get hashCode => Object.hash(
        maxMemoryMb,
        maxWorkers,
        maxExpansionRatio,
        maxUncompressedBytes,
        maxArchiveDepth,
        subprocessTimeoutSecs,
      );
}

/// Structured error payload returned across FFI.
class FrbError implements Exception {
  const FrbError({
    required this.code,
    required this.message,
    this.suggestedFix,
    this.isRetryable = false,
  });

  final String code;
  final String message;
  final String? suggestedFix;
  final bool isRetryable;

  factory FrbError.fromJson(Map<String, dynamic> json) {
    return FrbError(
      code: json['code'] as String? ?? 'FF-ERR-UNKNOWN',
      message: json['message'] as String? ?? 'Unknown error',
      suggestedFix: json['suggested_fix'] as String?,
      isRetryable: json['is_retryable'] as bool? ?? false,
    );
  }

  Map<String, dynamic> toJson() => {
        'code': code,
        'message': message,
        'suggested_fix': suggestedFix,
        'is_retryable': isRetryable,
      };

  @override
  String toString() => '[$code] $message';

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is FrbError &&
          runtimeType == other.runtimeType &&
          code == other.code &&
          message == other.message &&
          suggestedFix == other.suggestedFix &&
          isRetryable == other.isRetryable;

  @override
  int get hashCode => Object.hash(code, message, suggestedFix, isRetryable);
}

/// Codec descriptor returned by doctor diagnostics.
class FrbCodecInfo {
  const FrbCodecInfo({
    required this.name,
    required this.format,
    required this.tier,
    required this.license,
  });

  final String name;
  final String format;
  final String tier;
  final String license;

  factory FrbCodecInfo.fromJson(Map<String, dynamic> json) {
    return FrbCodecInfo(
      name: json['name'] as String? ?? '',
      format: json['format'] as String? ?? '',
      tier: json['tier'] as String? ?? '',
      license: json['license'] as String? ?? '',
    );
  }

  Map<String, dynamic> toJson() => {
        'name': name,
        'format': format,
        'tier': tier,
        'license': license,
      };
}

/// External tool diagnostic snapshot.
class FrbToolInfo {
  const FrbToolInfo({
    required this.name,
    required this.installed,
    this.version,
    this.path,
  });

  final String name;
  final bool installed;
  final String? version;
  final String? path;

  factory FrbToolInfo.fromJson(Map<String, dynamic> json) {
    return FrbToolInfo(
      name: json['name'] as String? ?? '',
      installed: json['installed'] as bool? ?? false,
      version: json['version'] as String?,
      path: json['path'] as String?,
    );
  }

  Map<String, dynamic> toJson() => {
        'name': name,
        'installed': installed,
        'version': version,
        'path': path,
      };
}

/// Complete system health and doctor diagnostic report.
class FrbDoctorReport {
  const FrbDoctorReport({
    required this.platform,
    required this.rustVersion,
    required this.osInfo,
    this.availableCodecs = const [],
    this.externalTools = const [],
    this.hardwareAccel = const [],
    this.allHealthy = true,
  });

  final String platform;
  final String rustVersion;
  final String osInfo;
  final List<FrbCodecInfo> availableCodecs;
  final List<FrbToolInfo> externalTools;
  final List<String> hardwareAccel;
  final bool allHealthy;

  factory FrbDoctorReport.fromJson(Map<String, dynamic> json) {
    return FrbDoctorReport(
      platform: json['platform'] as String? ?? '',
      rustVersion: json['rust_version'] as String? ?? '',
      osInfo: json['os_info'] as String? ?? '',
      availableCodecs: (json['available_codecs'] as List<dynamic>?)
              ?.map((e) => FrbCodecInfo.fromJson(e as Map<String, dynamic>))
              .toList() ??
          const [],
      externalTools: (json['external_tools'] as List<dynamic>?)
              ?.map((e) => FrbToolInfo.fromJson(e as Map<String, dynamic>))
              .toList() ??
          const [],
      hardwareAccel: (json['hardware_accel'] as List<dynamic>?)?.map((e) => e.toString()).toList() ?? const [],
      allHealthy: json['all_healthy'] as bool? ?? true,
    );
  }

  Map<String, dynamic> toJson() => {
        'platform': platform,
        'rust_version': rustVersion,
        'os_info': osInfo,
        'available_codecs': availableCodecs.map((e) => e.toJson()).toList(),
        'external_tools': externalTools.map((e) => e.toJson()).toList(),
        'hardware_accel': hardwareAccel,
        'all_healthy': allHealthy,
      };
}

/// Single file inspection snapshot matching `docs/CONTRACTS.md` §2.2.
class FrbInspectionReport {
  const FrbInspectionReport({
    required this.path,
    required this.format,
    required this.domain,
    required this.sizeBytes,
    required this.mime,
    required this.isSpoofed,
    this.detectedExtension,
    this.actualExtension,
    required this.sha256,
    required this.blake3,
    required this.entropy,
    this.recommendedAction,
    this.streamsSummary = const [],
  });

  final String path;
  final String format;
  final String domain;
  final int sizeBytes;
  final String mime;
  final bool isSpoofed;
  final String? detectedExtension;
  final String? actualExtension;
  final String sha256;
  final String blake3;
  final double entropy;
  final String? recommendedAction;
  final List<String> streamsSummary;

  factory FrbInspectionReport.fromJson(Map<String, dynamic> json) {
    return FrbInspectionReport(
      path: json['path'] as String? ?? '',
      format: json['format'] as String? ?? '',
      domain: json['domain'] as String? ?? '',
      sizeBytes: (json['size_bytes'] as num?)?.toInt() ?? 0,
      mime: json['mime'] as String? ?? 'application/octet-stream',
      isSpoofed: json['is_spoofed'] as bool? ?? false,
      detectedExtension: json['detected_extension'] as String?,
      actualExtension: json['actual_extension'] as String?,
      sha256: json['sha256'] as String? ?? '',
      blake3: json['blake3'] as String? ?? '',
      entropy: (json['entropy'] as num?)?.toDouble() ?? 0.0,
      recommendedAction: json['recommended_action'] as String?,
      streamsSummary: (json['streams_summary'] as List<dynamic>?)?.map((e) => e.toString()).toList() ?? const [],
    );
  }

  Map<String, dynamic> toJson() => {
        'path': path,
        'format': format,
        'domain': domain,
        'size_bytes': sizeBytes,
        'mime': mime,
        'is_spoofed': isSpoofed,
        'detected_extension': detectedExtension,
        'actual_extension': actualExtension,
        'sha256': sha256,
        'blake3': blake3,
        'entropy': entropy,
        'recommended_action': recommendedAction,
        'streams_summary': streamsSummary,
      };
}

/// Batch request submission specification.
class FrbBatchRequest {
  const FrbBatchRequest({
    required this.jobId,
    required this.action,
    required this.inputPaths,
    this.outputDir,
    this.targetFormat,
    this.presetName,
    this.optionsJson,
  });

  final String jobId;
  final String action;
  final List<String> inputPaths;
  final String? outputDir;
  final String? targetFormat;
  final String? presetName;
  final String? optionsJson;

  factory FrbBatchRequest.fromJson(Map<String, dynamic> json) {
    return FrbBatchRequest(
      jobId: json['job_id'] as String? ?? '',
      action: json['action'] as String? ?? '',
      inputPaths: (json['input_paths'] as List<dynamic>?)?.map((e) => e.toString()).toList() ?? const [],
      outputDir: json['output_dir'] as String?,
      targetFormat: json['target_format'] as String?,
      presetName: json['preset_name'] as String?,
      optionsJson: json['options_json'] as String?,
    );
  }

  Map<String, dynamic> toJson() => {
        'job_id': jobId,
        'action': action,
        'input_paths': inputPaths,
        'output_dir': outputDir,
        'target_format': targetFormat,
        'preset_name': presetName,
        'options_json': optionsJson,
      };
}

/// Real-time progress event emitted during batch job execution (FRB v2).
class FrbProgressEvent {
  const FrbProgressEvent({
    required this.jobId,
    this.phase = 'process',
    required this.stage,
    required this.itemIndex,
    required this.totalItems,
    this.bytesProcessed = 0,
    this.totalBytes = 0,
    required this.currentPath,
    required this.fractionComplete,
    this.etaMs,
    required this.isComplete,
    this.isCancelled = false,
    this.error,
    this.outputPath,
  });

  final String jobId;
  final String phase;
  final String stage;
  final int itemIndex;
  final int totalItems;
  final int bytesProcessed;
  final int totalBytes;
  final String currentPath;
  final double fractionComplete;
  final int? etaMs;
  final bool isComplete;
  final bool isCancelled;
  final FrbError? error;
  final String? outputPath;

  factory FrbProgressEvent.fromJson(Map<String, dynamic> json) {
    return FrbProgressEvent(
      jobId: json['job_id'] as String? ?? '',
      phase: json['phase'] as String? ?? 'process',
      stage: json['stage'] as String? ?? '',
      itemIndex: (json['item_index'] as num?)?.toInt() ?? 0,
      totalItems: (json['total_items'] as num?)?.toInt() ?? 0,
      bytesProcessed: (json['bytes_processed'] as num?)?.toInt() ?? 0,
      totalBytes: (json['total_bytes'] as num?)?.toInt() ?? 0,
      currentPath: json['current_path'] as String? ?? '',
      fractionComplete: (json['fraction_complete'] as num?)?.toDouble() ?? 0.0,
      etaMs: (json['eta_ms'] as num?)?.toInt(),
      isComplete: json['is_complete'] as bool? ?? false,
      isCancelled: json['is_cancelled'] as bool? ?? false,
      error: json['error'] != null ? FrbError.fromJson(json['error'] as Map<String, dynamic>) : null,
      outputPath: json['output_path'] as String?,
    );
  }

  Map<String, dynamic> toJson() => {
        'job_id': jobId,
        'phase': phase,
        'stage': stage,
        'item_index': itemIndex,
        'total_items': totalItems,
        'bytes_processed': bytesProcessed,
        'total_bytes': totalBytes,
        'current_path': currentPath,
        'fraction_complete': fractionComplete,
        'eta_ms': etaMs,
        'is_complete': isComplete,
        'is_cancelled': isCancelled,
        'error': error?.toJson(),
        'output_path': outputPath,
      };
}

/// Live telemetry snapshot of the bridge ProgressBus and active job registry.
class FrbProgressBusStats {
  const FrbProgressBusStats({
    required this.activeJobs,
    required this.historyCount,
    required this.subscriberCount,
  });

  final int activeJobs;
  final int historyCount;
  final int subscriberCount;

  factory FrbProgressBusStats.fromJson(Map<String, dynamic> json) {
    return FrbProgressBusStats(
      activeJobs: (json['active_jobs'] as num?)?.toInt() ?? 0,
      historyCount: (json['history_count'] as num?)?.toInt() ?? 0,
      subscriberCount: (json['subscriber_count'] as num?)?.toInt() ?? 0,
    );
  }

  Map<String, dynamic> toJson() => {
        'active_jobs': activeJobs,
        'history_count': historyCount,
        'subscriber_count': subscriberCount,
      };
}

/// Historical job summary item.
class FrbJobSummary {
  const FrbJobSummary({
    required this.jobId,
    required this.action,
    required this.status,
    required this.totalItems,
    required this.successfulItems,
    required this.failedItems,
    required this.createdAtEpochMs,
    this.completedAtEpochMs,
    this.outputPath,
    this.errorMessage,
  });

  final String jobId;
  final String action;
  final String status;
  final int totalItems;
  final int successfulItems;
  final int failedItems;
  final int createdAtEpochMs;
  final int? completedAtEpochMs;
  final String? outputPath;
  final String? errorMessage;

  factory FrbJobSummary.fromJson(Map<String, dynamic> json) {
    return FrbJobSummary(
      jobId: json['job_id'] as String? ?? '',
      action: json['action'] as String? ?? '',
      status: json['status'] as String? ?? '',
      totalItems: (json['total_items'] as num?)?.toInt() ?? 0,
      successfulItems: (json['successful_items'] as num?)?.toInt() ?? 0,
      failedItems: (json['failed_items'] as num?)?.toInt() ?? 0,
      createdAtEpochMs: (json['created_at_epoch_ms'] as num?)?.toInt() ?? 0,
      completedAtEpochMs: (json['completed_at_epoch_ms'] as num?)?.toInt(),
      outputPath: json['output_path'] as String?,
      errorMessage: json['error_message'] as String?,
    );
  }

  Map<String, dynamic> toJson() => {
        'job_id': jobId,
        'action': action,
        'status': status,
        'total_items': totalItems,
        'successful_items': successfulItems,
        'failed_items': failedItems,
        'created_at_epoch_ms': createdAtEpochMs,
        'completed_at_epoch_ms': completedAtEpochMs,
        'output_path': outputPath,
        'error_message': errorMessage,
      };
}

/// Query filter for historical job list.
class FrbHistoryFilter {
  const FrbHistoryFilter({
    this.limit = 50,
    this.status,
    this.action,
  });

  final int? limit;
  final String? status;
  final String? action;

  factory FrbHistoryFilter.fromJson(Map<String, dynamic> json) {
    return FrbHistoryFilter(
      limit: (json['limit'] as num?)?.toInt() ?? 50,
      status: json['status'] as String?,
      action: json['action'] as String?,
    );
  }

  Map<String, dynamic> toJson() => {
        'limit': limit,
        'status': status,
        'action': action,
      };
}
