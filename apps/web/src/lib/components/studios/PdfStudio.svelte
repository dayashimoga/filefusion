<!--
  @file PdfStudio.svelte
  Upgraded Web PDF Studio (`15.2.2`):
  - Real Web Worker PDF inspection (`extractPdfPreview`: version, pages, linearized, encrypted, images)
  - Lazy 20-page `--page-range` streaming bar for 1,000+ page documents
  - Drag-and-drop visual page-thumbnail reordering & exclusion
  - Target-MB & DPI downsampling parity with Flutter PdfStudioView
  - True content redaction (stripping underlying text objects/metadata via native Rust CLI)
  - Vector annotations (Highlight / Note / Square / Stamp) & deterministic CLI command preview
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { FileFusionWorkerClient, type WasmPdfPreviewPayload } from '@filefusion/wasm';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import RestoreWorkbench from './RestoreWorkbench.svelte';
  import DocumentConvertPanel from './DocumentConvertPanel.svelte';
  import DocumentScannerPanel from './DocumentScannerPanel.svelte';
  import {
    buildCompactPageRangeSpec,
    buildPdfCliCommand,
    computePageBatches,
    PDF_PAGE_BATCH_SIZE,
    reorderItems,
    type PdfAnnotationItem,
    type PdfAnnotationSubtype,
    type PdfPageItem,
    type PdfStudioTab
  } from './pdf_ops';

  interface Props {
    initialFiles?: InspectedItem[];
  }

  let { initialFiles = [] }: Props = $props();

  const workerClient = new FileFusionWorkerClient();

  let pdfFiles = $state<File[]>([]);
  let activeTab = $state<PdfStudioTab>('compress');
  let pdfPreview = $state<WasmPdfPreviewPayload | null>(null);
  let isInspecting = $state<boolean>(false);
  let inspectionError = $state<string | null>(null);

  // Compress / resize parity controls (matching Flutter PdfStudioView)
  let targetMb = $state<number>(0);
  let dpi = $state<number>(150);
  let quality = $state<number>(75);
  let grayscale = $state<boolean>(false);
  let stripMetadata = $state<boolean>(true);

  // Reorder / lazy 20-page streaming
  let activeBatchIndex = $state<number>(0);
  let pageItems = $state<PdfPageItem[]>([]);
  let dragFromIdx = $state<number | null>(null);

  // Split / rotate / protect / redaction / annotations
  let pageRange = $state<string>('1-5');
  let rotationDegrees = $state<number>(90);
  let redactTerms = $state<string>('');
  let watermarkText = $state<string>('CONFIDENTIAL');
  let password = $state<string>('');
  let newAnnPage = $state<number>(1);
  let newAnnKind = $state<PdfAnnotationSubtype>('Highlight');
  let newAnnLabel = $state<string>('');
  let annotations = $state<PdfAnnotationItem[]>([]);

  let copiedCmd = $state<boolean>(false);
  let statusNotice = $state<string | null>(null);

  $effect(() => {
    if (pdfFiles.length === 0 && initialFiles.length > 0) {
      const pdfs = initialFiles.filter(
        (item) => item.file.type === 'application/pdf' || item.file.name.toLowerCase().endsWith('.pdf')
      );
      if (pdfs.length > 0) {
        void loadPdfFiles(pdfs.map((i) => i.file));
      }
    }
  });

  onDestroy(() => {
    workerClient.terminate();
  });

  async function loadPdfFiles(files: File[]) {
    pdfFiles = [...pdfFiles, ...files];
    statusNotice = null;
    if (!pdfPreview && pdfFiles.length > 0) {
      await inspectPrimaryPdf(pdfFiles[0]);
    }
  }

  async function inspectPrimaryPdf(file: File) {
    isInspecting = true;
    inspectionError = null;
    try {
      const buf = await file.arrayBuffer();
      const payload = await workerClient.extractPdfPreview(buf, file.name);
      pdfPreview = payload;
      activeBatchIndex = 0;
      rebuildBatchPages(payload, 0);
    } catch (err) {
      inspectionError = err instanceof Error ? err.message : String(err);
    } finally {
      isInspecting = false;
    }
  }

  function rebuildBatchPages(payload: WasmPdfPreviewPayload, batchIdx: number) {
    const start = batchIdx * PDF_PAGE_BATCH_SIZE + 1;
    const end = Math.min(payload.totalPages, start + PDF_PAGE_BATCH_SIZE - 1);
    const items: PdfPageItem[] = [];
    for (let p = start; p <= end; p++) {
      const found = payload.pages.find((pg) => pg.pageNumber === p);
      items.push({
        pageNumber: p,
        included: true,
        previewText: found?.text ? found.text.slice(0, 72) : `Page ${p}`
      });
    }
    pageItems = items;
    pageRange = buildCompactPageRangeSpec(items.map((i) => i.pageNumber));
  }

  function selectBatch(idx: number) {
    activeBatchIndex = idx;
    if (pdfPreview) {
      rebuildBatchPages(pdfPreview, idx);
    }
  }

  function movePage(from: number, to: number) {
    pageItems = reorderItems(pageItems, from, to);
    syncRangeFromThumbnails();
  }

  function togglePageIncluded(idx: number) {
    pageItems = pageItems.map((it, i) => (i === idx ? { ...it, included: !it.included } : it));
    syncRangeFromThumbnails();
  }

  function syncRangeFromThumbnails() {
    const included = pageItems.filter((p) => p.included).map((p) => p.pageNumber);
    pageRange = buildCompactPageRangeSpec(included);
  }

  function addAnnotation() {
    const label = newAnnLabel.trim() || `${newAnnKind} note`;
    annotations = [
      ...annotations,
      {
        id: `ann-${Date.now()}-${annotations.length}`,
        page: Math.max(1, Math.min(pdfPreview?.totalPages ?? 9999, Math.round(newAnnPage))),
        kind: newAnnKind,
        label
      }
    ];
    newAnnLabel = '';
  }

  function removeAnnotation(id: string) {
    annotations = annotations.filter((a) => a.id !== id);
  }

  function handleFilesSelected(items: InspectedItem[]) {
    void loadPdfFiles(items.map((i) => i.file));
  }

  function removeFile(index: number) {
    const updated = pdfFiles.filter((_, i) => i !== index);
    pdfFiles = updated;
    if (updated.length === 0) {
      pdfPreview = null;
      pageItems = [];
      annotations = [];
    } else if (index === 0) {
      void inspectPrimaryPdf(updated[0]);
    }
  }

  const batches = $derived(computePageBatches(pdfPreview?.totalPages ?? 0, PDF_PAGE_BATCH_SIZE));
  const cliCommand = $derived(
    buildPdfCliCommand({
      tab: activeTab,
      fileName: pdfFiles[0]?.name ?? 'document.pdf',
      targetMb,
      dpi,
      quality,
      grayscale,
      stripMetadata,
      pageRange,
      rotationDegrees,
      redactTerms,
      annotations,
      watermarkText
    })
  );

  async function copyCliCommand() {
    try {
      await navigator.clipboard.writeText(cliCommand);
      copiedCmd = true;
      setTimeout(() => (copiedCmd = false), 1800);
    } catch {
      statusNotice = 'Clipboard unavailable; copy the command below manually.';
    }
  }

  function addToBatch() {
    for (const file of pdfFiles) {
      batchQueue.enqueue([
        {
          fileName: file.name,
          sizeBytes: file.size,
          studioId: 'pdf',
          action: `PDF ${activeTab.toUpperCase()}${activeTab === 'compress' && targetMb > 0 ? ` <${targetMb}MB` : ''}${activeTab === 'compress' && dpi > 0 ? ` ${dpi}DPI` : ''}`
        }
      ]);
    }
    statusNotice = `Enqueued ${pdfFiles.length} PDF job(s) into Activity Queue.`;
  }
