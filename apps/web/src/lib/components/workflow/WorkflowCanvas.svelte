<!--
  @file WorkflowCanvas.svelte
  Interactive Visual Workflow DAG Canvas (`FR-WFL-002`, `UC-013`, `WCAG 2.1 AA`).
  Features:
  - Directed Acyclic Graph node cards with topological execution order
  - 10 Action types matching job-manager/src/workflow.rs
  - Kahn's algorithm cycle detection & diagnostic validation alert banner
  - Pre-built templates (Linear Media, Diamond Office)
  - Real-time step execution with monotonic progress & < 500 ms cancellation
  - JSON / YAML import & export modals
-->
<script lang="ts">
  import {
    WORKFLOW_ACTIONS,
    type WorkflowActionId,
    type WorkflowCategory
  } from './workflow_models';
  import { workflowStore } from './workflow_store.svelte';

  let showAddStepModal = $state(false);
  let showExportModal = $state(false);
  let showImportModal = $state(false);
  let exportFormat = $state<'json' | 'yaml'>('yaml');
  let importText = $state('');
  let importError = $state<string | null>(null);
  let copiedExport = $state(false);
  let selectedParentToAdd = $state<Record<string, string>>({});

  const categories: WorkflowCategory[] = ['Ingest', 'Transform', 'Package', 'Security'];

  function handleAddStep(actionId: WorkflowActionId) {
    workflowStore.addNode(actionId, workflowStore.selectedNodeId ?? undefined);
    showAddStepModal = false;
  }

  function handleExport() {
    copiedExport = false;
    showExportModal = true;
  }

  function copyExportText() {
    const text = workflowStore.export(exportFormat);
    navigator.clipboard?.writeText(text);
    copiedExport = true;
    setTimeout(() => {
      copiedExport = false;
    }, 2500);
  }

  function handleImportSubmit() {
    importError = null;
    try {
      workflowStore.importJson(importText);
      showImportModal = false;
      importText = '';
    } catch (err: any) {
      importError = err?.message || 'Invalid workflow JSON format';
    }
  }

  function getCategoryColor(cat: WorkflowCategory): string {
    switch (cat) {
      case 'Ingest':
        return 'var(--ff-primary, #00E5FF)';
      case 'Transform':
        return 'var(--ff-accent, #7C4DFF)';
      case 'Package':
        return 'var(--ff-success, #00E676)';
      case 'Security':
        return 'var(--ff-warning, #FFD600)';
    }
  }
</script>

