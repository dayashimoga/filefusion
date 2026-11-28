<script lang="ts">
  import type { WasmInspectionReport } from '@filefusion/wasm';
  import { MAX_SINGLE_FILE_BYTES } from '@filefusion/wasm';
  import { inspectFileBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  export interface InspectedItem {
    file: File;
    report: WasmInspectionReport;
  }

  interface Props {
    onFilesInspected: (items: InspectedItem[]) => void;
  }

  let { onFilesInspected }: Props = $props();

  let isDraggingOver = $state(false);
  let isProcessing = $state(false);
  let errorMessage = $state<string | null>(null);
  let fileInputRef: HTMLInputElement | null = null;

  function handleDragOver(e: DragEvent) {
    e.preventDefault();
    e.stopPropagation();
    isDraggingOver = true;
  }

  function handleDragLeave(e: DragEvent) {
    e.preventDefault();
    e.stopPropagation();
    isDraggingOver = false;
  }

  async function handleDrop(e: DragEvent) {
    e.preventDefault();
    e.stopPropagation();
    isDraggingOver = false;

    if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {
      await processFiles(Array.from(e.dataTransfer.files));
    }
  }

  function handleFileInputChange(e: Event) {
    const target = e.target as HTMLInputElement;
    if (target.files && target.files.length > 0) {
      processFiles(Array.from(target.files));
      target.value = '';
    }
  }

  function triggerBrowse() {
    fileInputRef?.click();
  }

  async function processFiles(files: File[]) {
    errorMessage = null;
    isProcessing = true;

    try {
      const inspectedItems: InspectedItem[] = [];

      for (const file of files) {
        if (file.size > MAX_SINGLE_FILE_BYTES) {
          throw new Error(`File '${file.name}' exceeds maximum single file budget of 1.5 GB (${(file.size / (1024 * 1024 * 1024)).toFixed(2)} GB).`);
        }

        // Read up to 64KB for instant magic-byte and entropy analysis
        const sliceLength = Math.min(file.size, 65536);
        const slice = file.slice(0, sliceLength);
        const buffer = await slice.arrayBuffer();
        const bytes = new Uint8Array(buffer);

        const report = inspectFileBytes(file.name, bytes);
        // Overwrite sizeBytes with actual file.size for accurate display
        report.sizeBytes = file.size;

        inspectedItems.push({ file, report });
      }

      onFilesInspected(inspectedItems);
    } catch (err: unknown) {
      errorMessage = err instanceof Error ? err.message : String(err);
    } finally {
      isProcessing = false;
    }
  }
</script>

<div
  class="drop-zone"
  class:dragging-over={isDraggingOver}
  class:processing={isProcessing}
  role="region"
  aria-label="Universal File Drop Zone"
  ondragover={handleDragOver}
  ondragleave={handleDragLeave}
  ondrop={handleDrop}
>
  <input
    bind:this={fileInputRef}
    type="file"
    multiple
    class="sr-only-input"
    onchange={handleFileInputChange}
    aria-hidden="true"
    tabindex="-1"
  />

  <div class="drop-content">
    <div class="drop-icon-container" aria-hidden="true">
      <UiIcon
        name={isProcessing ? 'cpu' : 'upload'}
        size={36}
        color={isDraggingOver ? 'var(--ff-primary)' : 'var(--ff-text-secondary)'}
      />
    </div>

    <div class="drop-text-group">
      <h3 class="drop-title">
        {#if isProcessing}
          Inspecting File Signatures &amp; Magic Bytes...
        {:else if isDraggingOver}
          Release to Auto-Inspect Files
        {:else}
          Drag &amp; Drop Any Files Here
        {/if}
      </h3>
      <p class="drop-subtitle">
        Instant offline magic-byte analysis, entropy calculation, and spoofing detection
      </p>
    </div>

    <div class="browse-action">
      <button
        type="button"
        class="browse-btn"
        disabled={isProcessing}
        onclick={triggerBrowse}
      >
        <UiIcon name="file" size={16} />
        <span>Browse Files</span>
      </button>
      <span class="file-limits">Any format &bull; Up to 1.5 GB per file</span>
    </div>

    {#if errorMessage}
      <div class="error-banner" role="alert">
        <UiIcon name="alert" size={16} color="var(--ff-danger)" />
        <span>{errorMessage}</span>
      </div>
    {/if}

    <!-- 100% Offline Privacy Guarantee Badge -->
    <div class="privacy-badge">
      <UiIcon name="shield" size={14} color="var(--ff-success)" />
      <span>100% Local In-Browser Processing &bull; Files never leave your device</span>
    </div>
  </div>
</div>

<style>
  .drop-zone {
    width: 100%;
    border: 2px dashed var(--ff-border);
    border-radius: var(--ff-radius-lg);
    background-color: var(--ff-surface);
    padding: 48px 24px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    transition: all var(--ff-transition-speed) var(--ff-ease);
    box-shadow: var(--ff-shadow-sm);
    position: relative;
    overflow: hidden;
  }

  .drop-zone:hover {
    border-color: var(--ff-border-highlight);
    background-color: var(--ff-surface-card);
  }

  .drop-zone.dragging-over {
    border-color: var(--ff-primary);
    border-style: solid;
    background-color: var(--ff-surface-card);
    box-shadow: 0 0 25px var(--ff-primary-glow);
    transform: scale(1.005);
  }

  .drop-zone.processing {
    opacity: 0.8;
    pointer-events: none;
  }

  .sr-only-input {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }

  .drop-content {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 20px;
    max-width: 540px;
  }

  .drop-icon-container {
    width: 72px;
    height: 72px;
    border-radius: var(--ff-radius-lg);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: var(--ff-shadow-sm);
    transition: transform var(--ff-transition-speed);
  }

  .dragging-over .drop-icon-container {
    transform: translateY(-4px);
    border-color: var(--ff-primary);
    box-shadow: 0 0 15px var(--ff-primary-glow);
  }

  .drop-text-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .drop-title {
    font-size: 1.25rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    margin: 0;
  }

  .drop-subtitle {
    font-size: 0.875rem;
    color: var(--ff-text-secondary);
    margin: 0;
  }

  .browse-action {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  .browse-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 22px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-primary);
    color: #0B0F19;
    font-size: 0.875rem;
    font-weight: 600;
    transition: all var(--ff-transition-speed) var(--ff-ease);
  }

  .browse-btn:hover:not(:disabled) {
    box-shadow: 0 0 15px var(--ff-primary);
    transform: translateY(-1px);
  }

  .file-limits {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
  }

  .error-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 14px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-danger-bg);
    border: 1px solid var(--ff-danger);
    color: var(--ff-danger);
    font-size: 0.8125rem;
  }

  .privacy-badge {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 14px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
    margin-top: 8px;
  }
</style>
