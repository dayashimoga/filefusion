import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('SplitCurtainDiffViewer (17.2.1)', () {
    test('computes exact byte savings and percentage telemetry', () {
      const m = SplitCurtainMetrics(
        beforeLabel: 'Original',
        afterLabel: 'Optimized',
        beforeBytes: 204800,
        afterBytes: 51200,
        ssim: 0.9821,
        psnrDb: 41.2,
        beforeDpi: 300,
        afterDpi: 150,
      );
      expect(m.savedBytes, 153600);
      expect(m.savingsPercent, closeTo(75.0, 0.01));
      expect(SplitCurtainMetrics.formatBytes(m.savedBytes), '150.0 KB');
    });

    testWidgets('renders SSIM/PSNR/DPI badges and updates split via slider', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: SplitCurtainDiffViewer(
              beforeChild: ColoredBox(color: Colors.red),
              afterChild: ColoredBox(color: Colors.blue),
              metrics: SplitCurtainMetrics(
                beforeLabel: 'Original (300 DPI)',
                afterLabel: 'Downscaled (150 DPI)',
                beforeBytes: 1024000,
                afterBytes: 256000,
                ssim: 0.9742,
                psnrDb: 38.6,
                beforeDpi: 300,
                afterDpi: 150,
              ),
            ),
          ),
        ),
      );

      expect(find.text('SSIM 0.9742'), findsOneWidget);
      expect(find.text('PSNR 38.6 dB'), findsOneWidget);
      expect(find.text('300 → 150 DPI'), findsOneWidget);
      expect(find.textContaining('-75.0%'), findsOneWidget);

      final slider = tester.widget<Slider>(find.byKey(const Key('split_curtain_slider')));
      expect(slider.value, 0.5);
      await tester.drag(find.byKey(const Key('split_curtain_slider')), const Offset(80, 0));
      await tester.pump();
      expect(tester.widget<Slider>(find.byKey(const Key('split_curtain_slider'))).value, greaterThan(0.5));
    });
  });
}
