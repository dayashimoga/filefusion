/**
 * @file workflow_models.ts
 * Visual Workflow Canvas data models, action specifications, Kahn DAG cycle validator,
 * and YAML/JSON serialization (`FR-WFL-001`, `FR-WFL-002`, `UC-013`).
 */

export type WorkflowActionId =
  | 'filter'
  | 'inspect'
  | 'metadata_scrub'
  | 'compress'
  | 'convert'
  | 'archive_pack'
  | 'pdf_watermark'
  | 'pdf_protect'
  | 'encrypt_ffenc'
  | 'dedup_quarantine';

export type WorkflowCategory = 'Ingest' | 'Transform' | 'Package' | 'Security';

export interface WorkflowActionSpec {
  id: WorkflowActionId;
  label: string;
  category: WorkflowCategory;
  description: string;
  icon: string;
  defaultParams: Record<string, string>;
}

export const WORKFLOW_ACTIONS: Record<WorkflowActionId, WorkflowActionSpec> = {
  filter: {
    id: 'filter',
    label: 'Filter',
    category: 'Ingest',
    description: 'Filter files by MIME type, extensions, or byte size bounds',
    icon: 'filter_alt',
    defaultParams: { extensions: 'png,jpg,jpeg', max_size_mb: '50' }
  },
  inspect: {
    id: 'inspect',
    label: 'Inspect & Probe',
    category: 'Ingest',
    description: 'Deep container probing, magic-byte check, and BLAKE3 hashing',
    icon: 'search',
    defaultParams: { deep_probe: 'true', compute_hash: 'blake3' }
  },
  metadata_scrub: {
    id: 'metadata_scrub',
    label: 'Metadata Scrub',
    category: 'Transform',
    description: 'Privacy scrubbing: strip GPS, camera EXIF, authors, and history',
    icon: 'cleaning_services',
    defaultParams: { strip_gps: 'true', strip_exif: 'true' }
  },
  compress: {
    id: 'compress',
    label: 'Compress & Optimize',
    category: 'Transform',
    description: 'Adaptive compression with SSIM/PSNR perceptual constraint',
    icon: 'compress',
    defaultParams: { preset: 'balanced', quality: '85' }
  },
  convert: {
    id: 'convert',
    label: 'Convert Format',
    category: 'Transform',
    description: 'Cross-format document or image transcoding with fidelity check',
    icon: 'transform',
    defaultParams: { target_format: 'webp' }
  },
  archive_pack: {
    id: 'archive_pack',
    label: 'Archive Pack',
    category: 'Package',
    description: 'Pack intermediate results into ZIP, TAR, or Zstandard archive',
    icon: 'archive',
    defaultParams: { format: 'tar.zst', compression_level: '3' }
  },
  pdf_watermark: {
    id: 'pdf_watermark',
    label: 'PDF Watermark',
    category: 'Security',
    description: 'Stamp diagonal text or image watermark with configurable opacity',
    icon: 'water_drop',
    defaultParams: { text: 'CONFIDENTIAL', opacity: '0.3' }
  },
  pdf_protect: {
    id: 'pdf_protect',
    label: 'PDF Protect',
    category: 'Security',
    description: 'Encrypt PDF with AES-256 and restrict copy/print permissions',
    icon: 'lock',
    defaultParams: { algorithm: 'aes256', permissions: 'print_only' }
  },
  encrypt_ffenc: {
    id: 'encrypt_ffenc',
    label: 'Encrypt (.ffenc)',
    category: 'Security',
    description: 'Standalone authenticated AES-256-GCM container encryption',
    icon: 'security',
    defaultParams: { cipher: 'aes256_gcm', kdf: 'argon2id' }
  },
  dedup_quarantine: {
    id: 'dedup_quarantine',
    label: 'Dedup Quarantine',
    category: 'Package',
    description: 'Safe content-defined chunk deduplication and quarantine isolation',
    icon: 'content_copy',
    defaultParams: { policy: 'quarantine_duplicate' }
  }
};

export type NodeExecutionStatus = 'idle' | 'running' | 'completed' | 'failed' | 'skipped';

export interface WorkflowNode {
  id: string;
  name: string;
  actionId: WorkflowActionId;
  parameters: Record<string, string>;
  parents: string[];
  condition?: string;
  status: NodeExecutionStatus;
  progress: number; // 0..100
  errorMessage?: string;
  outputSummary?: string;
}

