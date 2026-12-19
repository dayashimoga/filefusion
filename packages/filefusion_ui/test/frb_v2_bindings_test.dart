import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('FRB v2 DTO parity and ProgressBus', () {
    test('FrbProgressEvent and FrbProgressBusStats round-trip snake_case JSON', () {
      const event = FrbProgressEvent(
        jobId: 'job-v2-001',
        phase: 'verify',
        stage: 'Verifying output',
        itemIndex: 1,
        totalItems: 3,
        bytesProcessed: 2048,
        totalBytes: 4096,
        currentPath: '/tmp/sample.pdf',
        fractionComplete: 0.5,
        etaMs: 900,
        isComplete: false,
        isCancelled: false,
        outputPath: '/tmp/sample_out.pdf',
      );

      final json = event.toJson();
      expect(json['phase'], 'verify');
      expect(json['bytes_processed'], 2048);
      expect(json['total_bytes'], 4096);
      expect(json['is_cancelled'], false);
      expect(json['eta_ms'], 900);

      final decoded = FrbProgressEvent.fromJson(json);
      expect(decoded.jobId, event.jobId);
      expect(decoded.phase, 'verify');
      expect(decoded.bytesProcessed, 2048);
      expect(decoded.totalBytes, 4096);
      expect(decoded.etaMs, 900);
      expect(decoded.outputPath, '/tmp/sample_out.pdf');

      const stats = FrbProgressBusStats(activeJobs: 2, historyCount: 15, subscriberCount: 3);
      final statsBack = FrbProgressBusStats.fromJson(stats.toJson());
      expect(statsBack.activeJobs, 2);
      expect(statsBack.historyCount, 15);
      expect(statsBack.subscriberCount, 3);
    });

    test('FrbProgressBus filters events per job and FrbCancellationToken notifies once', () async {
      final bus = FrbProgressBus();
      final token = FrbCancellationToken();
      var cancelCalls = 0;
      token.onCancelled(() => cancelCalls++);

      final received = <FrbProgressEvent>[];
      final sub = bus.streamForJob('job-a').listen(received.add);

      bus.emit(
        const FrbProgressEvent(
          jobId: 'job-b',
          stage: 'Skip',
          itemIndex: 0,
          totalItems: 1,
          currentPath: 'b.png',
          fractionComplete: 0.1,
          isComplete: false,
        ),
      );
      bus.emit(
        const FrbProgressEvent(
          jobId: 'job-a',
          phase: 'done',
          stage: 'Completed',
          itemIndex: 0,
          totalItems: 1,
          currentPath: 'a.png',
          fractionComplete: 1.0,
          isComplete: true,
        ),
      );

      await Future<void>.delayed(Duration.zero);
      expect(received.length, 1);
      expect(received.first.jobId, 'job-a');
      expect(received.first.phase, 'done');

      token.cancel();
      token.cancel();
      expect(token.isCancelled, isTrue);
      expect(cancelCalls, 1);

      await sub.cancel();
      await bus.close();
    });
  });
}