</script>

<div class="pdf-studio">
  <div class="pdf-tabs" role="tablist" aria-label="PDF Studio Operations">
    {#each [
      { id: 'compress', label: 'Compress & DPI' },
      { id: 'convert', label: 'Convert Document' },
      { id: 'scanner', label: 'Document Scanner' },
      { id: 'restore', label: 'Restore Scan' },
      { id: 'reorder', label: 'Reorder Pages' },
      { id: 'merge', label: 'Merge' },
      { id: 'split', label: 'Split' },
      { id: 'rotate', label: 'Rotate' },
      { id: 'redact', label: 'True Redact' },
      { id: 'annotate', label: 'Annotations' },
      { id: 'protect', label: 'Protect' }
    ] as tab}
      <button
        type="button"
        class="pdf-tab"
        class:active={activeTab === tab.id}
        role="tab"
        aria-selected={activeTab === tab.id}
        onclick={() => (activeTab = tab.id as PdfStudioTab)}
      >
        {tab.label}
      </button>
    {/each}
  </div>

  {#if activeTab === 'restore'}
    <RestoreWorkbench />
  {:else if activeTab === 'scanner'}
    <DocumentScannerPanel {initialFiles} />
  {:else if activeTab === 'convert'}
    <DocumentConvertPanel {initialFiles} />
  {:else}
  <div class="pdf-body-grid">
    <!-- Left: File Queue & Real Worker Telemetry -->
    <div class="pdf-col">
      <div class="files-header">
        <span class="col-title">Loaded PDF Documents ({pdfFiles.length})</span>
        {#if pdfFiles.length > 0}
          <button
            type="button"
            class="link-btn danger"
            onclick={() => {
              pdfFiles = [];
              pdfPreview = null;
              pageItems = [];
              annotations = [];
            }}
          >
            Clear All
          </button>
        {/if}
      </div>

      {#if pdfFiles.length === 0}
        <FileDropZone onFilesInspected={handleFilesSelected} />
      {:else}
        <div class="file-list">
          {#each pdfFiles as file, i}
            <div class="pdf-file-item">
              <UiIcon name="file" size={18} color="var(--ff-primary)" />
              <div class="item-text">
                <span class="item-name">{file.name}</span>
                <span class="item-size">{formatBytes(file.size)}</span>
              </div>
              <button type="button" class="del-btn" aria-label="Remove PDF file" onclick={() => removeFile(i)}>
                <UiIcon name="x" size={14} color="var(--ff-text-muted)" />
              </button>
            </div>
          {/each}
        </div>

        {#if isInspecting}
          <div class="card compact">Inspecting PDF structure in Web Worker...</div>
        {:else if inspectionError}
          <div class="card compact warn">{inspectionError}</div>
        {:else if pdfPreview}
          <div class="card compact">
            <div class="meta-grid">
              <div><small>Version</small><strong>PDF {pdfPreview.pdfVersion}</strong></div>
              <div><small>Pages</small><strong>{pdfPreview.totalPages}</strong></div>
              <div><small>Images</small><strong>{pdfPreview.imageCount}</strong></div>
              <div><small>Flags</small><strong>{pdfPreview.isEncrypted ? 'Encrypted' : pdfPreview.isLinearized ? 'Linearized' : 'Standard'}</strong></div>
            </div>
          </div>
        {/if}

        <div class="add-more-box">
          <FileDropZone onFilesInspected={handleFilesSelected} />
        </div>
      {/if}
    </div>

    <!-- Right: Operation Controls -->
    <div class="pdf-col">
      <div class="card">
        {#if activeTab === 'compress'}
          <h3 class="card-title">Target Size &amp; DPI Downsampling</h3>
          <div class="input-group">
            <span class="input-label">Target Size Budget</span>
            <div class="chip-row">
              {#each [
                { v: 0, l: 'No Cap' },
                { v: 1, l: '< 1 MB' },
                { v: 2, l: '< 2 MB' },
                { v: 5, l: '< 5 MB' },
                { v: 10, l: '< 10 MB' }
              ] as opt}
                <button type="button" class="chip" class:active={targetMb === opt.v} onclick={() => (targetMb = opt.v)}>
                  {opt.l}
                </button>
              {/each}
            </div>
          </div>
          <div class="input-group">
            <span class="input-label">Image Resolution / DPI</span>
            <div class="chip-row">
              {#each [
                { v: 0, l: 'Original' },
                { v: 72, l: '72 DPI' },
                { v: 150, l: '150 DPI' },
                { v: 300, l: '300 DPI' }
              ] as opt}
                <button type="button" class="chip" class:active={dpi === opt.v} onclick={() => (dpi = opt.v)}>
                  {opt.l}
                </button>
              {/each}
            </div>
          </div>
          <div class="input-group">
            <div class="row-between">
              <label for="pdf-quality" class="input-label">Image Quality</label>
              <span class="val-pill">{quality}%</span>
            </div>
            <input id="pdf-quality" type="range" min="30" max="95" bind:value={quality} class="slider" />
          </div>
          <label class="toggle-row">
            <input type="checkbox" bind:checked={grayscale} />
            <span>Convert embedded images to Grayscale (B&amp;W)</span>
          </label>
          <label class="toggle-row">
            <input type="checkbox" bind:checked={stripMetadata} />
            <span>Strip Creator, Producer &amp; author metadata</span>
          </label>
        {:else if activeTab === 'reorder'}
          <div class="row-between">
            <h3 class="card-title">Drag-and-Drop Page Reordering</h3>
            <span class="val-pill">Batch {activeBatchIndex + 1}/{Math.max(1, batches.length)}</span>
          </div>
          {#if batches.length > 1}
            <div class="chip-row" aria-label="Lazy 20-page streaming batches">
              {#each batches.slice(0, 12) as batch}
                <button
                  type="button"
                  class="chip"
                  class:active={activeBatchIndex === batch.index}
                  onclick={() => selectBatch(batch.index)}
                >
                  {batch.rangeSpec}
                </button>
              {/each}
            </div>
          {/if}
          {#if pageItems.length === 0}
            <p class="tab-desc">Load a PDF to view page thumbnails and drag to reorder or exclude pages.</p>
          {:else}
            <div class="thumb-grid">
              {#each pageItems as page, idx (page.pageNumber)}
                <div
                  class="thumb-card"
                  class:excluded={!page.included}
                  draggable="true"
                  role="listitem"
                  ondragstart={() => (dragFromIdx = idx)}
                  ondragover={(e) => e.preventDefault()}
                  ondrop={() => {
                    if (dragFromIdx !== null && dragFromIdx !== idx) {
                      movePage(dragFromIdx, idx);
                    }
                    dragFromIdx = null;
                  }}
                >
                  <div class="row-between">
                    <strong>P{page.pageNumber}</strong>
                    <button type="button" class="link-btn" onclick={() => togglePageIncluded(idx)}>
                      {page.included ? 'Keep' : 'Skip'}
                    </button>
                  </div>
                  <p class="thumb-snippet">{page.previewText}</p>
                  <div class="thumb-actions">
                    <button type="button" class="mini-btn" disabled={idx === 0} onclick={() => movePage(idx, idx - 1)}>&larr;</button>
                    <button type="button" class="mini-btn" disabled={idx === pageItems.length - 1} onclick={() => movePage(idx, idx + 1)}>&rarr;</button>
                  </div>
                </div>
              {/each}
            </div>
            <p class="tab-desc">Active range: <code>{pageRange || '(none)'}</code></p>
          {/if}
        {:else if activeTab === 'merge'}
          <h3 class="card-title">Merge Documents Sequence</h3>
          <p class="tab-desc">Concatenates all loaded PDFs in order while preserving page trees and bookmarks.</p>
        {:else if activeTab === 'split'}
          <h3 class="card-title">Page Range Extraction</h3>
          <div class="input-group">
            <label for="page-range-input" class="input-label">Page Range Expression</label>
            <input id="page-range-input" type="text" bind:value={pageRange} placeholder="1-3, 5, 8-12" class="ff-input" />
          </div>
        {:else if activeTab === 'rotate'}
          <h3 class="card-title">Page Orientation Adjustment</h3>
          <div class="chip-row">
            {#each [90, 180, 270] as deg}
              <button type="button" class="chip" class:active={rotationDegrees === deg} onclick={() => (rotationDegrees = deg)}>
                {deg}&deg; CW
              </button>
            {/each}
          </div>
        {:else if activeTab === 'redact'}
          <h3 class="card-title">True Content Redaction</h3>
          <p class="tab-desc">
            Replaces matching literals inside PDF content streams (<code>Tj</code>/<code>TJ</code>) and Info metadata via the native Rust engine — never merely paints black boxes over live text.
          </p>
          <div class="input-group">
            <label for="redact-terms" class="input-label">Sensitive Terms (comma or newline separated)</label>
            <textarea
              id="redact-terms"
              rows="4"
              class="ff-input"
              bind:value={redactTerms}
              placeholder="123-45-6789&#10;Confidential Client"
            ></textarea>
          </div>
        {:else if activeTab === 'annotate'}
          <h3 class="card-title">Vector Annotations</h3>
          <div class="ann-form">
            <input type="number" min="1" bind:value={newAnnPage} class="ff-input narrow" aria-label="Page number" />
            <select bind:value={newAnnKind} class="ff-select" aria-label="Annotation subtype">
              <option value="Highlight">Highlight</option>
              <option value="Note">Note</option>
              <option value="Square">Square</option>
              <option value="Stamp">Stamp</option>
            </select>
            <input type="text" bind:value={newAnnLabel} placeholder="Label / comment..." class="ff-input flex1" />
            <button type="button" class="chip active" onclick={addAnnotation}>+ Add</button>
          </div>
          {#if annotations.length > 0}
            <div class="ann-list">
              {#each annotations as ann (ann.id)}
                <div class="ann-row">
                  <span><strong>P{ann.page}</strong> &bull; {ann.kind} — {ann.label}</span>
                  <button type="button" class="link-btn danger" onclick={() => removeAnnotation(ann.id)}>Remove</button>
                </div>
              {/each}
            </div>
          {/if}
        {:else if activeTab === 'protect'}
          <h3 class="card-title">Password Encryption &amp; Watermark</h3>
          <div class="input-group">
            <label for="pdf-password" class="input-label">Owner / Open Password</label>
            <input id="pdf-password" type="password" bind:value={password} placeholder="Passphrase (used locally)" class="ff-input" />
          </div>
          <div class="input-group">
            <label for="pdf-watermark" class="input-label">Diagonal Watermark Text</label>
            <input id="pdf-watermark" type="text" bind:value={watermarkText} class="ff-input" />
          </div>
        {/if}

        <div class="cli-section">
          <div class="row-between">
            <span class="input-label">Native Rust CLI Execution</span>
            <button type="button" class="link-btn" onclick={copyCliCommand}>
              {copiedCmd ? 'Copied!' : 'Copy CLI Command'}
            </button>
          </div>
          <code class="cli-box">{cliCommand}</code>
        </div>

        <div class="pdf-actions-row">
          <button type="button" class="process-pdf-btn" disabled={pdfFiles.length === 0} onclick={addToBatch}>
            <UiIcon name="sparkles" size={16} />
            <span>Queue {activeTab.toUpperCase()} Job</span>
          </button>
        </div>

        {#if statusNotice}
          <div class="status-note" role="status">{statusNotice}</div>
        {/if}
      </div>
    </div>
  </div>
  {/if}
</div>

<style>
  .pdf-studio {
    display: flex;
    flex-direction: column;
    gap: 16px;
    width: 100%;
  }

  .pdf-tabs {
    display: flex;
    gap: 6px;
    padding: 6px;
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    overflow-x: auto;
  }

  .pdf-tab {
    padding: 7px 13px;
    border-radius: var(--ff-radius-md);
    font-size: 0.78rem;
    font-weight: 600;
    color: var(--ff-text-secondary);
    white-space: nowrap;
    background: transparent;
    border: none;
    cursor: pointer;
  }

  .pdf-tab.active {
    background: var(--ff-surface-card);
    color: var(--ff-primary);
    box-shadow: 0 0 10px var(--ff-primary-glow);
  }

  .pdf-body-grid {
    display: grid;
    grid-template-columns: minmax(280px, 380px) minmax(0, 1fr);
    gap: 18px;
    align-items: start;
  }

  @media (max-width: 900px) {
    .pdf-body-grid {
      grid-template-columns: 1fr;
    }
  }

  .pdf-col {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .files-header,
  .row-between {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }

  .col-title,
  .input-label {
    font-size: 0.82rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .link-btn {
    border: none;
    background: transparent;
    color: var(--ff-primary);
    font-size: 0.74rem;
    font-weight: 600;
    cursor: pointer;
    padding: 0;
  }

  .link-btn.danger {
    color: var(--ff-danger);
  }

  .file-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .pdf-file-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
  }

  .item-text {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .item-name {
    font-size: 0.82rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .item-size {
    font-size: 0.7rem;
    color: var(--ff-text-muted);
  }

  .del-btn {
    background: transparent;
    border: none;
    cursor: pointer;
  }

  .card {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .card.compact {
    padding: 12px 14px;
    font-size: 0.78rem;
  }

  .card.warn {
    border-color: var(--ff-warning);
    color: var(--ff-warning);
  }

  .meta-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .meta-grid div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .meta-grid small {
    font-size: 0.68rem;
    color: var(--ff-text-muted);
  }

  .card-title {
    margin: 0;
    font-size: 0.96rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .tab-desc {
    margin: 0;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
    line-height: 1.45;
  }

  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip {
    padding: 6px 10px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    font-size: 0.76rem;
    font-weight: 600;
    cursor: pointer;
  }

  .chip.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
    background: color-mix(in srgb, var(--ff-primary) 12%, transparent);
  }

  .val-pill {
    font-size: 0.72rem;
    font-weight: 700;
    color: var(--ff-primary);
  }

  .slider {
    width: 100%;
    accent-color: var(--ff-primary);
  }

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
  }

  .thumb-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 8px;
    max-height: 300px;
    overflow-y: auto;
  }

  .thumb-card {
    padding: 8px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    display: flex;
    flex-direction: column;
    gap: 6px;
    cursor: grab;
    font-size: 0.72rem;
  }

  .thumb-card.excluded {
    opacity: 0.48;
  }

  .thumb-snippet {
    margin: 0;
    color: var(--ff-text-muted);
    font-size: 0.68rem;
    line-height: 1.3;
    min-height: 2.6em;
    overflow: hidden;
  }

  .thumb-actions {
    display: flex;
    justify-content: space-between;
  }

  .mini-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-primary);
    border-radius: 4px;
    padding: 1px 8px;
    cursor: pointer;
  }

  .input-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .ff-input,
  .ff-select {
    padding: 7px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-primary);
    font-size: 0.82rem;
  }

  .ann-form {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }

  .ff-input.narrow {
    width: 68px;
  }

  .ff-input.flex1 {
    flex: 1;
    min-width: 120px;
  }

  .ann-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .ann-row {
    display: flex;
    justify-content: space-between;
    font-size: 0.76rem;
    padding: 6px 8px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
  }

  .cli-section {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 6px;
    border-top: 1px solid var(--ff-border);
  }

  .cli-box {
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    color: var(--ff-primary);
    font-size: 0.74rem;
    word-break: break-all;
  }

  .pdf-actions-row {
    display: flex;
    gap: 10px;
  }

  .process-pdf-btn {
    flex: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 10px 14px;
    border-radius: var(--ff-radius-md);
    border: none;
    background: var(--ff-primary);
    color: #020617;
    font-weight: 700;
    font-size: 0.84rem;
    cursor: pointer;
  }

  .process-pdf-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .status-note {
    font-size: 0.78rem;
    color: var(--ff-success);
  }
</style>