export interface WorkflowValidationResult {
  isValid: boolean;
  errors: string[];
  warnings: string[];
  nodeCount: number;
  topologicalOrder?: string[];
}

export interface WorkflowPipeline {
  id: string;
  title: string;
  description: string;
  nodes: WorkflowNode[];
}

/**
 * Validates a workflow pipeline using Kahn's algorithm for acyclicity (`FR-WFL-001`).
 */
export function validateWorkflowPipeline(pipeline: WorkflowPipeline): WorkflowValidationResult {
  const errors: string[] = [];
  const warnings: string[] = [];

  if (!pipeline.nodes || pipeline.nodes.length === 0) {
    return {
      isValid: false,
      errors: ['Pipeline must contain at least one node'],
      warnings: [],
      nodeCount: 0
    };
  }

  const nodeIds = new Set<string>();
  for (const node of pipeline.nodes) {
    if (nodeIds.has(node.id)) {
      errors.push(`Duplicate node ID: "${node.id}"`);
    }
    nodeIds.add(node.id);
  }

  // Check parent references
  for (const node of pipeline.nodes) {
    for (const parent of node.parents) {
      if (!nodeIds.has(parent)) {
        errors.push(`Node "${node.name}" (${node.id}) references non-existent parent "${parent}"`);
      }
      if (parent === node.id) {
        errors.push(`Self-referencing cycle detected in node "${node.name}" (${node.id})`);
      }
    }
  }

  const topologicalOrder: string[] = [];

  // Kahn's algorithm for topological sort and cycle detection
  if (errors.length === 0) {
    const inDegree = new Map<string, number>();
    const adjList = new Map<string, string[]>();

    for (const node of pipeline.nodes) {
      inDegree.set(node.id, 0);
      adjList.set(node.id, []);
    }

    for (const node of pipeline.nodes) {
      for (const parent of node.parents) {
        adjList.get(parent)?.push(node.id);
        inDegree.set(node.id, (inDegree.get(node.id) ?? 0) + 1);
      }
    }

    const queue: string[] = [];
    for (const [id, degree] of inDegree.entries()) {
      if (degree === 0) {
        queue.push(id);
      }
    }

    while (queue.length > 0) {
      const current = queue.shift()!;
      topologicalOrder.push(current);

      for (const child of adjList.get(current) ?? []) {
        const newDegree = (inDegree.get(child) ?? 1) - 1;
        inDegree.set(child, newDegree);
        if (newDegree === 0) {
          queue.push(child);
        }
      }
    }

    if (topologicalOrder.length !== pipeline.nodes.length) {
      errors.push('Cycle detected in workflow DAG. Graph must be strictly acyclic.');
    }
  }

  if (pipeline.nodes.length === 1) {
    warnings.push('Single-node pipeline. Multi-step workflows typically chain 2+ actions.');
  }

  return {
    isValid: errors.length === 0,
    errors,
    warnings,
    nodeCount: pipeline.nodes.length,
    topologicalOrder: errors.length === 0 ? topologicalOrder : undefined
  };
}

/**
 * Creates the built-in Linear Media Optimization & Archival Template (`FR-WFL-002`).
 */
export function createLinearMediaPreset(): WorkflowPipeline {
  return {
    id: 'linear-media-scrub-webp-archive',
    title: 'Media Optimization & Archival Pipeline',
    description: 'Filter images, strip EXIF metadata, compress to WebP, and pack into .tar.zst',
    nodes: [
      {
        id: 'step_filter',
        name: 'Filter Images',
        actionId: 'filter',
        parameters: { extensions: 'png,jpg,jpeg', max_size_mb: '100' },
        parents: [],
        status: 'idle',
        progress: 0
      },
      {
        id: 'step_scrub',
        name: 'Privacy Metadata Scrub',
        actionId: 'metadata_scrub',
        parents: ['step_filter'],
        parameters: { strip_gps: 'true', strip_exif: 'true' },
        status: 'idle',
        progress: 0
      },
      {
        id: 'step_convert',
        name: 'Transcode to WebP',
        actionId: 'convert',
        parents: ['step_scrub'],
        parameters: { target_format: 'webp', quality: '85' },
        status: 'idle',
        progress: 0
      },
      {
        id: 'step_archive',
        name: 'Pack into .tar.zst',
        actionId: 'archive_pack',
        parents: ['step_convert'],
        parameters: { format: 'tar.zst', compression_level: '3' },
        status: 'idle',
        progress: 0
      }
    ]
  };
}

