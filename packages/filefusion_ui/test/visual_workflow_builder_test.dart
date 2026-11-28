import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('WorkflowPipelineModel Tests', () {
    test('linearMediaPreset validates cleanly', () {
      final pipeline = WorkflowPipelineModel.linearMediaPreset();
      expect(pipeline.nodes.length, 4);

      final result = pipeline.validate();
      expect(result.isValid, isTrue);
      expect(result.errors, isEmpty);
      expect(result.nodeCount, 4);
      expect(result.summary, contains('Valid DAG'));
    });

    test('diamondOfficePreset validates cleanly with fan-out and fan-in', () {
      final pipeline = WorkflowPipelineModel.diamondOfficePreset();
      expect(pipeline.nodes.length, 5);

      final result = pipeline.validate();
      expect(result.isValid, isTrue);
      expect(result.errors, isEmpty);
      expect(result.nodeCount, 5);
    });

    test('validates detects empty pipeline', () {
      final pipeline = WorkflowPipelineModel(id: 'empty', title: 'Empty');
      final result = pipeline.validate();
      expect(result.isValid, isFalse);
      expect(result.errors.first, contains('at least one node'));
    });

    test('validates detects missing parent reference', () {
      final pipeline = WorkflowPipelineModel(
        id: 'bad-parent',
        title: 'Bad Parent',
        nodes: [
          WorkflowNodeModel(
            id: 'n1',
            name: 'Step 1',
            actionType: WorkflowActionType.filter,
            parents: ['non_existent_node'],
          ),
        ],
      );
      final result = pipeline.validate();
      expect(result.isValid, isFalse);
      expect(result.errors.first, contains('references non-existent parent'));
    });

    test('validates detects direct cycle / self reference', () {
      final pipeline = WorkflowPipelineModel(
        id: 'self-cycle',
        title: 'Self Cycle',
        nodes: [
          WorkflowNodeModel(
            id: 'n1',
            name: 'Step 1',
            actionType: WorkflowActionType.filter,
            parents: ['n1'],
          ),
        ],
      );
      final result = pipeline.validate();
      expect(result.isValid, isFalse);
      expect(result.errors.first, contains('Self-referencing cycle'));
    });

    test('validates detects 2-node cycle', () {
      final pipeline = WorkflowPipelineModel(
        id: 'loop-cycle',
        title: 'Loop Cycle',
        nodes: [
          WorkflowNodeModel(
            id: 'n1',
            name: 'Step 1',
            actionType: WorkflowActionType.filter,
            parents: ['n2'],
          ),
          WorkflowNodeModel(
            id: 'n2',
            name: 'Step 2',
            actionType: WorkflowActionType.compress,
            parents: ['n1'],
          ),
        ],
      );
      final result = pipeline.validate();
      expect(result.isValid, isFalse);
      expect(result.errors.first, contains('Cycle detected'));
    });

    test('exports clean YAML and JSON', () {
      final pipeline = WorkflowPipelineModel.linearMediaPreset();
      final yaml = pipeline.toYamlString();
      expect(yaml, contains('version: "1.0"'));
      expect(yaml, contains('id: "watch-media-scrub-webp-archive"'));
      expect(yaml, contains('action: "filter"'));
      expect(yaml, contains('action: "metadata_scrub"'));

      final json = pipeline.toJsonString();
      expect(json, contains('"version": "1.0"'));
      expect(json, contains('"id": "watch-media-scrub-webp-archive"'));
    });
  });

  group('VisualWorkflowBuilder Widget Tests', () {
    testWidgets('renders linear template nodes and validation banner',
        (tester) async {
      tester.view.physicalSize = const Size(1280, 1200);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: const Scaffold(
            body: VisualWorkflowBuilder(),
          ),
        ),
      );

      // Verify header and template
      expect(find.text('Visual Workflow Builder'), findsOneWidget);
      expect(find.text('Add Step'), findsOneWidget);
      expect(find.text('Export YAML'), findsOneWidget);
      expect(find.text('Run Pipeline'), findsOneWidget);

      // Verify validation banner
      expect(find.textContaining('Valid DAG'), findsOneWidget);
      expect(find.text('4 Steps'), findsOneWidget);

      // Verify step cards
      expect(find.text('Filter Images'), findsOneWidget);
      expect(find.text('Privacy Metadata Scrub'), findsOneWidget);
      expect(find.text('Transcode to WebP'), findsOneWidget);
      expect(find.text('Pack into .tar.zst'), findsOneWidget);
    });

    testWidgets('allows adding an action step via modal palette',
        (tester) async {
      tester.view.physicalSize = const Size(1280, 1200);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: const Scaffold(
            body: VisualWorkflowBuilder(),
          ),
        ),
      );

      // Tap Add Step
      await tester.tap(find.text('Add Step'));
      await tester.pumpAndSettle();

      // Verify action palette modal opened
      expect(find.text('Add Workflow Action Step'), findsOneWidget);
      expect(find.text('Inspect & Probe'), findsOneWidget);

      // Select Inspect & Probe
      await tester.tap(find.text('Inspect & Probe'));
      await tester.pumpAndSettle();

      // Now should have 5 steps
      expect(find.text('5 Steps'), findsOneWidget);
    });

    testWidgets('allows deleting a step and updates count', (tester) async {
      tester.view.physicalSize = const Size(1280, 1200);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: const Scaffold(
            body: VisualWorkflowBuilder(),
          ),
        ),
      );

      expect(find.text('4 Steps'), findsOneWidget);

      // Tap delete on first step
      final deleteButtons = find.byTooltip('Delete Step');
      expect(deleteButtons, findsNWidgets(4));
      await tester.tap(deleteButtons.first);
      await tester.pumpAndSettle();

      // Now should have 3 steps
      expect(find.text('3 Steps'), findsOneWidget);
    });

    testWidgets('triggers onRunWorkflow when Run Pipeline is pressed',
        (tester) async {
      WorkflowPipelineModel? executedPipeline;
      await tester.pumpWidget(
        MaterialApp(
          theme: FileFusionTheme.dark(),
          home: Scaffold(
            body: VisualWorkflowBuilder(
              onRunWorkflow: (p) => executedPipeline = p,
            ),
          ),
        ),
      );

      await tester.tap(find.text('Run Pipeline'));
      await tester.pumpAndSettle();

      expect(executedPipeline, isNotNull);
      expect(executedPipeline!.nodes.length, 4);
    });
  });
}
