import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('PresetSelector Widget Tests', () {
    testWidgets('Displays all 4 presets and selects tapped preset',
        (tester) async {
      CompressionPreset currentPreset = CompressionPreset.balanced;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StatefulBuilder(
              builder: (context, setState) {
                return PresetSelector(
                  selectedPreset: currentPreset,
                  onPresetChanged: (preset) {
                    setState(() => currentPreset = preset);
                  },
                );
              },
            ),
          ),
        ),
      );

      // Check all 4 labels
      expect(find.text('Fast'), findsOneWidget);
      expect(find.text('Balanced'), findsOneWidget);
      expect(find.text('Maximum'), findsOneWidget);
      expect(find.text('Lossless'), findsOneWidget);

      // Tap Maximum preset
      await tester.tap(find.text('Maximum'));
      await tester.pumpAndSettle();

      expect(currentPreset, equals(CompressionPreset.maximum));
    });
  });

  group('AdvancedDrawer Widget Tests', () {
    testWidgets('Renders sliders, thread stepper, and privacy switches',
        (tester) async {
      double quality = 80.0;
      int threads = 4;
      bool stripMetadata = true;
      bool dryRun = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StatefulBuilder(
              builder: (context, setState) {
                return AdvancedDrawer(
                  quality: quality,
                  onQualityChanged: (q) => setState(() => quality = q),
                  threads: threads,
                  onThreadsChanged: (t) => setState(() => threads = t),
                  stripMetadata: stripMetadata,
                  onStripMetadataChanged: (s) =>
                      setState(() => stripMetadata = s),
                  dryRun: dryRun,
                  onDryRunChanged: (d) => setState(() => dryRun = d),
                  availableCodecs: const ['zstd', 'lz4', 'brotli'],
                  selectedCodec: 'zstd',
                );
              },
            ),
          ),
        ),
      );

      // Verify controls
      expect(find.text('Quality / Effort Target'), findsOneWidget);
      expect(find.text('80%'), findsOneWidget);
      expect(find.text('Parallel Rayon Worker Threads'), findsOneWidget);
      expect(find.text('4'), findsOneWidget);
      expect(find.text('Strip Privacy Metadata (EXIF / GPS)'), findsOneWidget);
      expect(find.text('Dry-Run Mode (Savings Preview)'), findsOneWidget);
      expect(find.text('ZSTD'), findsOneWidget);

      // Increase threads
      await tester.tap(find.byTooltip('Increase threads'));
      await tester.pumpAndSettle();
      expect(threads, equals(5));

      // Toggle dry run
      await tester.tap(find.byType(Switch).last);
      await tester.pumpAndSettle();
      expect(dryRun, isTrue);
    });
  });

  group('ProgressiveDisclosureCard Widget Tests', () {
    testWidgets('Toggles advanced drawer and triggers action execution',
        (tester) async {
      bool actionExecuted = false;
      CompressionPreset preset = CompressionPreset.balanced;
      double quality = 85.0;
      int threads = 4;
      bool stripMetadata = true;
      bool dryRun = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: ProgressiveDisclosureCard(
                selectedPreset: preset,
                onPresetChanged: (p) => preset = p,
                onExecuteAction: () => actionExecuted = true,
                actionLabel: 'Compress Now',
                quality: quality,
                onQualityChanged: (q) => quality = q,
                threads: threads,
                onThreadsChanged: (t) => threads = t,
                stripMetadata: stripMetadata,
                onStripMetadataChanged: (s) => stripMetadata = s,
                dryRun: dryRun,
                onDryRunChanged: (d) => dryRun = d,
              ),
            ),
          ),
        ),
      );

      // Verify Quick Action elements
      expect(find.text('Compress Now'), findsOneWidget);
      expect(find.text('Advanced'), findsOneWidget);

      // Advanced drawer starts collapsed (AnimatedCrossFade first child)
      expect(find.text('Hide Advanced'), findsNothing);

      // Tap Advanced toggle
      await tester.tap(find.text('Advanced'));
      await tester.pumpAndSettle();

      // Now expanded
      expect(find.text('Hide Advanced'), findsOneWidget);
      expect(find.text('Quality / Effort Target'), findsOneWidget);

      // Tap action button
      await tester.tap(find.text('Compress Now'));
      expect(actionExecuted, isTrue);
    });
  });
}
