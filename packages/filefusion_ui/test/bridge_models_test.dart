import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Bridge Models JSON Roundtrip Tests', () {
    test('FrbResourceLimits roundtrips faithfully', () {
      const limits = FrbResourceLimits(
        maxMemoryMb: 2048,
        maxWorkers: 8,
        maxExpansionRatio: 200,
        maxUncompressedBytes: 8589934592,
        maxArchiveDepth: 5,
        subprocessTimeoutSecs: 3600,
      );

      final json = limits.toJson();
      final decoded = FrbResourceLimits.fromJson(json);
      expect(decoded, equals(limits));
    });

    test('FrbError serializes and deserializes', () {
      const err = FrbError(
        code: 'FF-ERR-IO-NOT-FOUND',
        message: 'Source file does not exist',
        suggestedFix: 'Verify path',
        isRetryable: false,
      );

      final json = err.toJson();
      final decoded = FrbError.fromJson(json);
      expect(decoded, equals(err));
      expect(err.toString(),
          equals('[FF-ERR-IO-NOT-FOUND] Source file does not exist'));
    });

    test('FrbDoctorReport serializes and deserializes', () {
      const report = FrbDoctorReport(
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
        ],
        externalTools: [
          FrbToolInfo(name: 'ffmpeg', installed: true, version: '7.0'),
        ],
        hardwareAccel: ['NVENC'],
        allHealthy: true,
      );

      final json = report.toJson();
      final decoded = FrbDoctorReport.fromJson(json);
      expect(decoded.platform, equals('windows'));
      expect(decoded.availableCodecs.length, equals(1));
      expect(decoded.availableCodecs.first.name, equals('zstd'));
      expect(decoded.externalTools.length, equals(1));
      expect(decoded.externalTools.first.name, equals('ffmpeg'));
      expect(decoded.externalTools.first.installed, isTrue);
    });

    test('FrbInspectionReport serializes and deserializes', () {
      const inspection = FrbInspectionReport(
        path: '/path/to/sample.png',
        format: 'png',
        domain: 'Image',
        sizeBytes: 2048,
        mime: 'image/png',
        isSpoofed: false,
        detectedExtension: 'png',
        actualExtension: 'png',
        sha256: 'abc123',
        blake3: 'def456',
        entropy: 7.8,
        recommendedAction: 'Compress with Oxipng',
        streamsSummary: ['RGBA 8-bit image track'],
      );

      final json = inspection.toJson();
      final decoded = FrbInspectionReport.fromJson(json);
      expect(decoded.path, equals(inspection.path));
      expect(decoded.format, equals('png'));
      expect(decoded.sizeBytes, equals(2048));
      expect(decoded.isSpoofed, isFalse);
      expect(decoded.streamsSummary.length, equals(1));
    });

    test('FrbBatchRequest and FrbProgressEvent roundtrip', () {
      const request = FrbBatchRequest(
        jobId: 'job-123',
        action: 'compress',
        inputPaths: ['file1.png', 'file2.jpg'],
        presetName: 'balanced',
      );

      final reqJson = request.toJson();
      final reqDecoded = FrbBatchRequest.fromJson(reqJson);
      expect(reqDecoded.jobId, equals('job-123'));
      expect(reqDecoded.inputPaths.length, equals(2));

      const event = FrbProgressEvent(
        jobId: 'job-123',
        stage: 'Compressing item 1 of 2',
        itemIndex: 0,
        totalItems: 2,
        currentPath: 'file1.png',
        fractionComplete: 0.5,
        isComplete: false,
      );

      final evtJson = event.toJson();
      final evtDecoded = FrbProgressEvent.fromJson(evtJson);
      expect(evtDecoded.jobId, equals('job-123'));
      expect(evtDecoded.fractionComplete, equals(0.5));
      expect(evtDecoded.isComplete, isFalse);
    });
  });
}
