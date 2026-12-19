import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Subphase 14.2.2 Inline Telemetry Cards', () {
    testWidgets('IntelligenceStudioView displays BLAKE3, SHA-256, entropy gauge, and spoof badge', (tester) async {
      const spoofed = FrbInspectionReport(
        path: 'C:/tmp/vacation.jpg',
        format: 'exe',
        domain: 'Executable',
        sizeBytes: 4096,
        mime: 'application/x-dosexec',
        isSpoofed: true,
        detectedExtension: 'exe',
        actualExtension: 'jpg',
        sha256: 'abc123sha256',
        blake3: 'def456blake3',
        entropy: 7.82,
        recommendedAction: 'Quarantine',
      );
      const verified = FrbInspectionReport(
        path: 'C:/tmp/notes.md',
        format: 'markdown',
        domain: 'Document',
        sizeBytes: 512,
        mime: 'text/markdown',
        isSpoofed: false,
        detectedExtension: 'md',
        actualExtension: 'md',
        sha256: 'clean_sha',
        blake3: 'clean_b3',
        entropy: 4.10,
        recommendedAction: 'Convert',
      );

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: const Scaffold(
            body: IntelligenceStudioView(inspectedFiles: [spoofed, verified]),
          ),
        ),
      );
      await tester.pump();

      expect(find.text('def456blake3'), findsOneWidget);
      expect(find.text('abc123sha256'), findsOneWidget);
      expect(find.byType(LinearProgressIndicator), findsNWidgets(2));
      expect(find.textContaining('Spoof Warning (.jpg ≠ .exe)'), findsOneWidget);
      expect(find.textContaining('Verified (MD)'), findsOneWidget);
    });

    testWidgets('RepairStudioView displays honest pending state and detailed diagnosis offsets', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.light(),
          home: const Scaffold(
            body: RepairStudioView(
              inspectedFiles: [],
              diagnostics: [
                RepairDiagnosisCardData(
                  fileName: 'corrupt.zip',
                  format: 'ZIP',
                  recoverabilityGrade: 'Recoverable',
                  summary: 'Central directory missing; local headers intact.',
                  brokenOffsets: ['0x00001A40', '0x00004FF2'],
                ),
              ],
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.text('corrupt.zip (ZIP)'), findsOneWidget);
      expect(find.text('Grade: Recoverable'), findsOneWidget);
      expect(find.text('0x00001A40'), findsOneWidget);
      expect(find.text('0x00004FF2'), findsOneWidget);
    });

    testWidgets('OcrStudioView renders copyable extracted text pane', (tester) async {
      String? copiedText;
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        (call) async {
          if (call.method == 'Clipboard.setData') {
            copiedText = (call.arguments as Map)['text'] as String?;
          }
          return null;
        },
      );
      addTearDown(() {
        TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger.setMockMethodCallHandler(
          SystemChannels.platform,
          null,
        );
      });

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: const Scaffold(
            body: OcrStudioView(
              inspectedFiles: [],
              extractedText: 'Invoice #2026-001\nTotal: \$42.00',
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.text('Invoice #2026-001\nTotal: \$42.00'), findsOneWidget);
      await tester.tap(find.byKey(const Key('ocr_copy_text_btn')));
      await tester.pump();
      expect(copiedText, equals('Invoice #2026-001\nTotal: \$42.00'));
    });

    test('FileFusionSettings roundtrips config.toml cleanly', () {
      const original = FileFusionSettings(
        threads: 6,
        memoryCapGb: 3.5,
        hwAccel: false,
        strictLocalOnly: true,
      );
      final toml = original.toToml();
      expect(toml, contains('max_workers = 6'));
      expect(toml, contains('max_memory_mb = 3584'));
      expect(toml, contains('offline_only = true'));
      expect(toml, contains('enabled = false'));

      final parsed = FileFusionSettings.fromToml(toml);
      expect(parsed.threads, equals(6));
      expect(parsed.memoryCapGb, closeTo(3.5, 0.01));
      expect(parsed.hwAccel, isFalse);
      expect(parsed.strictLocalOnly, isTrue);
    });

    testWidgets('SettingsStudioView saves config and displays live doctor diagnostics inline', (tester) async {
      FileFusionSettings? saved;
      var doctorCalled = false;
      const report = FrbDoctorReport(
        platform: 'windows',
        rustVersion: '0.1.0-alpha.1',
        osInfo: 'Windows 11',
        availableCodecs: [FrbCodecInfo(name: 'oxipng', format: 'png', tier: 'Tier1BuiltIn', license: 'MIT')],
        externalTools: [
          FrbToolInfo(name: 'calibre', installed: true),
          FrbToolInfo(name: 'ffmpeg', installed: false),
        ],
        hardwareAccel: [],
        allHealthy: true,
      );

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: SettingsStudioView(
              configPath: 'C:/Users/demo/AppData/Roaming/FileFusion/config.toml',
              doctorReport: report,
              onSaveSettings: (s) async {
                saved = s;
              },
              onRunDoctor: () => doctorCalled = true,
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.text('oxipng (png)'), findsOneWidget);
      expect(find.text('calibre: READY'), findsOneWidget);
      expect(find.text('ffmpeg: MISSING'), findsOneWidget);

      await tester.tap(find.byKey(const Key('settings_save_btn')));
      await tester.pumpAndSettle();
      expect(saved, isNotNull);
      expect(find.textContaining('Saved to config.toml'), findsOneWidget);

      await tester.ensureVisible(find.byKey(const Key('settings_doctor_btn')));
      await tester.tap(find.byKey(const Key('settings_doctor_btn')));
      await tester.pump();
      expect(doctorCalled, isTrue);
    });
  });
}
