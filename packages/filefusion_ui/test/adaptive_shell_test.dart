import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  const sampleFile = FrbInspectionReport(
    path: '/tmp/deck.pdf',
    sizeBytes: 512000,
    format: 'pdf',
    mime: 'application/pdf',
    domain: 'Document',
    isSpoofed: false,
    blake3: 'abcdef0123456789abcdef0123456789',
    sha256: '0123456789abcdef0123456789abcdef',
    entropy: 6.42,
  );

  group('Adaptive Shell Breakpoints (16.2.2)', () {
    testWidgets('Phone (< 600px) renders 4-tab bottom bar and modal parameter sheet trigger', (tester) async {
      tester.view.physicalSize = const Size(420, 840);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: FileFusionShell(
            onToggleTheme: () {},
            inspectedFiles: const [sampleFile],
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('adaptive_phone_bottom_bar')), findsOneWidget);
      expect(find.byKey(const Key('mobile_parameters_fab')), findsOneWidget);
      expect(find.byType(StudioRail), findsNothing);
      expect(find.byKey(const Key('adaptive_split_inspector')), findsNothing);

      // Open modal parameter sheet
      await tester.tap(find.byKey(const Key('mobile_parameters_fab')));
      await tester.pumpAndSettle();
      expect(find.text('Processing Parameters'), findsOneWidget);
    });

    testWidgets('Tablet (600-1199px) renders compact 72px rail without split inspector', (tester) async {
      tester.view.physicalSize = const Size(900, 800);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: FileFusionShell(
            onToggleTheme: () {},
            inspectedFiles: const [sampleFile],
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('adaptive_phone_bottom_bar')), findsNothing);
      expect(find.byKey(const Key('adaptive_split_inspector')), findsNothing);
      final rail = tester.widget<StudioRail>(find.byType(StudioRail));
      expect(rail.isCollapsed, isTrue);
    });

    testWidgets('Desktop/Ultrawide (>= 1200px) renders expanded rail and split-pane inspector', (tester) async {
      tester.view.physicalSize = const Size(1400, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: FileFusionShell(
            onToggleTheme: () {},
            inspectedFiles: const [sampleFile],
          ),
        ),
      );
      await tester.pumpAndSettle();

      final rail = tester.widget<StudioRail>(find.byType(StudioRail));
      expect(rail.isCollapsed, isFalse);
      expect(find.byKey(const Key('adaptive_split_inspector')), findsOneWidget);
      expect(find.text('FILE INSPECTOR'), findsOneWidget);
      expect(find.text('Open in Preview'), findsOneWidget);
      expect(find.byKey(const Key('global_intake_pill_bar')), findsOneWidget);
    });

    testWidgets('Laptop viewport (1366x768) auto-compacts StudioAppBar height to 44px', (tester) async {
      tester.view.physicalSize = const Size(1366, 768);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: FileFusionShell(
            onToggleTheme: () {},
            inspectedFiles: const [sampleFile],
          ),
        ),
      );
      await tester.pumpAndSettle();

      final appBar = tester.widget<StudioAppBar>(find.byType(StudioAppBar));
      expect(appBar.isCompactHeight, isTrue);
      expect(appBar.preferredSize.height, equals(44));
    });
  });
}
