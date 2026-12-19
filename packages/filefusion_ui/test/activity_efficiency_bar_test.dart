import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('ActivityEfficiencyBar renders efficiency meters and Retry Failed trigger', (tester) async {
    var retried = false;
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: ActivityEfficiencyBar(
            snapshot: const ResourceEfficiencySnapshot(
              mbPerSecPerCore: 12.45,
              rssToInputRatio: 2.1,
              savingsPctPerCpuSec: 8.75,
            ),
            pausedCount: 2,
            onRetryFailed: () => retried = true,
          ),
        ),
      ),
    );

    expect(find.text('12.45 MB/s'), findsOneWidget);
    expect(find.text('2.10x'), findsOneWidget);
    expect(find.text('8.75%'), findsOneWidget);
    expect(find.text('Paused'), findsOneWidget);
    await tester.tap(find.byKey(const Key('activity_retry_failed_btn')));
    expect(retried, isTrue);
  });
}
