import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('FileDropZone Widget Tests', () {
    testWidgets('Renders dropzone instructions and browse button',
        (tester) async {
      bool browseClicked = false;
      List<String>? droppedFiles;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: FileDropZone(
              onFilesDropped: (files) => droppedFiles = files,
              onBrowseFiles: () => browseClicked = true,
            ),
          ),
        ),
      );

      // Verify UI text elements
      expect(find.text('Drop files here to inspect & process'), findsOneWidget);
      expect(find.text('Browse Files'), findsOneWidget);
      expect(find.textContaining('100% Offline • Memory-Safe Rust Core'),
          findsOneWidget);
      expect(find.byIcon(Icons.cloud_upload_outlined), findsOneWidget);

      // Tap Browse Files
      await tester.tap(find.text('Browse Files'));
      expect(browseClicked, isTrue);
      expect(droppedFiles, isNull);
    });
  });

  group('InspectionCard Widget Tests', () {
    testWidgets('Renders clean file info, size, and domain badge',
        (tester) async {
      bool removeTriggered = false;
      String? actionTriggered;

      const report = FrbInspectionReport(
        path: 'C:/files/document_report.pdf',
        sizeBytes: 1048576, // 1.0 MB
        format: 'pdf',
        mime: 'application/pdf',
        domain: 'pdf',
        isSpoofed: false,
        recommendedAction: 'Compress PDF',
        sha256: 'a1b2c3d4e5f6',
        blake3: 'b1c2d3e4f5a6',
        entropy: 7.82,
      );

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: InspectionCard(
              report: report,
              onRemove: () => removeTriggered = true,
              onActionTriggered: (action) => actionTriggered = action,
            ),
          ),
        ),
      );

      // Verify file details
      expect(find.text('document_report.pdf'), findsOneWidget);
      expect(find.text('PDF'), findsOneWidget);
      expect(find.text('1.0 MB'), findsOneWidget);
      expect(find.text('application/pdf'), findsOneWidget);

      // Verify recommended action bar
      expect(find.text('Recommended:'), findsOneWidget);
      expect(find.text('Compress PDF'), findsOneWidget);
      expect(find.text('Run'), findsOneWidget);

      // Tap Run Action
      await tester.tap(find.text('Run'));
      expect(actionTriggered, equals('Compress PDF'));

      // Tap Remove button
      await tester.tap(find.byTooltip('Remove'));
      expect(removeTriggered, isTrue);
    });

    testWidgets('Renders spoofing alert when file format contradicts extension',
        (tester) async {
      const spoofedReport = FrbInspectionReport(
        path: '/tmp/malicious_payload.png',
        sizeBytes: 4096,
        format: 'exe',
        mime: 'application/x-dosexec',
        domain: 'executable',
        isSpoofed: true,
        actualExtension: 'png',
        sha256: 'f1e2d3c4b5a6',
        blake3: 'e1d2c3b4a5f6',
        entropy: 7.95,
      );

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: InspectionCard(
              report: spoofedReport,
              onRemove: () {},
            ),
          ),
        ),
      );

      // Spoofing banner check
      expect(find.textContaining('Extension mismatch'), findsOneWidget);
      expect(find.textContaining('contradicts detected true format "exe"'),
          findsOneWidget);
      expect(find.byIcon(Icons.warning_amber_rounded), findsOneWidget);
    });
  });
}
