import 'package:filefusion_desktop/src/rust_ffi_bridge.dart';
import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('RustFfiFileFusionBridge', () {
    test('parses --use-cli-fallback diagnostic flag and exposes backend mode honestly', () async {
      final ffiDefault = RustFfiFileFusionBridge.createFromArgs([]);
      expect(ffiDefault.useCliFallback, isFalse);

      final cliForced = RustFfiFileFusionBridge.createFromArgs(['--use-cli-fallback']);
      expect(cliForced.useCliFallback, isTrue);
      await cliForced.initCore();
      expect(cliForced.isInitialized, isTrue);
      expect(cliForced.isNativeLibraryLoaded, isFalse);
      expect(cliForced.backendMode, 'cli_fallback');
      await cliForced.dispose();
    });

    test('in-process FRB v2 dispatch overhead stays well below 10 ms', () async {
      final bridge = RustFfiFileFusionBridge(useCliFallback: true);
      await bridge.initCore();

      final events = <FrbProgressEvent>[];
      final sub = bridge.subscribeProgress().listen(events.add);

      final avgMicros = await bridge.benchmarkDispatchOverheadMicros(iterations: 50);
      await Future<void>.delayed(Duration.zero);

      expect(avgMicros, lessThan(10000.0)); // < 10 ms per call
      expect(events.length, 50);

      final stats = await bridge.progressBusStats();
      expect(stats.activeJobs, 0);

      await sub.cancel();
      await bridge.dispose();
    });
  });
}
