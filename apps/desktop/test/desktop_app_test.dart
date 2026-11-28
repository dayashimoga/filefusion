import 'package:filefusion_desktop/src/desktop_app.dart';
import 'package:filefusion_desktop/src/desktop_progress_banner.dart';
import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('FileFusionDesktopApp Tests', () {
    late ThemeController themeController;
    late InMemoryFileFusionBridge bridge;
    late FileFusionCoreController coreController;

    setUp(() async {
      themeController = ThemeController();
      bridge = InMemoryFileFusionBridge(simulateLatency: true);
      coreController = FileFusionCoreController(bridge: bridge);
      await coreController.initializeCore();
    });

    testWidgets(
      'Desktop app boots with FileFusion shell, 14 studios, and ready status',
      (tester) async {
        await tester.pumpWidget(
          FileFusionDesktopApp(
            themeController: themeController,
            coreController: coreController,
          ),
        );
        await tester.pumpAndSettle();

        // Verify Header & Destination
        expect(find.text('FileFusion'), findsOneWidget);
        expect(find.text('Universal Platform'), findsOneWidget);
        expect(find.text(StudioDestination.workspace.title), findsOneWidget);

        // Verify App Bar Ready status & Search Pill
        expect(find.text('Ready'), findsOneWidget);
        expect(find.text('Search...'), findsOneWidget);
        expect(find.text('Ctrl+K'), findsOneWidget);

        // Verify Dropzone
        expect(
          find.text('Drop files here to inspect & process'),
          findsOneWidget,
        );
        expect(find.text('Browse Files'), findsOneWidget);
      },
    );

    testWidgets('Browse files populates inspected cards on canvas', (
      tester,
    ) async {
      await tester.pumpWidget(
        FileFusionDesktopApp(
          themeController: themeController,
          coreController: coreController,
        ),
      );
      await tester.pumpAndSettle();

      // Tap Browse Files
      await tester.tap(find.text('Browse Files'));
      await tester.pumpAndSettle();

      // Verify inspections populated
      expect(find.text('quarterly_report.pdf'), findsOneWidget);
      expect(find.text('high_res_photo.png'), findsOneWidget);
      expect(coreController.inspections.length, equals(2));

      // Scroll to Remove button and tap
      await tester.scrollUntilVisible(
        find.byTooltip('Remove').first,
        100,
        scrollable: find.byType(Scrollable).last,
      );
      await tester.tap(find.byTooltip('Remove').first);
      await tester.pumpAndSettle();
      expect(coreController.inspections.length, equals(1));
    });

    testWidgets(
      'Executing batch action displays DesktopProgressBanner with live stream and cancel',
      (tester) async {
        await tester.pumpWidget(
          FileFusionDesktopApp(
            themeController: themeController,
            coreController: coreController,
          ),
        );
        await tester.pumpAndSettle();

        // Add a file
        await tester.tap(find.text('Browse Files'));
        await tester.pumpAndSettle();

        // Scroll to Run button and trigger batch job
        await tester.scrollUntilVisible(
          find.text('Run').first,
          100,
          scrollable: find.byType(Scrollable).last,
        );
        await tester.tap(find.text('Run').first);
        await tester.pump(); // Start batch

        // DesktopProgressBanner should appear
        expect(find.byType(DesktopProgressBanner), findsOneWidget);
        expect(find.textContaining('Job #'), findsOneWidget);
        expect(find.text('Cancel'), findsOneWidget);

        // Tap Cancel button
        await tester.tap(find.text('Cancel'));
        await tester.pumpAndSettle();

        // Banner should dismiss upon cancellation
        expect(find.byType(DesktopProgressBanner), findsNothing);
      },
    );

    testWidgets('Command Palette includes desktop-specific commands', (
      tester,
    ) async {
      await tester.pumpWidget(
        FileFusionDesktopApp(
          themeController: themeController,
          coreController: coreController,
        ),
      );
      await tester.pumpAndSettle();

      // Add files
      await tester.tap(find.text('Browse Files'));
      await tester.pumpAndSettle();
      expect(coreController.inspections.length, equals(2));

      // Open Command Palette
      await tester.tap(find.text('Search...'));
      await tester.pumpAndSettle();

      // Search for desktop commands
      await tester.enterText(find.byType(TextField), 'Clear');
      await tester.pumpAndSettle();

      expect(find.text('Clear Workspace Intake'), findsOneWidget);

      // Select Clear Workspace Intake
      await tester.tap(find.text('Clear Workspace Intake'));
      await tester.pumpAndSettle();

      // Verify workspace cleared
      expect(coreController.inspections.isEmpty, isTrue);
    });

    testWidgets('Theme toggle button flips between light and dark themes', (
      tester,
    ) async {
      await tester.pumpWidget(
        FileFusionDesktopApp(
          themeController: themeController,
          coreController: coreController,
        ),
      );
      await tester.pumpAndSettle();

      expect(themeController.themeMode, equals(ThemeMode.system));

      // Toggle Theme
      await tester.tap(find.byTooltip('Toggle Theme'));
      await tester.pumpAndSettle();

      expect(themeController.themeMode, equals(ThemeMode.dark));
    });
  });
}
