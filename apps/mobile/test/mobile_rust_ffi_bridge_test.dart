import 'package:filefusion_mobile/src/mobile_rust_ffi_bridge.dart';
import 'package:filefusion_mobile/src/scoped_storage_bridge.dart';
import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('MobileRustFfiBridge & ScopedStorageBridge', () {
    test('reports fallback mode honestly when native .so/.xcframework is absent and streams ProgressBus', () async {
      final bridge = MobileRustFfiBridge();
      await bridge.initCore();
      expect(bridge.isInitialized, isTrue);
      expect(bridge.backendMode, 'fallback_in_memory');

      final received = <FrbProgressEvent>[];
      final sub = bridge.subscribeProgress().listen(received.add);

      final done = await bridge
          .submitBatchJob(
            const FrbBatchRequest(jobId: 'mob-001', action: 'inspect', inputPaths: ['content://media/sample.pdf']),
          )
          .toList();

      await Future<void>.delayed(Duration.zero);
      expect(done.last.isComplete, isTrue);
      expect(received.length, done.length);

      await sub.cancel();
      await bridge.dispose();
    });

    test('ScopedStorageBridge calls native MethodChannel for pick/stage/share', () async {
      const channel = MethodChannel(ScopedStorageBridge.channelName);
      final calls = <String>[];
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger.setMockMethodCallHandler(channel, (call) async {
        calls.add(call.method);
        switch (call.method) {
          case 'pickDocuments':
            return ['/cache/ff_staged/doc.pdf'];
          case 'stageScopedUri':
            return '/cache/ff_staged/report.pdf';
          case 'exportToShareSheet':
            return true;
          default:
            return null;
        }
      });

      final storage = ScopedStorageBridge(channel: channel);
      final picked = await storage.pickDocuments();
      expect(picked, ['/cache/ff_staged/doc.pdf']);

      final staged = await storage.stageScopedUri('content://docs/report.pdf');
      expect(staged, '/cache/ff_staged/report.pdf');

      final shared = await storage.exportToShareSheet(staged, mimeType: 'application/pdf');
      expect(shared, isTrue);
      expect(calls, ['pickDocuments', 'stageScopedUri', 'exportToShareSheet']);

      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger.setMockMethodCallHandler(channel, null);
      storage.dispose();
    });
  });
}
