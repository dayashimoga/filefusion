<!--
  @file PreviewStudio.svelte
  Universal Offline Document Reader & Preview Studio (`20.2.1`):
  - PDF: native iframe + extracted text view w/ page thumbnail sidebar, zoom (60-180%), & Ctrl+F search
  - EPUB: chapter TOC sidebar, continuous reader, Dark/Sepia/Light themes & font scaling
  - Word (`DOCX` / `ODT`): formatted headings, paragraphs & tables extracted in-browser
  - Markdown / Notes (`.md`, `.txt`, `.rtf`): split-view rendered + quick-edit notes mode w/ download
  - Images (zoom), Audio & Video playback, Focus Mode, explicit Browse/Select File prompt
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
    extractWordDocument,
    renderMarkdownSafeHtml,
    sanitizePreviewHtml,
    stripRtfToText,
    type EpubChapter,
    type PreviewKind,
    type WordBlock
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
  let extension = $state<string>('');
  let isLoading = $state<boolean>(false);
  let errorMessage = $state<string | null>(null);

  // Reader chrome
  let focusMode = $state<boolean>(false);
  let readerTheme = $state<'dark' | 'sepia' | 'light'>('dark');
  let fontSizePx = $state<number>(15);
  let searchQuery = $state<string>('');
  let searchInputEl = $state<HTMLInputElement | null>(null);

  // PDF state
  let pdfPayload = $state<WasmPdfPreviewPayload | null>(null);
  let pdfViewMode = $state<'native' | 'text'>('native');
  let pdfZoomPct = $state<number>(100);
  let activePdfPage = $state<number>(1);

  // EPUB state
  let epubChapters = $state<EpubChapter[]>([]);
  let activeChapterId = $state<string>('');

  // Word DOCX/ODT state
  let wordBlocks = $state<WordBlock[]>([]);

  // Text / Markdown / Notes state
  let textContent = $state<string>('');
  let markupViewMode = $state<'split' | 'source' | 'rendered'>('split');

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
    wordBlocks = [];
    textContent = '';
    searchQuery = '';
    imageZoom = 100;
    pdfZoomPct = 100;
    activePdfPage = 1;
    activeChapterId = '';
    isLoading = true;

    const classification = classifyPreviewKind(file.name, file.type);
    previewKind = classification.kind;
    kindLabel = classification.label;
    extension = classification.extension;

    try {
      if (classification.kind === 'pdf') {
        const buffer = await file.arrayBuffer();
        pdfPayload = await workerClient.extractPdfPreview(buffer, file.name);
      } else if (classification.kind === 'epub') {
        const buffer = await file.arrayBuffer();
        epubChapters = await extractEpubChapters(buffer);
        activeChapterId = epubChapters[0]?.id ?? '';
      } else if (classification.kind === 'word') {
        const buffer = await file.arrayBuffer();
        wordBlocks = await extractWordDocument(buffer, classification.extension);
      } else if (classification.kind === 'markup') {
        const raw = await file.text();
        textContent = classification.extension === 'rtf' ? stripRtfToText(raw) : raw;
        markupViewMode = isMarkdownFile(file.name) ? 'split' : 'source';
      }
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
    } finally {
      isLoading = false;
    }
  }

  function isMarkdownFile(name: string): boolean {
    return /\.(md|markdown|txt|rtf)$/i.test(name);
  }

  function handleSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      void loadPreviewFile(items[0].file);
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (previewKind === 'pdf' && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault();
      pdfViewMode = 'text';
      queueMicrotask(() => searchInputEl?.focus());
    }
  }

  function jumpToPdfPage(pageNum: number) {
    activePdfPage = pageNum;
    const el = document.getElementById(`ff-pdf-page-${pageNum}`);
    el?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  function jumpToChapter(id: string) {
    activeChapterId = id;
    const el = document.getElementById(`ff-epub-${id}`);
    el?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  function downloadEditedNote() {
    if (!activeFile) return;
    const blob = new Blob([textContent], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = activeFile.name.endsWith('.rtf') ? activeFile.name.replace(/\.rtf$/i, '_notes.txt') : activeFile.name;
    a.click();
    URL.revokeObjectURL(url);
  }

  const textStats = $derived(computeTextStats(textContent));
  const filteredPdfPages = $derived.by(() => {
    if (!pdfPayload) return [];
    const q = searchQuery.trim().toLowerCase();
    if (!q) return pdfPayload.pages;
    return pdfPayload.pages.filter((p) => p.text.toLowerCase().includes(q));
  });
  const isHtmlMarkup = $derived(activeFile ? /\.(html|htm)$/i.test(activeFile.name) : false);
  const isNotesMarkup = $derived(activeFile ? isMarkdownFile(activeFile.name) : false);
  const safeRenderedHtml = $derived(
    isHtmlMarkup ? sanitizePreviewHtml(textContent) : isNotesMarkup ? renderMarkdownSafeHtml(textContent) : ''
  );
</script>

<svelte:window onkeydown={handleWindowKeydown} />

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
        <strong class="tb-title">{activeFile ? activeFile.name : 'Document Reader & Preview'}</strong>
        <span class="tb-sub">
          {#if activeFile}
            {kindLabel} &bull; {formatBytes(activeFile.size)}
          {:else}
            Open PDF, EPUB, Word (DOCX/ODT), Markdown/Notes (MD/TXT/RTF), Images, Audio, or Video offline
          {/if}
        </span>
      </div>
    </div>

    <div class="tb-right">
      {#if previewKind === 'epub' || previewKind === 'word' || (previewKind === 'pdf' && pdfViewMode === 'text') || previewKind === 'markup'}
        <button type="button" class="tb-btn" onclick={() => (fontSizePx = Math.max(12, fontSizePx - 1))}>A-</button>
        <span class="tb-metric">{fontSizePx}px</span>
        <button type="button" class="tb-btn" onclick={() => (fontSizePx = Math.min(24, fontSizePx + 1))}>A+</button>
        <div class="theme-dots" role="group" aria-label="Reader theme">
          <button type="button" class="dot dark" class:active={readerTheme === 'dark'} title="Dark Reader" onclick={() => (readerTheme = 'dark')}></button>
          <button type="button" class="dot sepia" class:active={readerTheme === 'sepia'} title="Sepia Reader" onclick={() => (readerTheme = 'sepia')}></button>
          <button type="button" class="dot light" class:active={readerTheme === 'light'} title="Light Reader" onclick={() => (readerTheme = 'light')}></button>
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
            wordBlocks = [];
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
        Supports PDF (page thumbnails + zoom + Ctrl+F), EPUB (chapter TOC + themes), Word DOCX/ODT (headings &amp; tables), Markdown/Notes (split-view quick edit), Images, and Media.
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
        <button type="button" class="chip" class:active={pdfViewMode === 'native'} onclick={() => (pdfViewMode = 'native')}>
          Native PDF View
        </button>
        <button type="button" class="chip" class:active={pdfViewMode === 'text'} onclick={() => (pdfViewMode = 'text')}>
          Extracted Text &amp; Thumbs ({pdfPayload?.pages.length ?? 0}/{pdfPayload?.totalPages ?? 0})
        </button>
      </div>
      {#if pdfViewMode === 'text'}
        <div class="mode-switch">
          <button type="button" class="chip" onclick={() => (pdfZoomPct = Math.max(60, pdfZoomPct - 15))}>-</button>
          <span class="meta-inline">{pdfZoomPct}%</span>
          <button type="button" class="chip" onclick={() => (pdfZoomPct = Math.min(180, pdfZoomPct + 15))}>+</button>
          <input
            bind:this={searchInputEl}
            type="search"
            class="search-input"
            placeholder="Ctrl+F search pages..."
            bind:value={searchQuery}
          />
          {#if searchQuery.trim()}
            <span class="meta-inline">{filteredPdfPages.length} match(es)</span>
          {/if}
        </div>
      {:else if pdfPayload}
        <span class="meta-inline">
          PDF {pdfPayload.pdfVersion} &bull; {pdfPayload.totalPages} pages &bull; {pdfPayload.imageCount} images
        </span>
      {/if}
    </div>

    {#if pdfViewMode === 'native' && objectUrl}
      <iframe src={objectUrl} title={`PDF preview of ${activeFile.name}`} class="native-frame"></iframe>
    {:else}
      <div class="reader-with-rail">
        <aside class="outline-rail" aria-label="PDF page thumbnails">
          {#each filteredPdfPages as pg (pg.pageNumber)}
            <button
              type="button"
              class="thumb-item"
              class:active={activePdfPage === pg.pageNumber}
              onclick={() => jumpToPdfPage(pg.pageNumber)}
            >
              <strong>Page {pg.pageNumber}</strong>
              <small>{pg.text.slice(0, 44)}</small>
            </button>
          {/each}
        </aside>
        <div class={`reader-scroll ${readerTheme}`} style:font-size={`${(fontSizePx * pdfZoomPct) / 100}px`}>
          {#if filteredPdfPages.length === 0}
            <p class="muted-empty">No readable text pages matched.</p>
          {:else}
            {#each filteredPdfPages as page (page.pageNumber)}
              <article id={`ff-pdf-page-${page.pageNumber}`} class="doc-page">
                <div class="page-marker">Page {page.pageNumber}</div>
                <pre class="page-text">{page.text}</pre>
              </article>
            {/each}
          {/if}
        </div>
      </div>
    {/if}
  {:else if previewKind === 'epub'}
    <div class="sub-bar">
      <span class="meta-inline">EPUB Reader &bull; {epubChapters.length} chapter(s) decoded</span>
    </div>
    <div class="reader-with-rail">
      <aside class="outline-rail" aria-label="EPUB chapter table of contents">
        {#each epubChapters as ch (ch.id)}
          <button
            type="button"
            class="thumb-item"
            class:active={activeChapterId === ch.id}
            onclick={() => jumpToChapter(ch.id)}
          >
            <strong>{ch.title}</strong>
          </button>
        {/each}
      </aside>
      <div class={`reader-scroll ${readerTheme}`} style:font-size={`${fontSizePx}px`}>
        {#if epubChapters.length === 0}
          <p class="muted-empty">No readable XHTML chapters detected inside this EPUB package.</p>
        {:else}
          {#each epubChapters as chapter (chapter.id)}
            <article id={`ff-epub-${chapter.id}`} class="doc-page epub-chapter">
              <h2 class="chapter-title">{chapter.title}</h2>
              <div class="chapter-body">{chapter.text}</div>
            </article>
          {/each}
        {/if}
      </div>
    </div>
  {:else if previewKind === 'word'}
    <div class="sub-bar">
      <span class="meta-inline">{kindLabel} ({extension.toUpperCase()}) &bull; {wordBlocks.length} structured block(s)</span>
    </div>
    <div class={`reader-scroll ${readerTheme}`} style:font-size={`${fontSizePx}px`}>
      {#if wordBlocks.length === 0}
        <p class="muted-empty">No readable XML body content found (document may be encrypted or empty).</p>
      {:else}
        <article class="doc-page">
          {#each wordBlocks as block, i (i)}
            {#if block.type === 'heading'}
              <h2 class="chapter-title">{block.text}</h2>
            {:else if block.type === 'table' && block.rows}
              <div class="table-wrap">
                <table class="word-table">
                  <tbody>
                    {#each block.rows as row}
                      <tr>
                        {#each row as cell}
                          <td>{cell}</td>
                        {/each}
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {:else}
              <p class="word-para">{block.text}</p>
            {/if}
          {/each}
        </article>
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
      <div class="mode-switch">
        {#if isNotesMarkup || isHtmlMarkup}
          <button type="button" class="chip" class:active={markupViewMode === 'split'} onclick={() => (markupViewMode = 'split')}>
            Split Edit
          </button>
        {/if}
        <button type="button" class="chip" class:active={markupViewMode === 'source'} onclick={() => (markupViewMode = 'source')}>
          Edit Notes
        </button>
        {#if isNotesMarkup || isHtmlMarkup}
          <button type="button" class="chip" class:active={markupViewMode === 'rendered'} onclick={() => (markupViewMode = 'rendered')}>
            Rendered
          </button>
        {/if}
        <button type="button" class="chip" onclick={downloadEditedNote}>Save Copy</button>
      </div>
    </div>

    {#if markupViewMode === 'split' && (isNotesMarkup || isHtmlMarkup)}
      <div class="split-notes-grid">
        <textarea
          class="notes-editor"
          aria-label="Quick-edit Markdown or Notes"
          bind:value={textContent}
          style:font-size={`${fontSizePx}px`}
        ></textarea>
        <iframe
          title={`Rendered preview of ${activeFile.name}`}
          sandbox=""
          srcdoc={safeRenderedHtml}
          class="native-frame light-bg"
        ></iframe>
      </div>
    {:else if markupViewMode === 'rendered' && (isNotesMarkup || isHtmlMarkup)}
      <iframe
        title={`Rendered preview of ${activeFile.name}`}
        sandbox=""
        srcdoc={safeRenderedHtml}
        class="native-frame light-bg"
      ></iframe>
    {:else}
      <textarea
        class={`notes-editor full ${readerTheme}`}
        aria-label="Editable text and notes viewer"
        bind:value={textContent}
        style:font-size={`${fontSizePx}px`}
      ></textarea>
    {/if}
  {:else}
    <div class="status-panel">
      No native inline renderer for <strong>{activeFile.name}</strong> ({kindLabel}). Open it in Workflows &amp; Vault &rarr; Repair for hex header diagnosis.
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
    box-shadow: var(--ff-specular-top);
    padding: 14px;
    min-height: 540px;
  }

  .preview-studio.focus {
    position: fixed;
    inset: 12px;
    z-index: 60;
    min-height: 0;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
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

  .dot.active { border-color: var(--ff-primary); }
  .dot.dark { background: #080c14; }
  .dot.sepia { background: #f4ecd8; }
  .dot.light { background: #ffffff; }

  .search-input {
    padding: 5px 9px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-primary);
    font-size: 0.78rem;
  }

  .reader-with-rail {
    display: grid;
    grid-template-columns: 200px minmax(0, 1fr);
    gap: 12px;
    flex: 1;
    min-height: 440px;
  }

  @media (max-width: 780px) {
    .reader-with-rail {
      grid-template-columns: 1fr;
    }
    .outline-rail {
      max-height: 130px;
    }
  }

  .outline-rail {
    display: flex;
    flex-direction: column;
    gap: 6px;
    overflow-y: auto;
    max-height: 600px;
    padding: 8px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-well, var(--ff-bg));
    border: 1px solid var(--ff-border);
  }

  .thumb-item {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 7px 9px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-primary);
    text-align: left;
    font-size: 0.74rem;
    cursor: pointer;
  }

  .thumb-item.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
  }

  .thumb-item small {
    font-size: 0.66rem;
    color: var(--ff-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }

  .split-notes-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    flex: 1;
    min-height: 460px;
  }

  @media (max-width: 780px) {
    .split-notes-grid {
      grid-template-columns: 1fr;
    }
  }

  .notes-editor {
    width: 100%;
    min-height: 460px;
    resize: vertical;
    padding: 14px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-well, var(--ff-bg));
    color: var(--ff-text-primary);
    font-family: var(--ff-font-mono);
    line-height: 1.55;
  }

  .notes-editor.sepia { background: #f6efe0; color: #3a2e1f; }
  .notes-editor.light { background: #ffffff; color: #0f172a; }

  .table-wrap {
    overflow-x: auto;
    margin: 12px 0;
  }

  .word-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.9em;
  }

  .word-table td {
    border: 1px solid rgba(148, 163, 184, 0.4);
    padding: 6px 10px;
  }

  .word-para {
    margin: 0 0 12px 0;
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

  .native-frame.light-bg { background: #ffffff; }

  .reader-scroll {
    flex: 1;
    max-height: 600px;
    overflow-y: auto;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    padding: 20px 24px;
    line-height: 1.65;
  }

  .preview-studio.focus .reader-scroll { max-height: none; }
  .reader-scroll.dark { background: #080c14; color: #e2e8f0; }
  .reader-scroll.sepia { background: #f6efe0; color: #3a2e1f; }
  .reader-scroll.light { background: #ffffff; color: #0f172a; }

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

  .chapter-title { margin: 0 0 10px 0; font-size: 1.25em; }
  .chapter-body { white-space: pre-wrap; }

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

  .media-el { width: 100%; max-height: 460px; }
  .audio-el { width: min(100%, 560px); }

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

  .error-panel { color: var(--ff-danger); border: 1px solid var(--ff-danger); }
  .muted-empty { margin: 0; opacity: 0.7; }
</style>
