import 'dart:io';

import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('FilePreviewModal Widget Tests', () {
    late Directory tempDir;

    setUp(() {
      tempDir = Directory.systemTemp.createTempSync('ff_preview_test_');
    });

    tearDown(() {
      try {
        tempDir.deleteSync(recursive: true);
      } catch (_) {}
    });

    testWidgets('Renders missing file error view when path does not exist',
        (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: const Scaffold(
            body: FilePreviewModal(
              filePath: 'non_existent_file.pdf',
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 200));

      expect(find.text('PDF'), findsOneWidget);
      expect(find.textContaining('File not found'), findsOneWidget);
    });

    testWidgets('Renders text file with line numbers and copy controls',
        (tester) async {
      final sampleFile = File('${tempDir.path}/test_report.md');
      sampleFile.writeAsStringSync('# FileFusion Fidelity Report\nLine 2 content\nLine 3');

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: FilePreviewModal(
              filePath: sampleFile.path,
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 200));

      expect(find.text('MD'), findsOneWidget);
      expect(find.text('# FileFusion Fidelity Report'), findsOneWidget);
      expect(find.text('Line 2 content'), findsOneWidget);
      expect(find.byIcon(Icons.copy_rounded), findsOneWidget);
    });

    testWidgets('Renders PDF inspector with document attributes',
        (tester) async {
      final samplePdf = File('${tempDir.path}/sample.pdf');
      samplePdf.writeAsStringSync('%PDF-1.4\n1 0 obj\n<< /Type /Catalog >>\nendobj\ntrailer\n<< /Root 1 0 R >>\n%%EOF');

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: FilePreviewModal(
              filePath: samplePdf.path,
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 200));

      expect(find.text('PDF'), findsWidgets);
      expect(find.textContaining('PDF 1.4'), findsOneWidget);
      expect(find.text('Fast Web View (Linearized)'), findsOneWidget);
      expect(find.text('Security & Encryption'), findsOneWidget);
    });

    testWidgets('Renders EPUB reader with chapter content and controls',
        (tester) async {
      final sampleEpub = File('${tempDir.path}/book.epub');
      final nameBytes = 'chapter1.xhtml'.codeUnits;
      final contentBytes = '<!DOCTYPE html><html><head><title>Chapter 1: Genesis</title></head><body><h1>Welcome</h1><p>This is the first chapter text of the test book.</p></body></html>'.codeUnits;
      
      final header = <int>[
        0x50, 0x4b, 0x03, 0x04, // PK..
        20, 0, // version
        0, 0, // flags
        0, 0, // compression method: 0 (stored)
        0, 0, 0, 0, // time / date
        0, 0, 0, 0, // crc32
        contentBytes.length & 0xFF, (contentBytes.length >> 8) & 0xFF, 0, 0, // comp size
        contentBytes.length & 0xFF, (contentBytes.length >> 8) & 0xFF, 0, 0, // uncomp size
        nameBytes.length & 0xFF, 0, // name len
        0, 0, // extra len
        ...nameBytes,
        ...contentBytes,
      ];
      sampleEpub.writeAsBytesSync(header);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: FilePreviewModal(
              filePath: sampleEpub.path,
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 200));

      expect(find.text('EPUB'), findsWidgets);
      expect(find.text('Chapter 1: Genesis'), findsOneWidget);
      expect(find.textContaining('This is the first chapter text'), findsOneWidget);
    });
  });
}
