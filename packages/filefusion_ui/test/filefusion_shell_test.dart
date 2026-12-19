import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('FileFusionShell Integration Tests', () {
    testWidgets('Renders rail, app bar, drop zone, progressive card, and switches studio', (tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      bool themeToggled = false;
      String? triggeredAction;

      const inspectedFile = FrbInspectionReport(
        path: '/tmp/sample.png',
        sizeBytes: 204800,
        format: 'png',
        mime: 'image/png',
        domain: 'image',
        isSpoofed: false,
        recommendedAction: 'Optimize PNG',
        sha256: 'c1d2e3f4a5b6',
        blake3: 'd1e2f3a4b5c6',
        entropy: 7.50,
      );

      await tester.pumpWidget(
        MaterialApp(
          home: FileFusionShell(
            onToggleTheme: () => themeToggled = true,
            inspectedFiles: const [inspectedFile],
            onActionTriggered: (action) => triggeredAction = action,
          ),
        ),
      );

      // Initial state: Workspace Studio
      expect(find.text('FileFusion'), findsOneWidget);
      expect(find.text(StudioDestination.workspace.title), findsOneWidget);
      expect(find.text('Drop files here to inspect & process'), findsOneWidget);
      expect(find.text('sample.png'), findsWidgets);
      expect(find.byKey(const Key('adaptive_split_inspector')), findsOneWidget);
      expect(find.text('Optimize PNG'), findsOneWidget);

      // Switch to Media workspace, then Image sub-tab
      await tester.tap(find.byKey(const Key('workspace_nav_media')));
      await tester.pumpAndSettle();

      // App bar should now display Image Studio title
      expect(find.text(StudioDestination.image.title), findsOneWidget);
      expect(find.byKey(const Key('global_intake_pill_bar')), findsOneWidget);
      expect(find.byKey(const Key('workspace_subtabs_media')), findsOneWidget);

      // Open Command Palette via App Bar search pill
      await tester.tap(find.text('Search...'));
      await tester.pumpAndSettle();

      // Verify Command Palette opened with studio navigation search
      await tester.enterText(find.byType(TextField), 'Audio');
      await tester.pumpAndSettle();
      expect(find.text('Go to Audio Studio'), findsOneWidget);

      // Select Go to Audio Studio
      await tester.tap(find.text('Go to Audio Studio'));
      await tester.pumpAndSettle();

      // App bar should now display Audio Studio
      expect(find.text(StudioDestination.audio.title), findsOneWidget);

      // Scroll to Run button and tap
      await tester.scrollUntilVisible(
        find.text('Run'),
        100,
        scrollable: find.byType(Scrollable).last,
      );
      await tester.tap(find.text('Run'));
      expect(triggeredAction, equals('Optimize PNG'));

      // Toggle Theme
      await tester.tap(find.byTooltip('Toggle Theme'));
      expect(themeToggled, isTrue);
    });

    testWidgets('Clicking every link in left panel switches to that specific studio view', (tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: FileFusionShell(
            onToggleTheme: () {},
          ),
        ),
      );

      // Verify each studio renders its unique title/content upon rail selection
      final studioChecks = <StudioDestination, String>{
        StudioDestination.workspace: 'Drop files here to inspect & process',
        StudioDestination.convert: 'Document & Media Converter',
        StudioDestination.compress: 'Adaptive Compression & Optimization Engine',
        StudioDestination.pdf: 'Universal PDF Studio',
        StudioDestination.image: 'Image Studio & SIMD Optimizer',
        StudioDestination.video: 'Video Studio & Hardware Transcoder',
        StudioDestination.audio: 'Audio Studio & Acoustics Processor',
        StudioDestination.archive: 'Archive Manager & Sandboxed Container',
        StudioDestination.ocr: 'OCR & Structured Text Extraction',
        StudioDestination.intelligence: 'File Intelligence & Hex Analysis',
        StudioDestination.repair: 'File Repair & Structural Recovery',
        StudioDestination.workflows: 'Automation Workflows',
        StudioDestination.history: 'Job History & Audit Receipts',
        StudioDestination.settings: 'Platform Settings & Governance',
      };

      for (final entry in studioChecks.entries) {
        final dest = entry.key;
        final expectedText = entry.value;
        if (dest == StudioDestination.settings) {
          // Settings is pinned to the bottom rail gear button (18.1.1).
          await tester.tap(find.byTooltip('Settings'));
          await tester.pumpAndSettle();
        } else {
          final group = StudioRail.groupFor(dest);

          // Navigate via owning workspace in the consolidated 7-item rail
          await tester.tap(find.byKey(Key('workspace_nav_${group.id}')));
          await tester.pumpAndSettle();

          // Select member sub-tab if workspace holds multiple studios
          if (group.members.length > 1) {
            final subTabBar = find.byKey(Key('workspace_subtabs_${group.id}'));
            await tester.tap(find.descendant(of: subTabBar, matching: find.text(dest.shortName)));
            await tester.pumpAndSettle();
          }
        }

        // Canvas must contain the studio-specific header text
        expect(find.textContaining(expectedText), findsWidgets,
            reason: 'Studio ${dest.shortName} failed to display expected canvas content');
      }
    });
  });
}
