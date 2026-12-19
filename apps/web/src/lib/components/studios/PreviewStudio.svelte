<!--
  @file PreviewStudio.svelte
  Universal Offline Preview & Reader Studio (`15.2.3`):
  - Full-document PDF preview via WASM Worker (`extractPdfPreview`) + native browser iframe toggle
  - Continuous scrollable EPUB reader (`extractEpubChapters`) with Dark/Sepia/Light & font controls
  - Zoomable image viewer, HTML5 audio/video playback, full-text markup viewer with sandboxed HTML mode
  - Explicit Browse/Select File prompt (never errors on missing file) + Focus Mode toggle
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { FileFusionWorkerClient, type WasmPdfPreviewPayload } from '@filefusion/wasm';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import {
    classifyPreviewKind,
    computeTextStats,
    extractEpubChapters,
    sanitizePreviewHtml,
    type EpubChapter,
    type PreviewKind
  } from './preview_ops';

  interface Props {
    initialFile?: File | null;
    onClose?: () => void;
  }

  let { initialFile = null, onClose }: Props = $props();

  const workerClient = new FileFusionWorkerClient();

  let activeFile = $state<File | null>(null);
  let objectUrl = $state<string | null>(null);
  let previewKind = $state<PreviewKind>('unknown');
  let kindLabel = $state<string>('');
  let isLoading = $state<boolean>(false);
  let errorMessage = $state<string | null>(null);

  // Reader chrome
  let focusMode = $state<boolean>(false);
  let readerTheme = $state<'dark' | 'sepia' | 'light'>('dark');
  let fontSizePx = $state<number>(15);
  let searchQuery = $state<string>('');

  // PDF state
  let pdfPayload = $state<WasmPdfPreviewPayload | null>(null);
  let pdfViewMode = $state<'native' | 'text'>('native');

  // EPUB state
  let epubChapters = $state<EpubChapter[]>([]);

  // Text / Markup state
  let textContent = $state<string>('');
  let markupViewMode = $state<'source' | 'rendered'>('source');

  // Image state
  let imageZoom = $state<number>(100);

  $effect(() => {
    if (initialFile && initialFile !== activeFile) {
      void loadPreviewFile(initialFile);
    }
  });

  onDestroy(() => {
    if (objectUrl) URL.revokeObjectURL(objectUrl);
    workerClient.terminate();
  });

  async function loadPreviewFile(file: File) {
    if (objectUrl) URL.revokeObjectURL(objectUrl);
    activeFile = file;
    objectUrl = URL.createObjectURL(file);
    errorMessage = null;
    pdfPayload = null;
    epubChapters = [];
    textContent = '';
    searchQuery = '';
    imageZoom = 100;
    isLoading = true;

    const classification = classifyPreviewKind(file.name, file.type);
    previewKind = classification.kind;
    kindLabel = classification.label;

    try {
      if (classification.kind === 'pdf') {
        const buffer = await file.arrayBuffer();
        pdfPayload = await workerClient.extractPdfPreview(buffer, file.name);
      } else if (classification.kind === 'epub') {
        const buffer = await file.arrayBuffer();
        epubChapters = await extractEpubChapters(buffer);
      } else if (classification.kind === 'markup') {
        textContent = await file.text();
      }
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
    } finally {
      isLoading = false;
    }
  }

  function handleSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      void loadPreviewFile(items[0].file);
    }
  }

  const textStats = $derived(computeTextStats(textContent));
  const filteredPdfPages = $derived.by(() => {
    if (!pdfPayload) return [];
    const q = searchQuery.trim().toLowerCase();
    if (!q) return pdfPayload.pages;
    return pdfPayload.pages.filter((p) => p.text.toLowerCase().includes(q));
  });
  const isRenderableMarkup = $derived(
    activeFile ? /\.(html|htm)$/i.test(activeFile.name) : false
  );
  const safeRenderedHtml = $derived(
    isRenderableMarkup ? sanitizePreviewHtml(textContent) : ''
  );
