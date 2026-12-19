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
  });
}