/**
 * Creates the built-in Diamond Office PDF Security Template (`FR-WFL-002`).
 */
export function createDiamondOfficePreset(): WorkflowPipeline {
  return {
    id: 'diamond-office-secure-distribute',
    title: 'Diamond Office Document Security',
    description: 'Inspect PDF, scrub authors/history, stamp confidentiality watermark, and AES-256 protect',
    nodes: [
      {
        id: 'step_inspect',
        name: 'Inspect & Hash Document',
        actionId: 'inspect',
        parameters: { deep_probe: 'true', compute_hash: 'blake3' },
        parents: [],
        status: 'idle',
        progress: 0
      },
      {
        id: 'step_scrub',
        name: 'Scrub Document Metadata',
        actionId: 'metadata_scrub',
        parameters: { strip_exif: 'true', strip_gps: 'true' },
        parents: ['step_inspect'],
        status: 'idle',
        progress: 0
      },
      {
        id: 'step_watermark',
        name: 'Apply Confidential Watermark',
        actionId: 'pdf_watermark',
        parameters: { text: 'CONFIDENTIAL // INTERNAL USE ONLY', opacity: '0.25' },
        parents: ['step_scrub'],
        status: 'idle',
        progress: 0
      },
      {
        id: 'step_protect',
        name: 'AES-256 Protect & Lock',
        actionId: 'pdf_protect',
        parameters: { algorithm: 'aes256', permissions: 'print_only' },
        parents: ['step_watermark'],
        status: 'idle',
        progress: 0
      }
    ]
  };
}

/**
 * Serializes a pipeline to JSON string.
 */
export function serializePipelineToJson(pipeline: WorkflowPipeline): string {
  return JSON.stringify(
    {
      version: '1.0',
      id: pipeline.id,
      title: pipeline.title,
      description: pipeline.description,
      nodes: pipeline.nodes.map((n) => ({
        id: n.id,
        name: n.name,
        action: n.actionId,
        parents: n.parents,
        parameters: n.parameters,
        condition: n.condition
      }))
    },
    null,
    2
  );
}

/**
 * Deserializes a pipeline from JSON string.
 */
export function deserializePipelineFromJson(jsonStr: string): WorkflowPipeline {
  const parsed = JSON.parse(jsonStr);
  const nodes: WorkflowNode[] = (parsed.nodes || []).map((raw: any) => {
    const actionId = (raw.action as WorkflowActionId) || 'filter';
    const spec = WORKFLOW_ACTIONS[actionId] || WORKFLOW_ACTIONS.filter;
    return {
      id: String(raw.id || `node_${Date.now()}`),
      name: String(raw.name || spec.label),
      actionId: spec.id,
      parameters: raw.parameters ? { ...raw.parameters } : { ...spec.defaultParams },
      parents: Array.isArray(raw.parents) ? raw.parents.map(String) : [],
      condition: raw.condition ? String(raw.condition) : undefined,
      status: 'idle',
      progress: 0
    };
  });

  return {
    id: String(parsed.id || `workflow_${Date.now()}`),
    title: String(parsed.title || 'Imported Workflow'),
    description: String(parsed.description || ''),
    nodes
  };
}

/**
 * Serializes a pipeline to clean portable YAML format matching `crates/job-manager`.
 */
export function serializePipelineToYaml(pipeline: WorkflowPipeline): string {
  const lines: string[] = [];
  lines.push('version: "1.0"');
  lines.push(`id: "${pipeline.id}"`);
  lines.push(`title: "${pipeline.title.replace(/"/g, '\\"')}"`);
  if (pipeline.description) {
    lines.push(`description: "${pipeline.description.replace(/"/g, '\\"')}"`);
  }
  lines.push('nodes:');
  for (const node of pipeline.nodes) {
    lines.push(`  - id: "${node.id}"`);
    lines.push(`    name: "${node.name.replace(/"/g, '\\"')}"`);
    lines.push(`    action: "${node.actionId}"`);
    if (node.parents.length > 0) {
      lines.push(`    parents: [${node.parents.map((p) => `"${p}"`).join(', ')}]`);
    } else {
      lines.push('    parents: []');
    }
    lines.push('    parameters:');
    for (const [k, v] of Object.entries(node.parameters)) {
      lines.push(`      ${k}: "${v.replace(/"/g, '\\"')}"`);
    }
    if (node.condition) {
      lines.push(`    condition: "${node.condition.replace(/"/g, '\\"')}"`);
    }
  }
  return lines.join('\n');
}