<div class="workflow-canvas" role="region" aria-label="Visual Workflow Canvas">
  <!-- Top Command Header -->
  <header class="canvas-header">
    <div class="header-left">
      <div class="title-row">
        <span class="workflow-badge">DAG WORKFLOW</span>
        <h2 class="workflow-title">{workflowStore.pipeline.title}</h2>
      </div>
      <p class="workflow-desc">{workflowStore.pipeline.description || 'Configurable multi-step automated processing pipeline'}</p>
    </div>

    <div class="header-actions">
      <!-- Template pickers -->
      <div class="btn-group">
        <button
          type="button"
          class="btn-subtle"
          onclick={() => workflowStore.loadTemplate('linear')}
          disabled={workflowStore.isRunning}
          title="Load Linear Media Archival pipeline"
        >
          Media Preset
        </button>
        <button
          type="button"
          class="btn-subtle"
          onclick={() => workflowStore.loadTemplate('diamond')}
          disabled={workflowStore.isRunning}
          title="Load Diamond Office Security pipeline"
        >
          Office Preset
        </button>
      </div>

      <div class="btn-group">
        <button
          type="button"
          class="btn-secondary"
          onclick={() => (showAddStepModal = true)}
          disabled={workflowStore.isRunning}
        >
          + Add Step
        </button>
        <button
          type="button"
          class="btn-secondary"
          onclick={() => (showImportModal = true)}
          disabled={workflowStore.isRunning}
        >
          Import
        </button>
        <button
          type="button"
          class="btn-secondary"
          onclick={handleExport}
        >
          Export
        </button>
      </div>

      <!-- Execution controller -->
      {#if workflowStore.isRunning}
        <button
          type="button"
          class="btn-danger"
          onclick={() => workflowStore.cancelExecution()}
          aria-label="Cancel running workflow in less than 500 milliseconds"
        >
          Cancel (&lt; 500ms)
        </button>
      {:else}
        <button
          type="button"
          class="btn-primary"
          onclick={() => workflowStore.runWorkflow(3)}
          disabled={!workflowStore.canExecute}
          aria-label="Run automated DAG workflow"
        >
          Run Workflow ({workflowStore.nodeCount} Steps)
        </button>
      {/if}
    </div>
  </header>

  <!-- Diagnostic Alert / Validation Status Banner -->
  {#if !workflowStore.validation.isValid}
    <div class="validation-alert error" role="alert">
      <span class="alert-icon">⚠️</span>
      <div class="alert-content">
        <strong>Invalid DAG Graph:</strong>
        <ul>
          {#each workflowStore.validation.errors as err}
            <li>{err}</li>
          {/each}
        </ul>
      </div>
    </div>
  {:else if workflowStore.validation.warnings.length > 0}
    <div class="validation-alert warning" role="region" aria-label="Pipeline warnings">
      <span class="alert-icon">ℹ️</span>
      <div class="alert-content">
        {#each workflowStore.validation.warnings as warn}
          <span>{warn}</span>
        {/each}
      </div>
    </div>
  {/if}

  <!-- Active Execution Progress Bar -->
  {#if workflowStore.isRunning || workflowStore.executionProgress > 0}
    <div class="pipeline-progress-container" aria-live="polite">
      <div class="progress-labels">
        <span>Pipeline Progress: {workflowStore.executionProgress}%</span>
        <span>{workflowStore.isRunning ? 'Executing Topological Sequence...' : 'Execution Finished'}</span>
      </div>
      <div class="progress-track" role="progressbar" aria-valuenow={workflowStore.executionProgress} aria-valuemin={0} aria-valuemax={100}>
        <div class="progress-fill" style="width: {workflowStore.executionProgress}%"></div>
      </div>
    </div>
  {/if}

  <!-- DAG Canvas Node Cards Area -->
  <main class="canvas-body">
    <div class="nodes-grid">
      {#each workflowStore.pipeline.nodes as node, idx (node.id)}
        {@const spec = WORKFLOW_ACTIONS[node.actionId]}
        {@const isSelected = workflowStore.selectedNodeId === node.id}
        <div
          class="node-card"
          class:selected={isSelected}
          class:running={node.status === 'running'}
          class:completed={node.status === 'completed'}
          class:failed={node.status === 'failed'}
          class:skipped={node.status === 'skipped'}
          onclick={() => workflowStore.selectNode(node.id)}
          onkeydown={(e) => { if (e.key === 'Enter') workflowStore.selectNode(node.id); }}
          tabindex="0"
          role="button"
          aria-label="Step {idx + 1}: {node.name}"
        >
          <!-- Card Header -->
          <div class="card-header">
            <div class="step-num-badge">#{idx + 1}</div>
            <div class="action-meta">
              <span class="node-title">{node.name}</span>
              <span
                class="category-pill"
                style="border-color: {getCategoryColor(spec.category)}; color: {getCategoryColor(spec.category)}"
              >
                {spec.category}
              </span>
            </div>
            <button
              type="button"
              class="btn-delete"
              onclick={(e) => {
                e.stopPropagation();
                workflowStore.removeNode(node.id);
              }}
              disabled={workflowStore.isRunning}
              title="Delete step"
              aria-label="Delete step {node.name}"
            >
              ✕
            </button>
          </div>

          <!-- Description -->
          <p class="node-desc">{spec.description}</p>

          <!-- Parent Dependencies -->
          <div class="dependencies-section">
            <span class="dep-label">Incoming Inputs:</span>
            <div class="dep-chips">
              {#if node.parents.length === 0}
                <span class="root-chip">Pipeline Root (Universal Ingest)</span>
              {:else}
                {#each node.parents as parentId}
                  {@const parentNode = workflowStore.pipeline.nodes.find((n) => n.id === parentId)}
                  <span class="parent-chip">
                    ← {parentNode?.name || parentId}
                    <button
                      type="button"
                      class="btn-unlink"
                      onclick={(e) => {
                        e.stopPropagation();
                        workflowStore.removeParent(node.id, parentId);
                      }}
                      disabled={workflowStore.isRunning}
                      title="Unlink dependency"
                    >
                      ×
                    </button>
                  </span>
                {/each}
              {/if}
            </div>

            <!-- Add Parent Selector -->
            {#if !workflowStore.isRunning && workflowStore.pipeline.nodes.length > 1}
              <div class="add-dep-row" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()} role="presentation">
                <select
                  class="dep-select"
                  bind:value={selectedParentToAdd[node.id]}
                  aria-label="Select incoming dependency parent for {node.name}"
                >
                  <option value="">+ Connect parent...</option>
                  {#each workflowStore.pipeline.nodes.filter((p) => p.id !== node.id && !node.parents.includes(p.id)) as availableParent}
                    <option value={availableParent.id}>Link from {availableParent.name}</option>
                  {/each}
                </select>
                {#if selectedParentToAdd[node.id]}
                  <button
                    type="button"
                    class="btn-add-dep"
                    onclick={() => {
                      workflowStore.addParent(node.id, selectedParentToAdd[node.id]);
                      selectedParentToAdd[node.id] = '';
                    }}
                  >
                    Link
                  </button>
                {/if}
              </div>
            {/if}
          </div>

          <!-- Parameter Configuration -->
          <div class="params-section" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()} role="presentation">
            <span class="dep-label">Step Parameters:</span>
            <div class="params-grid">
              {#each Object.entries(node.parameters) as [paramKey, paramVal]}
                <div class="param-field">
                  <label for="{node.id}_{paramKey}" class="param-key">{paramKey}:</label>
                  <input
                    id="{node.id}_{paramKey}"
                    type="text"
                    class="param-input"
                    value={paramVal}
                    onchange={(e) => workflowStore.updateNodeParam(node.id, paramKey, (e.target as HTMLInputElement).value)}
                    disabled={workflowStore.isRunning}
                  />
                </div>
              {/each}
            </div>
          </div>

          <!-- Step Status / Output -->
          <div class="status-footer">
            {#if node.status === 'running'}
              <div class="step-progress-row">
                <span class="status-pill running">Processing... ({node.progress}%)</span>
                <div class="mini-bar"><div class="mini-fill" style="width: {node.progress}%"></div></div>
              </div>
            {:else if node.status === 'completed'}
              <div class="status-summary success">
                <span class="status-pill completed">✓ Completed</span>
                <span class="summary-text">{node.outputSummary || 'Done'}</span>
              </div>
            {:else if node.status === 'skipped'}
              <div class="status-summary warning">
                <span class="status-pill skipped">Skipped</span>
                <span class="summary-text">{node.errorMessage || 'Step bypassed'}</span>
              </div>
            {:else if node.status === 'failed'}
              <div class="status-summary error">
                <span class="status-pill failed">Failed</span>
                <span class="summary-text">{node.errorMessage || 'Execution error'}</span>
              </div>
            {:else}
              <span class="status-pill idle">Idle</span>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  </main>

  <!-- Live Execution Event Stream -->
  <footer class="canvas-logs" aria-label="Workflow Execution Log Stream">
    <div class="logs-header">
      <span class="log-title">Live Execution Logs ({workflowStore.executionLogs.length})</span>
      {#if workflowStore.isRunning}
        <span class="running-indicator">● Active</span>
      {/if}
    </div>
    <div class="log-terminal" role="log">
      {#each workflowStore.executionLogs as logEntry}
        <div class="log-line">{logEntry}</div>
      {/each}
    </div>
  </footer>
</div>

<!-- Add Step Action Modal -->
{#if showAddStepModal}
  <div class="modal-backdrop" onclick={() => (showAddStepModal = false)} onkeydown={(e) => { if (e.key === 'Escape') showAddStepModal = false; }} role="presentation">
    <div
      class="modal-card"
      role="dialog"
      tabindex="-1"
      aria-modal="true"
      aria-labelledby="add-step-title"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
    >
      <div class="modal-header">
        <h3 id="add-step-title">Add Workflow Step</h3>
        <button type="button" class="btn-close" onclick={() => (showAddStepModal = false)}>✕</button>
      </div>

      <div class="modal-body">
        {#each categories as category}
          {@const actions = Object.values(WORKFLOW_ACTIONS).filter((a) => a.category === category)}
          <div class="category-block">
            <h4 class="category-heading" style="color: {getCategoryColor(category)}">{category}</h4>
            <div class="action-cards-list">
              {#each actions as action}
                <button
                  type="button"
                  class="action-item-card"
                  onclick={() => handleAddStep(action.id)}
                >
                  <div class="action-item-header">
                    <strong>{action.label}</strong>
                    <span class="action-id-tag">{action.id}</span>
                  </div>
                  <p class="action-item-desc">{action.description}</p>
                </button>
              {/each}
            </div>
          </div>
        {/each}
      </div>
    </div>
  </div>
{/if}

<!-- Export Pipeline Modal -->
{#if showExportModal}
  <div class="modal-backdrop" onclick={() => (showExportModal = false)} onkeydown={(e) => { if (e.key === 'Escape') showExportModal = false; }} role="presentation">
    <div
      class="modal-card"
      role="dialog"
      tabindex="-1"
      aria-modal="true"
      aria-labelledby="export-pipeline-title"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
    >
      <div class="modal-header">
        <h3 id="export-pipeline-title">Export Workflow Definition</h3>
        <button type="button" class="btn-close" onclick={() => (showExportModal = false)}>✕</button>
      </div>

      <div class="modal-body">
        <div class="format-toggle">
          <label class="radio-label">
            <input type="radio" name="exportFmt" value="yaml" checked={exportFormat === 'yaml'} onchange={() => (exportFormat = 'yaml')} />
            YAML (Rust/JobManager CLI Portable)
          </label>
          <label class="radio-label">
            <input type="radio" name="exportFmt" value="json" checked={exportFormat === 'json'} onchange={() => (exportFormat = 'json')} />
            JSON Standard
          </label>
        </div>

        <textarea
          class="export-textarea"
          readonly
          value={workflowStore.export(exportFormat)}
          rows="14"
          aria-label="Workflow definition output"
        ></textarea>

        <div class="modal-footer-actions">
          <button type="button" class="btn-primary" onclick={copyExportText}>
            {copiedExport ? '✓ Copied to Clipboard!' : 'Copy Definition'}
          </button>
          <button type="button" class="btn-secondary" onclick={() => (showExportModal = false)}>Close</button>
        </div>
      </div>
    </div>
  </div>
{/if}

<!-- Import Pipeline Modal -->
{#if showImportModal}
  <div class="modal-backdrop" onclick={() => (showImportModal = false)} onkeydown={(e) => { if (e.key === 'Escape') showImportModal = false; }} role="presentation">
    <div
      class="modal-card"
      role="dialog"
      tabindex="-1"
      aria-modal="true"
      aria-labelledby="import-pipeline-title"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
    >
      <div class="modal-header">
        <h3 id="import-pipeline-title">Import Workflow Pipeline (JSON)</h3>
        <button type="button" class="btn-close" onclick={() => (showImportModal = false)}>✕</button>
      </div>

      <div class="modal-body">
        <p class="modal-instruction">Paste a valid FileFusion workflow JSON structure below:</p>

        {#if importError}
          <div class="validation-alert error" role="alert">{importError}</div>
        {/if}

        <textarea
          class="export-textarea"
          bind:value={importText}
          placeholder={'{\n  "version": "1.0",\n  "id": "my-pipeline",\n  "title": "Custom Pipeline",\n  "nodes": [...]\n}'}
          rows="12"
          aria-label="Workflow JSON input"
        ></textarea>

        <div class="modal-footer-actions">
          <button type="button" class="btn-primary" onclick={handleImportSubmit} disabled={!importText.trim()}>
            Import Pipeline
          </button>
          <button type="button" class="btn-secondary" onclick={() => (showImportModal = false)}>Cancel</button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .workflow-canvas {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
    padding: 1.5rem;
    height: 100%;
    min-height: calc(100vh - 120px);
    background: var(--ff-surface-bg, #0A0E17);
    color: var(--ff-text, #E0E6ED);
    box-sizing: border-box;
  }

  /* Header */
  .canvas-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 1rem;
    padding: 1.25rem;
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 12px;
  }

  .title-row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .workflow-badge {
    background: rgba(0, 229, 255, 0.12);
    color: var(--ff-primary, #00E5FF);
    font-size: 0.75rem;
    font-weight: 700;
    padding: 0.2rem 0.5rem;
    border-radius: 6px;
    letter-spacing: 0.05em;
  }

  .workflow-title {
    margin: 0;
    font-size: 1.35rem;
    font-weight: 700;
    color: var(--ff-text-bright, #FFFFFF);
  }

  .workflow-desc {
    margin: 0.25rem 0 0 0;
    font-size: 0.875rem;
    color: var(--ff-text-muted, #94A3B8);
  }

  .header-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.75rem;
  }

  .btn-group {
    display: flex;
    gap: 0.5rem;
  }

  .btn-subtle,
  .btn-secondary,
  .btn-primary,
  .btn-danger {
    padding: 0.55rem 1rem;
    font-size: 0.875rem;
    font-weight: 600;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .btn-subtle {
    background: transparent;
    color: var(--ff-text-muted, #94A3B8);
    border: 1px solid var(--ff-border, #1E293B);
  }
  .btn-subtle:hover:not(:disabled) {
    background: var(--ff-surface-hover, #1E293B);
    color: var(--ff-text-bright, #FFFFFF);
  }

  .btn-secondary {
    background: var(--ff-surface-hover, #1E293B);
    color: var(--ff-text, #E0E6ED);
    border: 1px solid var(--ff-border, #2A3B50);
  }
  .btn-secondary:hover:not(:disabled) {
    border-color: var(--ff-primary, #00E5FF);
    color: var(--ff-primary, #00E5FF);
  }

  .btn-primary {
    background: var(--ff-primary, #00E5FF);
    color: #0A0E17;
    border: none;
    font-weight: 700;
  }
  .btn-primary:hover:not(:disabled) {
    box-shadow: 0 0 12px rgba(0, 229, 255, 0.4);
  }

  .btn-danger {
    background: var(--ff-danger, #FF5252);
    color: #FFFFFF;
    border: none;
    font-weight: 700;
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  /* Validation banner */
  .validation-alert {
    display: flex;
    align-items: flex-start;
    gap: 0.75rem;
    padding: 0.85rem 1.25rem;
    border-radius: 8px;
    font-size: 0.875rem;
  }
  .validation-alert.error {
    background: rgba(255, 82, 82, 0.12);
    border: 1px solid var(--ff-danger, #FF5252);
    color: #FFA4A4;
  }
  .validation-alert.warning {
    background: rgba(255, 214, 0, 0.12);
    border: 1px solid var(--ff-warning, #FFD600);
    color: #FFE680;
  }
  .validation-alert ul {
    margin: 0.35rem 0 0 1.25rem;
    padding: 0;
  }

  /* Progress bar */
  .pipeline-progress-container {
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 8px;
    padding: 0.75rem 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  .progress-labels {
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
    color: var(--ff-text-muted, #94A3B8);
  }
  .progress-track {
    width: 100%;
    height: 8px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 4px;
    overflow: hidden;
  }
  .progress-fill {
    height: 100%;
    background: linear-gradient(90deg, var(--ff-primary, #00E5FF), var(--ff-accent, #7C4DFF));
    transition: width 0.25s ease;
  }

  /* Node cards */
  .canvas-body {
    flex: 1;
    overflow-y: auto;
  }

  .nodes-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 1.25rem;
  }

  .node-card {
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 12px;
    padding: 1.15rem;
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .node-card:hover {
    border-color: rgba(0, 229, 255, 0.4);
    transform: translateY(-2px);
  }

  .node-card.selected {
    border-color: var(--ff-primary, #00E5FF);
    box-shadow: 0 0 14px rgba(0, 229, 255, 0.15);
  }

  .node-card.running {
    border-color: var(--ff-primary, #00E5FF);
    animation: pulseBorder 1.5s infinite;
  }

  @keyframes pulseBorder {
    0%, 100% { box-shadow: 0 0 6px rgba(0, 229, 255, 0.2); }
    50% { box-shadow: 0 0 16px rgba(0, 229, 255, 0.5); }
  }

  .card-header {
    display: flex;
    align-items: center;
    gap: 0.65rem;
  }

  .step-num-badge {
    background: var(--ff-surface-hover, #1E293B);
    color: var(--ff-text-muted, #94A3B8);
    font-size: 0.75rem;
    font-weight: 700;
    padding: 0.2rem 0.45rem;
    border-radius: 4px;
  }

  .action-meta {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .node-title {
    font-size: 1rem;
    font-weight: 700;
    color: var(--ff-text-bright, #FFFFFF);
  }

  .category-pill {
    font-size: 0.65rem;
    font-weight: 700;
    text-transform: uppercase;
    border: 1px solid;
    padding: 0.15rem 0.45rem;
    border-radius: 12px;
  }

  .btn-delete {
    background: transparent;
    border: none;
    color: var(--ff-text-muted, #94A3B8);
    cursor: pointer;
    font-size: 1rem;
    padding: 0.2rem 0.4rem;
    border-radius: 4px;
  }
  .btn-delete:hover:not(:disabled) {
    color: var(--ff-danger, #FF5252);
    background: rgba(255, 82, 82, 0.1);
  }

  .node-desc {
    margin: 0;
    font-size: 0.8rem;
    color: var(--ff-text-muted, #94A3B8);
    line-height: 1.35;
  }

  /* Dependencies */
  .dependencies-section,
  .params-section {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    border-top: 1px solid var(--ff-border, #1E293B);
    padding-top: 0.65rem;
  }

  .dep-label {
    font-size: 0.75rem;
    font-weight: 700;
    color: var(--ff-text-muted, #94A3B8);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .dep-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }

  .root-chip {
    font-size: 0.75rem;
    background: rgba(0, 230, 118, 0.1);
    color: var(--ff-success, #00E676);
    border: 1px solid rgba(0, 230, 118, 0.25);
    padding: 0.2rem 0.5rem;
    border-radius: 6px;
  }

  .parent-chip {
    font-size: 0.75rem;
    background: var(--ff-surface-hover, #1E293B);
    color: var(--ff-text, #E0E6ED);
    border: 1px solid var(--ff-border, #2A3B50);
    padding: 0.2rem 0.5rem;
    border-radius: 6px;
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  .btn-unlink {
    background: transparent;
    border: none;
    color: var(--ff-text-muted, #94A3B8);
    cursor: pointer;
    font-size: 0.85rem;
    padding: 0;
  }
  .btn-unlink:hover {
    color: var(--ff-danger, #FF5252);
  }

  .add-dep-row {
    display: flex;
    gap: 0.35rem;
    margin-top: 0.25rem;
  }

  .dep-select {
    flex: 1;
    background: var(--ff-surface-bg, #0A0E17);
    color: var(--ff-text-muted, #94A3B8);
    border: 1px solid var(--ff-border, #1E293B);
    font-size: 0.75rem;
    padding: 0.25rem 0.5rem;
    border-radius: 6px;
  }

  .btn-add-dep {
    background: var(--ff-primary, #00E5FF);
    color: #0A0E17;
    border: none;
    font-size: 0.75rem;
    font-weight: 700;
    padding: 0.25rem 0.6rem;
    border-radius: 6px;
    cursor: pointer;
  }

  /* Parameters */
  .params-grid {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }

  .param-field {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .param-key {
    font-size: 0.75rem;
    color: var(--ff-text-muted, #94A3B8);
    width: 90px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .param-input {
    flex: 1;
    background: var(--ff-surface-bg, #0A0E17);
    border: 1px solid var(--ff-border, #1E293B);
    color: var(--ff-text, #E0E6ED);
    font-size: 0.75rem;
    padding: 0.25rem 0.5rem;
    border-radius: 6px;
  }
  .param-input:focus {
    outline: none;
    border-color: var(--ff-primary, #00E5FF);
  }

  /* Status footer */
  .status-footer {
    border-top: 1px solid var(--ff-border, #1E293B);
    padding-top: 0.65rem;
    display: flex;
    align-items: center;
  }

  .status-pill {
    font-size: 0.7rem;
    font-weight: 700;
    padding: 0.2rem 0.5rem;
    border-radius: 6px;
    text-transform: uppercase;
  }
  .status-pill.idle {
    background: var(--ff-surface-hover, #1E293B);
    color: var(--ff-text-muted, #94A3B8);
  }
  .status-pill.running {
    background: rgba(0, 229, 255, 0.15);
    color: var(--ff-primary, #00E5FF);
  }
  .status-pill.completed {
    background: rgba(0, 230, 118, 0.15);
    color: var(--ff-success, #00E676);
  }
  .status-pill.skipped {
    background: rgba(255, 214, 0, 0.15);
    color: var(--ff-warning, #FFD600);
  }
  .status-pill.failed {
    background: rgba(255, 82, 82, 0.15);
    color: var(--ff-danger, #FF5252);
  }

  .step-progress-row {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  .mini-bar {
    width: 100%;
    height: 4px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 2px;
    overflow: hidden;
  }
  .mini-fill {
    height: 100%;
    background: var(--ff-primary, #00E5FF);
    transition: width 0.15s ease;
  }

  .status-summary {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.75rem;
    overflow: hidden;
  }
  .summary-text {
    color: var(--ff-text-muted, #94A3B8);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Logs stream */
  .canvas-logs {
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 8px;
    padding: 0.75rem 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    max-height: 150px;
  }

  .logs-header {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
    font-weight: 700;
    color: var(--ff-text-muted, #94A3B8);
  }

  .running-indicator {
    color: var(--ff-primary, #00E5FF);
    animation: blink 1s infinite;
  }

  @keyframes blink {
    50% { opacity: 0.3; }
  }

  .log-terminal {
    overflow-y: auto;
    font-family: monospace;
    font-size: 0.75rem;
    line-height: 1.4;
    color: #A0AEC0;
    display: flex;
    flex-direction: column-reverse;
  }
  .log-line {
    padding: 0.1rem 0;
  }

  /* Modals */
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.75);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
    padding: 1.5rem;
  }

  .modal-card {
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 12px;
    width: 100%;
    max-width: 600px;
    max-height: 80vh;
    display: flex;
    flex-direction: column;
    box-shadow: 0 20px 40px rgba(0, 0, 0, 0.5);
    outline: none;
  }

  .modal-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1.25rem 1.5rem;
    border-bottom: 1px solid var(--ff-border, #1E293B);
  }
  .modal-header h3 {
    margin: 0;
    font-size: 1.2rem;
    color: var(--ff-text-bright, #FFFFFF);
  }

  .btn-close {
    background: transparent;
    border: none;
    color: var(--ff-text-muted, #94A3B8);
    font-size: 1.25rem;
    cursor: pointer;
  }
  .btn-close:hover {
    color: #FFFFFF;
  }

  .modal-body {
    padding: 1.25rem 1.5rem;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
  }

  .category-heading {
    margin: 0 0 0.5rem 0;
    font-size: 0.8rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .action-cards-list {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.65rem;
  }

  .action-item-card {
    background: var(--ff-surface-bg, #0A0E17);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 8px;
    padding: 0.75rem;
    text-align: left;
    cursor: pointer;
    color: var(--ff-text, #E0E6ED);
    transition: all 0.15s ease;
  }
  .action-item-card:hover {
    border-color: var(--ff-primary, #00E5FF);
    background: var(--ff-surface-hover, #1E293B);
  }

  .action-item-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 0.85rem;
    margin-bottom: 0.35rem;
  }
  .action-id-tag {
    font-size: 0.65rem;
    color: var(--ff-text-muted, #94A3B8);
    background: rgba(255, 255, 255, 0.05);
    padding: 0.1rem 0.3rem;
    border-radius: 4px;
  }
  .action-item-desc {
    margin: 0;
    font-size: 0.75rem;
    color: var(--ff-text-muted, #94A3B8);
  }

  .format-toggle {
    display: flex;
    gap: 1.5rem;
    font-size: 0.85rem;
  }
  .radio-label {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    cursor: pointer;
  }

  .export-textarea {
    width: 100%;
    background: var(--ff-surface-bg, #0A0E17);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 8px;
    padding: 0.75rem;
    font-family: monospace;
    font-size: 0.8rem;
    color: var(--ff-text-bright, #FFFFFF);
    resize: vertical;
    box-sizing: border-box;
  }
  .export-textarea:focus {
    outline: none;
    border-color: var(--ff-primary, #00E5FF);
  }

  .modal-footer-actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.75rem;
  }

  .modal-instruction {
    margin: 0;
    font-size: 0.85rem;
    color: var(--ff-text-muted, #94A3B8);
  }
</style>
