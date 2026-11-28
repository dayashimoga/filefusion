import 'package:filefusion_mobile/src/mobile_app.dart';
import 'package:filefusion_mobile/src/mobile_progress_banner.dart';
import 'package:filefusion_mobile/src/scoped_storage_bridge.dart';
import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  late InMemoryFileFusionBridge bridge;
  late FileFusionCoreController coreController;
  late ThemeController themeController;
  late ScopedStorageBridge storageBridge;

  setUp(() async {
    bridge = InMemoryFileFusionBridge(simulateLatency: true);
    coreController = FileFusionCoreController(bridge: bridge);
    await coreController.initializeCore();
    themeController = ThemeController();
    storageBridge = ScopedStorageBridge();
  });

  tearDown(() {
    coreController.dispose();
    themeController.dispose();
    storageBridge.dispose();
  });

  Widget buildTestApp() {
    return FileFusionMobileApp(
      coreController: coreController,
      themeController: themeController,
      storageBridge: storageBridge,
    );
  }

  testWidgets(
    'Mobile app boots with title, scoped badge, and 4 navigation tabs',
    (tester) async {
      tester.view.physicalSize = const Size(400, 800);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(buildTestApp());
      await tester.pumpAndSettle();

      // Verify Title & Scoped Storage badge
      expect(find.text('FileFusion'), findsOneWidget);
      expect(find.text('Scoped'), findsOneWidget);

      // Verify Bottom Navigation tabs
      expect(find.text('Intake'), findsOneWidget);
      expect(find.text('Workflows'), findsOneWidget);
      expect(find.text('Studios'), findsOneWidget);
      expect(find.text('Settings'), findsOneWidget);

      // Verify Intake Tab content
      expect(find.text('Pick Files (SAF)'), findsOneWidget);
      expect(find.text('Simulate Share'), findsOneWidget);
    },
  );

  testWidgets('Picking scoped files stages and populates inspected cards', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(400, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    await tester.pumpWidget(buildTestApp());
    await tester.pumpAndSettle();

    // Tap Pick Files (SAF)
    await tester.tap(find.text('Pick Files (SAF)'));
    await tester.pumpAndSettle();

    // Expect 2 inspected cards in workspace
    expect(find.textContaining('Workspace Files (2)'), findsOneWidget);
    expect(find.byType(InspectionCard), findsNWidgets(2));

    // Clear all
    await tester.tap(find.text('Clear All'));
    await tester.pumpAndSettle();

    expect(find.byType(InspectionCard), findsNothing);
  });

  testWidgets('Incoming share sheet intent displays banner and imports files', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(400, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    await tester.pumpWidget(buildTestApp());
    await tester.pumpAndSettle();

    // Trigger incoming share
    storageBridge.handleIncomingShare([
      'content://media/external/images/media/shared_photo_01.jpg',
      'content://media/external/images/media/shared_photo_02.jpg',
    ]);
    await tester.pumpAndSettle();

    // Verify banner appears
    expect(find.text('Incoming Shared Files (2)'), findsOneWidget);

    // Tap Import
    await tester.tap(find.text('Import'));
    await tester.pumpAndSettle();

    // Banner dismissed and files inspected
    expect(find.text('Incoming Shared Files (2)'), findsNothing);
    expect(find.textContaining('Workspace Files (2)'), findsOneWidget);
  });

  testWidgets(
    'Batch job streaming displays mobile progress banner and cancels',
    (tester) async {
      tester.view.physicalSize = const Size(400, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(buildTestApp());
      await tester.pumpAndSettle();

      // Pick files
      await tester.tap(find.text('Pick Files (SAF)'));
      await tester.pumpAndSettle();

      // Scroll to and tap quick action button
      await tester.scrollUntilVisible(
        find.text('Run').first,
        100,
        scrollable: find.byType(Scrollable).first,
      );
      await tester.tap(find.text('Run').first);
      await tester.pump(); // Start batch

      // Verify MobileProgressBanner is shown
      expect(find.byType(MobileProgressBanner), findsOneWidget);
      expect(find.byTooltip('Cancel Job'), findsOneWidget);

      // Tap Cancel
      await tester.tap(find.byTooltip('Cancel Job'));
      await tester.pumpAndSettle();

      // Verify cancelled state
      expect(find.textContaining('cancelled within 500 ms'), findsOneWidget);
    },
  );

  testWidgets('Navigation bar switches to Workflows, Studios, and Settings', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(400, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    await tester.pumpWidget(buildTestApp());
    await tester.pumpAndSettle();

    // Switch to Workflows tab
    await tester.tap(find.text('Workflows'));
    await tester.pumpAndSettle();

    // Verify VisualWorkflowBuilder is mounted
    expect(find.byType(VisualWorkflowBuilder), findsOneWidget);
    expect(find.text('Visual Workflow Builder'), findsOneWidget);

    // Switch to Studios tab
    await tester.tap(find.text('Studios'));
    await tester.pumpAndSettle();

    // Verify 14 studios are rendered in grid
    expect(find.text('PDF Studio'), findsOneWidget);
    expect(find.text('Image Studio'), findsOneWidget);
    expect(find.text('Archive Manager'), findsOneWidget);

    // Switch to Settings tab
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();

    // Verify settings content
    expect(find.text('Rust Tier 1 Core Status'), findsOneWidget);
    expect(find.text('Theme Mode'), findsOneWidget);
    expect(find.text('Sandbox Cache'), findsOneWidget);
  });

  testWidgets('Theme toggle button flips between light and dark modes', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    await tester.pumpWidget(buildTestApp());
    await tester.pumpAndSettle();

    expect(themeController.themeMode, ThemeMode.system);

    // Tap theme toggle icon in AppBar
    await tester.tap(find.byTooltip('Toggle Theme'));
    await tester.pumpAndSettle();

    expect(themeController.themeMode, ThemeMode.dark);

    // Tap theme toggle again
    await tester.tap(find.byTooltip('Toggle Theme'));
    await tester.pumpAndSettle();

    expect(themeController.themeMode, ThemeMode.light);
  });
}
