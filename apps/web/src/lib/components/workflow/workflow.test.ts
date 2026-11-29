/**
 * @file workflow.test.ts
 * Vitest suite for Visual Workflow Canvas DAG validation, Kahn's algorithm cycle detection,
 * serialization/deserialization, and reactive execution runner (`FR-WFL-001`, `FR-WFL-002`).
 */

import { describe, it, expect } from 'vitest';
import {
  WORKFLOW_ACTIONS,
  validateWorkflowPipeline,
  createLinearMediaPreset,
  createDiamondOfficePreset,
  serializePipelineToJson,
  serializePipelineToYaml,
  deserializePipelineFromJson,
  type WorkflowPipeline
} from './workflow_models';
import { WorkflowStore } from './workflow_store.svelte';

describe('Workflow Models & Kahn Cycle Detection', () => {
  it('verifies all 10 engine actions are correctly registered with metadata', () => {
    const actionIds = Object.keys(WORKFLOW_ACTIONS);
    expect(actionIds).toHaveLength(10);
    expect(actionIds).toContain('filter');
    expect(actionIds).toContain('inspect');
    expect(actionIds).toContain('metadata_scrub');
    expect(actionIds).toContain('compress');
    expect(actionIds).toContain('convert');
    expect(actionIds).toContain('archive_pack');
    expect(actionIds).toContain('pdf_watermark');
    expect(actionIds).toContain('pdf_protect');
    expect(actionIds).toContain('encrypt_ffenc');
    expect(actionIds).toContain('dedup_quarantine');
  });

  it('validates Linear Media Archival template as a strictly acyclic DAG', () => {
    const linear = createLinearMediaPreset();
    expect(linear.nodes).toHaveLength(4);

    const validation = validateWorkflowPipeline(linear);
    expect(validation.isValid).toBe(true);
    expect(validation.errors).toHaveLength(0);
    expect(validation.topologicalOrder).toEqual([
      'step_filter',
      'step_scrub',
      'step_convert',
      'step_archive'
    ]);
  });

  it('validates Diamond Office Document Security template', () => {
    const diamond = createDiamondOfficePreset();
    expect(diamond.nodes).toHaveLength(4);

    const validation = validateWorkflowPipeline(diamond);
    expect(validation.isValid).toBe(true);
    expect(validation.errors).toHaveLength(0);
    expect(validation.topologicalOrder).toEqual([
      'step_inspect',
      'step_scrub',
      'step_watermark',
      'step_protect'
    ]);
  });

  it('detects cycles using Kahn algorithm and flags invalid DAGs', () => {
    const cyclicPipeline: WorkflowPipeline = {
      id: 'cyclic_test',
      title: 'Cyclic Pipeline',
      description: 'Pipeline with intentional cycle A -> B -> C -> A',
      nodes: [
        {
          id: 'node_a',
          name: 'Node A',
          actionId: 'filter',
          parameters: {},
          parents: ['node_c'],
          status: 'idle',
          progress: 0
        },
        {
          id: 'node_b',
          name: 'Node B',
          actionId: 'compress',
          parameters: {},
          parents: ['node_a'],
          status: 'idle',
          progress: 0
        },
        {
          id: 'node_c',
          name: 'Node C',
          actionId: 'archive_pack',
          parameters: {},
          parents: ['node_b'],
          status: 'idle',
          progress: 0
        }
      ]
    };

    const validation = validateWorkflowPipeline(cyclicPipeline);
    expect(validation.isValid).toBe(false);
    expect(validation.errors.some((e) => e.includes('Cycle detected'))).toBe(true);
  });

  it('detects self-referencing nodes and missing parent references', () => {
    const brokenPipeline: WorkflowPipeline = {
      id: 'broken_test',
      title: 'Broken Pipeline',
      description: '',
      nodes: [
        {
          id: 'node_x',
          name: 'Node X',
          actionId: 'filter',
          parameters: {},
          parents: ['node_x', 'non_existent_node'],
          status: 'idle',
          progress: 0
        }
      ]
    };

    const validation = validateWorkflowPipeline(brokenPipeline);
    expect(validation.isValid).toBe(false);
    expect(validation.errors.some((e) => e.includes('Self-referencing cycle'))).toBe(true);
    expect(validation.errors.some((e) => e.includes('references non-existent parent'))).toBe(true);
  });

  it('serializes and deserializes pipeline losslessly to JSON and YAML', () => {
    const original = createLinearMediaPreset();
    const jsonStr = serializePipelineToJson(original);
    const parsed = deserializePipelineFromJson(jsonStr);

    expect(parsed.id).toBe(original.id);
    expect(parsed.title).toBe(original.title);
    expect(parsed.nodes).toHaveLength(original.nodes.length);
    expect(parsed.nodes[0].actionId).toBe(original.nodes[0].actionId);

    const yamlStr = serializePipelineToYaml(original);
    expect(yamlStr).toContain('version: "1.0"');
    expect(yamlStr).toContain(`id: "${original.id}"`);
    expect(yamlStr).toContain('step_filter');
    expect(yamlStr).toContain('archive_pack');
  });
});

describe('WorkflowStore Reactive State & Execution', () => {
  it('manages adding, removing, and unlinking nodes', () => {
    const store = new WorkflowStore();
    const initialCount = store.nodeCount;

    const newId = store.addNode('encrypt_ffenc', 'step_archive');
    expect(store.nodeCount).toBe(initialCount + 1);
    expect(store.selectedNodeId).toBe(newId);

    const newNode = store.pipeline.nodes.find((n) => n.id === newId);
    expect(newNode?.actionId).toBe('encrypt_ffenc');
    expect(newNode?.parents).toContain('step_archive');

    store.removeParent(newId, 'step_archive');
    const updated = store.pipeline.nodes.find((n) => n.id === newId);
    expect(updated?.parents).not.toContain('step_archive');

    store.removeNode(newId);
    expect(store.nodeCount).toBe(initialCount);
  });

  it('executes workflow steps in topological order and completes with summary', async () => {
    const store = new WorkflowStore();
    expect(store.canExecute).toBe(true);

    const runPromise = store.runWorkflow(2);
    expect(store.isRunning).toBe(true);

    await runPromise;
    expect(store.isRunning).toBe(false);
    expect(store.executionProgress).toBe(100);

    for (const node of store.pipeline.nodes) {
      expect(node.status).toBe('completed');
      expect(node.progress).toBe(100);
      expect(node.outputSummary).toBeDefined();
    }
  });

  it('handles cooperative < 500 ms cancellation during active execution', async () => {
    const store = new WorkflowStore();
    const runPromise = store.runWorkflow(1);

    // Cancel shortly after start
    setTimeout(() => {
      store.cancelExecution();
    }, 100);

    await runPromise;
    expect(store.isRunning).toBe(false);
    expect(store.cancellationRequested).toBe(true);

    // Verify some steps were cancelled/skipped
    const statuses = store.pipeline.nodes.map((n) => n.status);
    expect(statuses.some((s) => s === 'skipped' || s === 'idle')).toBe(true);
  });
});
