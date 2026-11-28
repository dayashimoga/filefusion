import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('FileFusionShell Integration Tests', () {
    testWidgets(
        'Renders rail, app bar, drop zone, progressive card, and switches studio',
        (tester) async {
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
      expect(find.text('sample.png'), findsOneWidget);
      expect(find.text('Optimize PNG'), findsOneWidget);

      // Tap navigation rail to switch to Image Studio
      await tester.tap(find.text('Image'));
      await tester.pumpAndSettle();

      // App bar should now display Image Studio title
      expect(find.text(StudioDestination.image.title), findsOneWidget);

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
  });
}