</script>

<div class="preview-studio" class:focus={focusMode}>
  <header class="preview-toolbar">
    <div class="tb-left">
      {#if onClose}
        <button type="button" class="tb-btn" onclick={onClose}>
          <UiIcon name="chevron-left" size={16} />
          <span>Back</span>
        </button>
      {/if}
      <div class="tb-title-group">
        <strong class="tb-title">{activeFile ? activeFile.name : 'Universal Preview & Reader'}</strong>
        <span class="tb-sub">
          {#if activeFile}
            {kindLabel} &bull; {formatBytes(activeFile.size)}
          {:else}
            Select any PDF, EPUB, Image, Audio, Video, or Markup file to inspect offline
          {/if}
        </span>
      </div>
    </div>

    <div class="tb-right">
      {#if previewKind === 'epub' || (previewKind === 'pdf' && pdfViewMode === 'text') || previewKind === 'markup'}
        <button type="button" class="tb-btn" onclick={() => (fontSizePx = Math.max(12, fontSizePx - 1))}>A-</button>
        <span class="tb-metric">{fontSizePx}px</span>
        <button type="button" class="tb-btn" onclick={() => (fontSizePx = Math.min(24, fontSizePx + 1))}>A+</button>
        <div class="theme-dots" role="group" aria-label="Reader theme">
          <button
            type="button"
            class="dot dark"
            class:active={readerTheme === 'dark'}
            title="Dark Reader"
            onclick={() => (readerTheme = 'dark')}
          ></button>
          <button
            type="button"
            class="dot sepia"
            class:active={readerTheme === 'sepia'}
            title="Sepia Reader"
            onclick={() => (readerTheme = 'sepia')}
          ></button>
          <button
            type="button"
            class="dot light"
            class:active={readerTheme === 'light'}
            title="Light Reader"
            onclick={() => (readerTheme = 'light')}
          ></button>
        </div>
      {/if}

      {#if activeFile}
        <button type="button" class="tb-btn" onclick={() => (focusMode = !focusMode)}>
          {focusMode ? 'Exit Focus' : 'Focus Mode'}
        </button>
        <button
          type="button"
          class="tb-btn"
          onclick={() => {
            if (objectUrl) URL.revokeObjectURL(objectUrl);
            objectUrl = null;
            activeFile = null;
            pdfPayload = null;
            epubChapters = [];
            textContent = '';
          }}
        >
          Open Another
        </button>
      {/if}
    </div>
  </header>

  {#if !activeFile}
    <div class="empty-picker">
      <FileDropZone onFilesInspected={handleSelected} />
      <p class="picker-hint">
        Supports PDF (native + extracted text search), EPUB (continuous scrollable chapters), Images (zoom), Audio/Video playback, and full Markup/Text files.
      </p>
    </div>
  {:else if isLoading}
    <div class="status-panel">Decoding document locally inside Web Worker...</div>
  {:else if errorMessage}
    <div class="error-panel" role="alert">
      <UiIcon name="alert" size={18} color="var(--ff-danger)" />
      <span>{errorMessage}</span>
    </div>
  {:else if previewKind === 'pdf'}
    <div class="sub-bar">
      <div class="mode-switch">
        <button
          type="button"
          class="chip"
          class:active={pdfViewMode === 'native'}
          onclick={() => (pdfViewMode = 'native')}
        >
          Native PDF View
        </button>
        <button
          type="button"
          class="chip"
          class:active={pdfViewMode === 'text'}
          onclick={() => (pdfViewMode = 'text')}
        >
          Extracted Text ({pdfPayload?.pages.length ?? 0} / {pdfPayload?.totalPages ?? 0} pages)
        </button>
      </div>
      {#if pdfPayload}
        <span class="meta-inline">
          PDF {pdfPayload.pdfVersion} &bull; {pdfPayload.totalPages} pages &bull; {pdfPayload.imageCount} images
          {pdfPayload.isLinearized ? ' • Linearized' : ''}
          {pdfPayload.isEncrypted ? ' • Encrypted' : ''}
        </span>
      {/if}
      {#if pdfViewMode === 'text'}
        <input
          type="search"
          class="search-input"
          placeholder="Filter extracted pages..."
          bind:value={searchQuery}
        />
      {/if}
    </div>

    {#if pdfViewMode === 'native' && objectUrl}
      <iframe src={objectUrl} title={`PDF preview of ${activeFile.name}`} class="native-frame"></iframe>
    {:else}
      <div class={`reader-scroll ${readerTheme}`} style:font-size={`${fontSizePx}px`}>
        {#if filteredPdfPages.length === 0}
          <p class="muted-empty">No readable text pages extracted (scanned image PDF or empty filter).</p>
        {:else}
          {#each filteredPdfPages as page (page.pageNumber)}
            <article class="doc-page">
              <div class="page-marker">Page {page.pageNumber}</div>
              <pre class="page-text">{page.text}</pre>
            </article>
          {/each}
        {/if}
      </div>
    {/if}
  {:else if previewKind === 'epub'}
    <div class="sub-bar">
      <span class="meta-inline">Continuous Reader &bull; {epubChapters.length} chapter(s) decoded</span>
    </div>
    <div class={`reader-scroll ${readerTheme}`} style:font-size={`${fontSizePx}px`}>
      {#if epubChapters.length === 0}
        <p class="muted-empty">No readable XHTML chapters detected inside this EPUB package.</p>
      {:else}
        {#each epubChapters as chapter (chapter.id)}
          <article class="doc-page epub-chapter">
            <h2 class="chapter-title">{chapter.title}</h2>
            <div class="chapter-body">{chapter.text}</div>
          </article>
        {/each}
      {/if}
    </div>
  {:else if previewKind === 'image' && objectUrl}
    <div class="sub-bar">
      <span class="meta-inline">Zoom: {imageZoom}%</span>
      <div class="mode-switch">
        <button type="button" class="chip" onclick={() => (imageZoom = 50)}>50%</button>
        <button type="button" class="chip" onclick={() => (imageZoom = 100)}>Fit (100%)</button>
        <button type="button" class="chip" onclick={() => (imageZoom = 150)}>150%</button>
        <button type="button" class="chip" onclick={() => (imageZoom = 200)}>200%</button>
      </div>
    </div>
    <div class="image-stage">
      <img
        src={objectUrl}
        alt={`Preview of ${activeFile.name}`}
        style:width={imageZoom === 100 ? 'auto' : `${imageZoom}%`}
        style:max-width={imageZoom === 100 ? '100%' : 'none'}
      />
    </div>
  {:else if previewKind === 'video' && objectUrl}
    <div class="media-stage">
      <!-- svelte-ignore a11y_media_has_caption -->
      <video src={objectUrl} controls class="media-el"></video>
    </div>
  {:else if previewKind === 'audio' && objectUrl}
    <div class="media-stage">
      <audio src={objectUrl} controls class="audio-el"></audio>
    </div>
  {:else if previewKind === 'markup'}
    <div class="sub-bar">
      <span class="meta-inline">{textStats.lines} lines &bull; {textStats.words} words &bull; {textStats.chars} chars</span>
      {#if isRenderableMarkup}
        <div class="mode-switch">
          <button
            type="button"
            class="chip"
            class:active={markupViewMode === 'source'}
            onclick={() => (markupViewMode = 'source')}
          >
            Source
          </button>
          <button
            type="button"
            class="chip"
            class:active={markupViewMode === 'rendered'}
            onclick={() => (markupViewMode = 'rendered')}
          >
            Sandboxed Render
          </button>
        </div>
      {/if}
    </div>
    {#if isRenderableMarkup && markupViewMode === 'rendered'}
      <iframe
        title={`Sandboxed HTML preview of ${activeFile.name}`}
        sandbox=""
        srcdoc={safeRenderedHtml}
        class="native-frame light-bg"
      ></iframe>
    {:else}
      <div class={`reader-scroll ${readerTheme}`} style:font-size={`${fontSizePx}px`}>
        <pre class="page-text">{textContent}</pre>
      </div>
    {/if}
  {:else}
    <div class="status-panel">
      No native inline renderer for <strong>{activeFile.name}</strong> ({kindLabel}). Open it in Archive &amp; Repair Studio for hex header diagnosis.
    </div>
  {/if}
</div>

<style>
  .preview-studio {
    display: flex;
    flex-direction: column;
    gap: 12px;
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    padding: 14px;
    min-height: 520px;
  }

  .preview-studio.focus {
    position: fixed;
    inset: 12px;
    z-index: 60;
    min-height: 0;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.55);
  }

  .preview-toolbar,
  .sub-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .sub-bar {
    padding: 6px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
  }

  .tb-left,
  .tb-right,
  .mode-switch,
  .theme-dots {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .tb-title-group {
    display: flex;
    flex-direction: column;
  }

  .tb-title {
    font-size: 0.94rem;
    color: var(--ff-text-primary);
  }

  .tb-sub,
  .meta-inline,
  .tb-metric {
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .tb-btn,
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
    border-radius: var(--ff-radius-sm);
    padding: 5px 10px;
    font-size: 0.78rem;
    font-weight: 600;
    cursor: pointer;
  }

  .chip.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
  }

  .dot {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: 2px solid var(--ff-border);
    cursor: pointer;
  }

  .dot.active {
    border-color: var(--ff-primary);
  }

  .dot.dark {
    background: #0f172a;
  }
  .dot.sepia {
    background: #f4ecd8;
  }
  .dot.light {
    background: #ffffff;
  }

  .search-input {
    padding: 5px 9px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-primary);
    font-size: 0.78rem;
  }

  .empty-picker {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px 0;
  }

  .picker-hint {
    margin: 0;
    font-size: 0.8rem;
    color: var(--ff-text-muted);
    text-align: center;
  }

  .native-frame {
    width: 100%;
    flex: 1;
    min-height: 460px;
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-sm);
  }

  .native-frame.light-bg {
    background: #ffffff;
  }

  .reader-scroll {
    flex: 1;
    max-height: 620px;
    overflow-y: auto;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    padding: 20px 24px;
    line-height: 1.65;
  }

  .preview-studio.focus .reader-scroll {
    max-height: none;
  }

  .reader-scroll.dark {
    background: #0b0f19;
    color: #e2e8f0;
  }

  .reader-scroll.sepia {
    background: #f6efe0;
    color: #3a2e1f;
  }

  .reader-scroll.light {
    background: #ffffff;
    color: #0f172a;
  }

  .doc-page {
    max-width: 78ch;
    margin: 0 auto 24px auto;
    padding-bottom: 18px;
    border-bottom: 1px solid rgba(148, 163, 184, 0.25);
  }

  .page-marker {
    font-size: 0.72rem;
    font-weight: 700;
    text-transform: uppercase;
    opacity: 0.65;
    margin-bottom: 8px;
  }

  .page-text {
    margin: 0;
    white-space: pre-wrap;
    word-break: break-word;
    font-family: inherit;
  }

  .chapter-title {
    margin: 0 0 10px 0;
    font-size: 1.25em;
  }

  .chapter-body {
    white-space: pre-wrap;
  }

  .image-stage,
  .media-stage {
    flex: 1;
    overflow: auto;
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 360px;
    padding: 16px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
  }

  .media-el {
    width: 100%;
    max-height: 460px;
  }

  .audio-el {
    width: min(100%, 560px);
  }

  .status-panel,
  .error-panel {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 18px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    font-size: 0.86rem;
  }

  .error-panel {
    color: var(--ff-danger);
    border: 1px solid var(--ff-danger);
  }

  .muted-empty {
    margin: 0;
    opacity: 0.7;
  }
</style>
