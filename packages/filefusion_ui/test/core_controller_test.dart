import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Controllers Test', () {
    test('ThemeController toggles and updates correctly', () {
      final controller = ThemeController();
      expect(controller.themeMode, equals(ThemeMode.system));

      controller.setThemeMode(ThemeMode.dark);
      expect(controller.themeMode, equals(ThemeMode.dark));

      controller.toggleTheme();
      expect(controller.themeMode, equals(ThemeMode.light));

      controller.toggleTheme();
      expect(controller.themeMode, equals(ThemeMode.dark));
    });

    test(
        'FileFusionCoreController full lifecycle with InMemoryFileFusionBridge',
        () async {
      final bridge = InMemoryFileFusionBridge();
      final controller = FileFusionCoreController(bridge: bridge);

      expect(controller.isInitialized, isFalse);
      expect(controller.inspections.isEmpty, isTrue);

      // Initialize
      await controller.initializeCore();
      expect(controller.isInitialized, isTrue);

      // Doctor
      final doctor = await controller.runDoctorDiagnostics();
      expect(doctor.allHealthy, isTrue);
      expect(controller.doctorReport, isNotNull);
      expect(controller.doctorReport?.availableCodecs.isNotEmpty, isTrue);

      // Inspect files
      final results = await controller.inspectFiles(['doc1.pdf', 'photo.png']);
      expect(results.length, equals(2));
      expect(results[0].format, equals('pdf'));
      expect(results[1].format, equals('png'));
      expect(controller.inspections.length, equals(2));

      // Batch execution
      final events = <FrbProgressEvent>[];
      final subscription = controller.submitBatch(
        const FrbBatchRequest(
          jobId: 'batch-test-01',
          action: 'inspect',
          inputPaths: ['doc1.pdf', 'photo.png'],
        ),
      );

      await for (final evt in subscription) {
        events.add(evt);
      }

      expect(events.isNotEmpty, isTrue);
      expect(events.last.isComplete, isTrue);
      expect(events.last.fractionComplete, equals(1.0));
      expect(controller.activeEvents.length, equals(events.length));

      // Clear inspections
      controller.clearInspections();
      expect(controller.inspections.isEmpty, isTrue);
    });
  });
}
