<!--
  @file DocumentConvertPanel.svelte
  Bidirectional local Document Conversion panel (`20.2.2`) supporting
  PDF <-> EPUB / DOCX / ODT / Markdown / HTML / TXT with page-range selection,
  fidelity pre-flight warnings, 100+ page REST offload notice, and CLI command copy.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { FileFusionWorkerClient } from '@filefusion/wasm';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import { offloadClient } from '$lib/api/offload_client.svelte';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';
  import {
    buildDocConvertCliCommand,
    detectDocFormat,
    DOC_FORMAT_LIST,
    encodeSegmentsToFormat,
    extractSourceSegments,
    getFidelityPreflightWarnings,
    parsePageRange,
    type DocFormat
  } from './doc_convert';

  interface Props {
    initialFiles?: InspectedItem[];
  }

  let { initialFiles = [] }: Props = $props();

  const workerClient = new FileFusionWorkerClient();

  let activeFile = $state<File | null>(null);
  let queuedFiles = $state<File[]>([]);
  let targetFormat = $state<DocFormat>('epub');
  let pageRange = $state<string>('all');
  let isConverting = $state<boolean>(false);
  let copiedCmd = $state<boolean>(false);
  let statusMessage = $state<string | null>(null);
  let errorMessage = $state<string | null>(null);
  let totalPagesEst = $state<number>(0);

  $effect(() => {
    if (!activeFile && initialFiles.length > 0) {
      selectFile(initialFiles[0].file);
    }
  });

  onDestroy(() => {
    workerClient.terminate();
  });

  function selectFile(file: File) {
    activeFile = file;
    const src = detectDocFormat(file.name);
    targetFormat = src === 'pdf' ? 'epub' : 'pdf';
    statusMessage = null;
    errorMessage = null;
    totalPagesEst = 0;
  }

  function handleSelected(items: InspectedItem[]) {
    if (items.length === 0) return;
    queuedFiles = [...queuedFiles, ...items.map((i) => i.file)];
    if (!activeFile) selectFile(items[0].file);
  }

  function enqueueBatchDocs() {
    const batch = queuedFiles.length > 0 ? queuedFiles : activeFile ? [activeFile] : [];
    if (batch.length === 0) return;
    const fmt = targetFormat;
    const range = pageRange;
    batchQueue.enqueue(
      batch.map((file) => ({
        fileName: file.name,
        sizeBytes: file.size,
        studioId: 'pdf',
        action: `Convert → ${fmt.toUpperCase()}`,
        executor: async ({ reportProgress }) => {
          reportProgress(20, 'Extracting source pages');
          const segments = await extractSourceSegments(file, (buf, name) =>
            workerClient.extractPdfPreview(buf, name)
          );
          const indices = parsePageRange(range, segments.length);
          const selected = indices.map((n) => segments[n - 1]).filter(Boolean);
          if (selected.length === 0) {
            throw new Error(`No pages matched "${range}" in ${file.name}.`);
          }
          reportProgress(75, `Encoding ${fmt.toUpperCase()}`);
          const base = file.name.includes('.') ? file.name.slice(0, file.name.lastIndexOf('.')) : file.name;
          const { bytes, mimeType } = encodeSegmentsToFormat(base, selected, fmt);
          return {
            outputBuffer: new Uint8Array(bytes).buffer,
            outputMime: mimeType,
            outputFileName: `${base}.${fmt}`,
            resultSize: bytes.byteLength
          };
        }
      }))
    );
    statusMessage = `Enqueued ${batch.length} document(s) into Activity Queue (Convert → ${fmt.toUpperCase()}).`;
  }

  const sourceFormat = $derived(activeFile ? detectDocFormat(activeFile.name) : 'pdf');
  const warnings = $derived(getFidelityPreflightWarnings(sourceFormat, targetFormat, totalPagesEst, pageRange));
  const cliCommand = $derived(
    buildDocConvertCliCommand(activeFile?.name ?? 'document.pdf', targetFormat, pageRange)
  );

  async function runConversion() {
    if (!activeFile) return;
    isConverting = true;
    errorMessage = null;
    statusMessage = null;

    try {
      const segments = await extractSourceSegments(activeFile, (buf, name) =>
        workerClient.extractPdfPreview(buf, name)
      );
      totalPagesEst = segments.length;
      if (segments.length === 0) {
        throw new Error('No readable pages or chapters extracted from this document.');
      }

      const indices = parsePageRange(pageRange, segments.length);
      const selected = indices.map((n) => segments[n - 1]).filter(Boolean);
      if (selected.length === 0) {
        throw new Error(`No pages matched range "${pageRange}" (document has ${segments.length}).`);
      }

      const base = activeFile.name.includes('.') ? activeFile.name.slice(0, activeFile.name.lastIndexOf('.')) : activeFile.name;
      const { bytes, mimeType } = encodeSegmentsToFormat(base, selected, targetFormat);

      const blob = new Blob([bytes as BlobPart], { type: mimeType });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${base}.${targetFormat}`;
      a.click();
      URL.revokeObjectURL(url);

      statusMessage = `Converted ${selected.length} / ${segments.length} page(s) to ${targetFormat.toUpperCase()} (${formatBytes(bytes.byteLength)}) locally.`;
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
    } finally {
      isConverting = false;
    }
  }

  async function copyCli() {
    try {
      await navigator.clipboard.writeText(cliCommand);
      copiedCmd = true;
      setTimeout(() => (copiedCmd = false), 1800);
    } catch {
      errorMessage = 'Clipboard unavailable; copy the command below manually.';
    }
  }
</script>

<div class="doc-convert-panel">
  {#if !activeFile}
    <FileDropZone onFilesInspected={handleSelected} />
    <p class="hint">
      Bidirectional local conversion across PDF, EPUB, DOCX, ODT, Markdown, HTML, and TXT with page-range selection and fidelity pre-flight checks.
    </p>
  {:else}
    <div class="panel row-between">
      <div class="meta-col">
        <strong>{activeFile.name}</strong>
        <span>{sourceFormat.toUpperCase()} &bull; {formatBytes(activeFile.size)}</span>
      </div>
      <button type="button" class="chip" onclick={() => { activeFile = null; statusMessage = null; }}>
        Change File
      </button>
    </div>

    <div class="panel">
      <span class="label">Convert Document To</span>
      <div class="chip-row">
        {#each DOC_FORMAT_LIST as fmt}
          <button
            type="button"
            class="chip"
            class:active={targetFormat === fmt.id}
            onclick={() => (targetFormat = fmt.id)}
          >
            {fmt.label}
          </button>
        {/each}
      </div>

      <label class="field">
        <span class="label">Page / Chapter Range (--page-range)</span>
        <input type="text" class="ff-input" bind:value={pageRange} placeholder="all or e.g. 1-5, 8" />
      </label>

      {#if warnings.length > 0}
        <ul class="preflight-box" aria-label="Fidelity pre-flight warnings">
          {#each warnings as w}
            <li>{w}</li>
          {/each}
        </ul>
      {/if}

      <button type="button" class="primary-btn" disabled={isConverting} onclick={runConversion}>
        {isConverting ? 'Converting...' : `Convert ${sourceFormat.toUpperCase()} → ${targetFormat.toUpperCase()} & Download`}
      </button>
      <button type="button" class="chip" onclick={enqueueBatchDocs}>
        Add {queuedFiles.length > 1 ? `${queuedFiles.length} Files` : 'File'} to Batch Queue
      </button>

      {#if statusMessage}
        <div class="status-ok" role="status">{statusMessage}</div>
      {/if}
      {#if errorMessage}
        <div class="status-err" role="alert">{errorMessage}</div>
      {/if}
    </div>

    <div class="panel">
      <div class="row-between">
        <span class="label">Native CLI / Heavy Render Offload ({offloadClient.config.enabled ? 'API On' : 'API Off'})</span>
        <button type="button" class="link-btn" onclick={copyCli}>{copiedCmd ? 'Copied!' : 'Copy CLI'}</button>
      </div>
      <code class="cli-box">{cliCommand}</code>
    </div>
  {/if}
</div>

<style>
  .doc-convert-panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .panel {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .row-between {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }

  .meta-col {
    display: flex;
    flex-direction: column;
    font-size: 0.84rem;
  }

  .meta-col span,
  .hint {
    margin: 0;
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .label {
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip {
    padding: 6px 12px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    font-size: 0.78rem;
    font-weight: 600;
    cursor: pointer;
  }

  .chip.active {
    border-color: var(--ff-primary);
    color: #020617;
    background: var(--ff-primary);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .ff-input {
    padding: 7px 10px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
    font-size: 0.82rem;
  }

  .preflight-box {
    margin: 0;
    padding: 10px 14px 10px 26px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-warning);
    background: var(--ff-warning-bg);
    color: var(--ff-warning);
    font-size: 0.76rem;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .primary-btn {
    padding: 10px 14px;
    border-radius: var(--ff-radius-sm);
    border: none;
    background: var(--ff-primary);
    color: #020617;
    font-size: 0.84rem;
    font-weight: 700;
    cursor: pointer;
  }

  .primary-btn:disabled {
    opacity: 0.6;
  }

  .link-btn {
    border: none;
    background: transparent;
    color: var(--ff-primary);
    font-size: 0.74rem;
    font-weight: 600;
    cursor: pointer;
  }

  .cli-box {
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    color: var(--ff-primary);
    font-size: 0.74rem;
    word-break: break-all;
  }

  .status-ok { font-size: 0.78rem; color: var(--ff-success); }
  .status-err { font-size: 0.78rem; color: var(--ff-danger); }
</style>
