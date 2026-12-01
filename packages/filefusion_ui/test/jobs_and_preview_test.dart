import 'dart:io';

import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

List<int> _buildStoredZipEntry(String name, String content) {
  final nameBytes = name.codeUnits;
  final contentBytes = content.codeUnits;
  return <int>[
    0x50, 0x4b, 0x03, 0x04, // PK\x03\x04
    20, 0,
    0, 0,
    0, 0, // method 0 (stored)
    0, 0, 0, 0,
    0, 0, 0, 0,
    contentBytes.length & 0xFF, (contentBytes.length >> 8) & 0xFF, 0, 0,
    contentBytes.length & 0xFF, (contentBytes.length >> 8) & 0xFF, 0, 0,
    nameBytes.length & 0xFF, 0,
    0, 0,
    ...nameBytes,
    ...contentBytes,
  ];
}

void main() {
  group('Streamlined JobsStudioView Tests', () {
    testWidgets('Displays streamlined job list with progress bar per job and Green/Amber/Red statuses', (tester) async {
      final now = DateTime.now().millisecondsSinceEpoch;
      final history = [
        FrbJobSummary(
          jobId: 'job_active_1',
          action: 'convert_to_pdf',
          status: 'Processing',
          totalItems: 1,
          successfulItems: 0,
          failedItems: 0,
          createdAtEpochMs: now,
        ),
        FrbJobSummary(
          jobId: 'job_done_2',
          action: 'convert_to_epub',
          status: 'Completed',
          totalItems: 1,
          successfulItems: 1,
          failedItems: 0,
          createdAtEpochMs: now - 5000,
          completedAtEpochMs: now - 2000,
          outputPath: 'C:/tmp/out.epub',
        ),
        FrbJobSummary(
          jobId: 'job_warn_3',
          action: 'compress_pdf',
          status: 'Retained (Optimal)',
          totalItems: 1,
          successfulItems: 1,
          failedItems: 0,
          createdAtEpochMs: now - 8000,
          completedAtEpochMs: now - 6000,
        ),
        FrbJobSummary(
          jobId: 'job_err_4',
          action: 'convert_to_docx',
          status: 'Failed',
          totalItems: 1,
          successfulItems: 0,
          failedItems: 1,
          createdAtEpochMs: now - 10000,
          completedAtEpochMs: now - 9000,
          errorMessage: 'Corrupt input stream',
        ),
      ];

      final activeEvents = [
        const FrbProgressEvent(
          jobId: 'job_active_1',
          stage: 'Transforming & optimizing layout',
          itemIndex: 0,
          totalItems: 1,
          currentPath: 'book.epub',
          fractionComplete: 0.42,
          isComplete: false,
        ),
      ];

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: JobsStudioView(
              history: history,
              activeEvents: activeEvents,
              onCancelJob: (_) {},
            ),
          ),
        ),
      );
      await tester.pump();

      // Every job row has its own progress bar (4 jobs = 4 LinearProgressIndicators)
      expect(find.byType(LinearProgressIndicator), findsNWidgets(4));

      // Live real-time percentage shown for active job
      expect(find.text('42%'), findsOneWidget);

      // Color-coded status labels
      expect(find.text('In Progress'), findsWidgets);
      expect(find.text('Success'), findsWidgets);
      expect(find.text('Optimal (Warning)'), findsOneWidget);
      expect(find.text('Failed'), findsWidgets);
    });
  });

  group('Continuous Full-Document PreviewStudioView Tests', () {
    late Directory tempDir;

    setUp(() {
      tempDir = Directory.systemTemp.createTempSync('filefusion_preview_studio_');
    });

    tearDown(() {
      if (tempDir.existsSync()) {
        tempDir.deleteSync(recursive: true);
      }
    });

    testWidgets('EPUB renders all chapters continuously without Next Chapter buttons', (tester) async {
      final sampleEpub = File('${tempDir.path}/multi_chapter.epub');
      final zipBytes = <int>[
        ..._buildStoredZipEntry(
          'OEBPS/ch1.xhtml',
          '<html><body><h1>Chapter One</h1><p>First chapter opening paragraph.</p></body></html>',
        ),
        ..._buildStoredZipEntry(
          'OEBPS/ch2.xhtml',
          '<html><body><h1>Chapter Two</h1><p>Second chapter continuous scroll paragraph.</p></body></html>',
        ),
      ];
      sampleEpub.writeAsBytesSync(zipBytes);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: PreviewStudioView(
              inspectedFiles: const [],
              initialFilePath: sampleEpub.path,
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 200));

      // No interrupting Next Chapter / Previous Chapter buttons
      expect(find.text('Next Chapter'), findsNothing);
      expect(find.text('Previous Chapter'), findsNothing);

      // Both chapters rendered continuously in the book view
      expect(find.text('First chapter opening paragraph.'), findsOneWidget);
      expect(find.text('Second chapter continuous scroll paragraph.'), findsOneWidget);
      expect(find.textContaining('All 2 chapters'), findsOneWidget);
    });

    testWidgets('PPTX renders presentation slides natively', (tester) async {
      final samplePptx = File('${tempDir.path}/deck.pptx');
      final zipBytes = <int>[
        ..._buildStoredZipEntry(
          'ppt/slides/slide1.xml',
          '<p:sld><p:cSld><p:spTree><p:sp><p:nvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:t>Q4 Strategy</a:t></a:p><a:p><a:t>Offline native rendering works</a:t></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>',
        ),
        ..._buildStoredZipEntry(
          'ppt/slides/slide2.xml',
          '<p:sld><p:cSld><p:spTree><p:sp><p:nvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:t>Architecture</a:t></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>',
        ),
      ];
      samplePptx.writeAsBytesSync(zipBytes);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: PreviewStudioView(
              inspectedFiles: const [],
              initialFilePath: samplePptx.path,
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 200));

      expect(find.text('Q4 Strategy'), findsOneWidget);
      expect(find.text('Offline native rendering works'), findsOneWidget);
      expect(find.text('Slide 1 / 2'), findsOneWidget);
    });

    testWidgets('Wrap Lines toggle enables horizontal scrolling when disabled', (tester) async {
      final sampleTxt = File('${tempDir.path}/long.txt');
      sampleTxt.writeAsStringSync('A' * 300);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: PreviewStudioView(
              inspectedFiles: const [],
              initialFilePath: sampleTxt.path,
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 200));

      // Wrap Lines starts true: no horizontal SingleChildScrollView wrapping the code lines yet
      final horizFinder = find.byWidgetPredicate(
        (w) => w is SingleChildScrollView && w.scrollDirection == Axis.horizontal && w.child is SizedBox,
      );
      expect(horizFinder, findsNothing);

      // Tap Wrap Lines FilterChip to disable wrapping
      await tester.tap(find.text('Wrap Lines'));
      await tester.pumpAndSettle();

      // Now horizontal SingleChildScrollView must be active
      expect(horizFinder, findsOneWidget);
    });
  });

  group('Concurrent Job Controller Tests', () {
    test('Tracks multiple concurrent jobs simultaneously in activeEvents', () async {
      final bridge = InMemoryFileFusionBridge(simulateLatency: true);
      final controller = FileFusionCoreController(bridge: bridge);
      await controller.initializeCore();

      final s1 = controller.submitBatch(
        const FrbBatchRequest(jobId: 'concurrent_a', action: 'convert_to_pdf', inputPaths: ['a.epub']),
      );
      final s2 = controller.submitBatch(
        const FrbBatchRequest(jobId: 'concurrent_b', action: 'compress_pdf', inputPaths: ['b.pdf']),
      );

      await Future.wait([s1.drain<void>(), s2.drain<void>()]);

      expect(controller.activeEvents.any((e) => e.jobId == 'concurrent_a'), isTrue);
      expect(controller.activeEvents.any((e) => e.jobId == 'concurrent_b'), isTrue);
    });

    test('Submitting a second job prunes all events of previously completed jobs', () async {
      final bridge = InMemoryFileFusionBridge(simulateLatency: true);
      final controller = FileFusionCoreController(bridge: bridge);
      await controller.initializeCore();

      // Complete first job (which produces both intermediate isComplete:false and terminal isComplete:true events)
      await controller
          .submitBatch(const FrbBatchRequest(jobId: 'job_first', action: 'convert_to_pdf', inputPaths: ['a.epub']))
          .drain<void>();
      expect(controller.activeEvents.any((e) => e.jobId == 'job_first' && e.isComplete), isTrue);

      // Submit second job and drain
      await controller
          .submitBatch(const FrbBatchRequest(jobId: 'job_second', action: 'convert_to_docx', inputPaths: ['b.epub']))
          .drain<void>();

      // First job must have ZERO leftover intermediate events in activeEvents
      expect(controller.activeEvents.where((e) => e.jobId == 'job_first'), isEmpty);
      expect(controller.activeEvents.any((e) => e.jobId == 'job_second'), isTrue);
    });
  });

  group('Subphase 12.2.6 UI/UX, PDF Preview & Navigation Regression Tests', () {
    late Directory tempDir;

    setUp(() {
      tempDir = Directory.systemTemp.createTempSync('filefusion_12_2_6_');
    });

    tearDown(() {
      if (tempDir.existsSync()) {
        tempDir.deleteSync(recursive: true);
      }
    });

    testWidgets('Preview does not auto-open non-existent history paths and offers Browse / Select File',
        (tester) async {
      var pickerCalled = false;
      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.light(),
          home: Scaffold(
            body: PreviewStudioView(
              inspectedFiles: const [],
              history: const [
                FrbJobSummary(
                  jobId: 'stale_job_1',
                  action: 'convert_to_pdf',
                  status: 'Completed',
                  totalItems: 1,
                  successfulItems: 1,
                  failedItems: 0,
                  createdAtEpochMs: 1000,
                  outputPath: 'C:/nonexistent/deleted_output.pdf',
                ),
              ],
              onPickPreviewFile: () async {
                pickerCalled = true;
                return null;
              },
            ),
          ),
        ),
      );
      await tester.pump();

      // Must NOT show automatic "File not found" error
      expect(find.textContaining('File not found on local disk'), findsNothing);
      expect(find.text('Select a File to Preview & Read'), findsOneWidget);
      expect(find.byKey(const Key('preview_empty_browse_btn')), findsOneWidget);

      await tester.tap(find.byKey(const Key('preview_empty_browse_btn')));
      await tester.pump();
      expect(pickerCalled, isTrue);
    });

    testWidgets('PreviewStudioView decodes 25+ PDF pages via extractor and Focus Mode collapses chrome',
        (tester) async {
      final dummyPdf = File('${tempDir.path}/large_book.pdf');
      dummyPdf.writeAsStringSync('%PDF-1.5\n%%EOF\n');

      var focusToggledCount = 0;
      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: PreviewStudioView(
              inspectedFiles: const [],
              initialFilePath: dummyPdf.path,
              onTogglePanelCollapse: () => focusToggledCount++,
              onExtractPdfPreview: (path) async {
                return {
                  'pdf_version': '1.5',
                  'total_pages': 25,
                  'is_linearized': false,
                  'is_encrypted': false,
                  'image_count': 0,
                  'pages': List.generate(
                    25,
                    (i) => {
                      'page_number': i + 1,
                      'text': 'Clean decoded Unicode text on page ${i + 1}.',
                      'images_base64': <String>[],
                    },
                  ),
                };
              },
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Proves > 8 pages are rendered and selectable cleanly
      expect(find.text('Page 1 / 25'), findsOneWidget);
      expect(find.text('Page 1 of 25'), findsOneWidget);
      expect(find.text('Clean decoded Unicode text on page 1.'), findsOneWidget);

      // StudioHeader auto-hidden once document is loaded
      expect(find.text('File Preview & Reader Studio'), findsNothing);

      // Focus Mode / Hide Panels toggle
      expect(find.byKey(const Key('preview_focus_mode_btn')), findsOneWidget);
      expect(find.text('Hide Panels'), findsOneWidget);
      await tester.tap(find.byKey(const Key('preview_focus_mode_btn')));
      await tester.pump();
      expect(focusToggledCount, 1);
      expect(find.text('Show Panels'), findsOneWidget);
    });

    testWidgets('Pure-Dart PDF fallback rejects binary stream gibberish', (tester) async {
      final garbledPdf = File('${tempDir.path}/cid_binary.pdf');
      // Simulated compressed/binary FontFile & ObjStm streams containing fake (...) Tj binary sequence
      garbledPdf.writeAsBytesSync(
        '%PDF-1.5\n'
                '1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n'
                '2 0 obj << /Type /Pages /Count 3 >> endobj\n'
                '3 0 obj << /Filter /FlateDecode /Type /ObjStm >>\nstream\n(%vat\x01\x02\x03) Tj\nendstream\nendobj\n'
            .codeUnits,
      );

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.light(),
          home: Scaffold(
            body: PreviewStudioView(
              inspectedFiles: const [],
              initialFilePath: garbledPdf.path,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.textContaining('%vat'), findsNothing);
      expect(find.text('Page 1 of 3'), findsOneWidget);
    });

    testWidgets('Home displays workflow guidance & supported formats and Rail collapse button toggles rail width',
        (tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.light(),
          home: FileFusionShell(
            onToggleTheme: () {},
          ),
        ),
      );
      await tester.pump();

      expect(find.text('FileFusion Intake Hub — How It Works'), findsOneWidget);
      expect(find.text('Supported Formats & Capabilities'), findsOneWidget);
      expect(find.text('Convert Format'), findsOneWidget);
      expect(find.text('Compress & Resize'), findsWidgets);

      expect(find.byKey(const Key('studio_rail_collapse_toggle')), findsOneWidget);
      await tester.tap(find.byKey(const Key('studio_rail_collapse_toggle')));
      await tester.pumpAndSettle();
      // Collapsed rail hides text labels such as category header
      expect(find.text('HOME & MONITOR'), findsNothing);
    });

    testWidgets('JobsStudioView never resurrects terminal history job as In Progress and fits mobile width',
        (tester) async {
      tester.view.physicalSize = const Size(380, 760);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final now = DateTime.now().millisecondsSinceEpoch;
      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: JobsStudioView(
              history: [
                FrbJobSummary(
                  jobId: 'terminal_job',
                  action: 'convert_to_pdf',
                  status: 'Completed',
                  totalItems: 1,
                  successfulItems: 1,
                  failedItems: 0,
                  createdAtEpochMs: now - 3000,
                  completedAtEpochMs: now,
                  outputPath: 'C:/tmp/done.pdf',
                ),
              ],
              activeEvents: const [
                // Simulate stale intermediate event
                FrbProgressEvent(
                  jobId: 'terminal_job',
                  stage: 'Processing',
                  itemIndex: 0,
                  totalItems: 1,
                  currentPath: 'a.epub',
                  fractionComplete: 0.4,
                  isComplete: false,
                ),
              ],
              onPreviewFile: (_) {},
              onOpenFile: (_) {},
              onShowInFolder: (_) {},
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.text('Success'), findsWidgets);
      expect(find.widgetWithText(ChoiceChip, 'In Progress'), findsOneWidget);
      expect(find.text('In Progress'), findsOneWidget); // only filter chip, no resurrected job card
      expect(find.text('Cancel'), findsNothing);
      expect(find.text('100%'), findsOneWidget);
    });
  });
}
