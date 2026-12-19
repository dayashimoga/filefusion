<!--
  @file RestoreWorkbench.svelte
  Document Restoration Workbench (`16.2.2`) inside PDF & Restore Studio:
  - Runs real browser-local Sauvola adaptive illumination removal + connected-component
    Text / Table / Diagram / Photo segmentation on uploaded scan images
  - Interactive layer-overlay toggles inspecting normalized bounding boxes in reading order
  - Split-Curtain Before/After scan comparison viewer
  - Copyable native CLI command for full 5-stage ONNX / Tesseract / PDF/A-1b reconstruction
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import SplitCurtainDiff from '$lib/components/diff/SplitCurtainDiff.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import {
    applySauvolaRgba,
    buildRestoreCliCommand,
    detectLayoutRegionsRgba,
    LAYER_COLORS,
    type RestoreExportFormat,
    type RestoreLayerKind,
    type RestoreRegionBox
  } from './restore_ops';

  let scanFile = $state<File | null>(null);
  let beforeUrl = $state<string | null>(null);
  let afterUrl = $state<string | null>(null);
  let afterBytes = $state<number>(0);
  let regions = $state<RestoreRegionBox[]>([]);

  let sauvolaEnabled = $state<boolean>(true);
  let sauvolaK = $state<number>(0.22);
  let upscale2x = $state<boolean>(false);
  let exportFormat = $state<RestoreExportFormat>('pdfa-1b');
  let viewMode = $state<'overlays' | 'compare'>('overlays');
  let visibleLayers = $state<Record<RestoreLayerKind, boolean>>({
    text: true,
    table: true,
    diagram: true,
    photo: true
  });

  let isRunning = $state<boolean>(false);
  let copiedCmd = $state<boolean>(false);
  let errorMsg = $state<string | null>(null);

  onDestroy(() => {
    if (beforeUrl) URL.revokeObjectURL(beforeUrl);
    if (afterUrl) URL.revokeObjectURL(afterUrl);
  });

  function handleScanSelected(items: InspectedItem[]) {
    if (items.length === 0) return;
    if (beforeUrl) URL.revokeObjectURL(beforeUrl);
    if (afterUrl) URL.revokeObjectURL(afterUrl);
    scanFile = items[0].file;
    beforeUrl = URL.createObjectURL(items[0].file);
    afterUrl = null;
    afterBytes = 0;
    regions = [];
    errorMsg = null;
    viewMode = 'overlays';
  }

  async function runLocalRestoration() {
    if (!scanFile || !beforeUrl) return;
    isRunning = true;
    errorMsg = null;

    try {
      const img = new Image();
      img.src = beforeUrl;
      await img.decode();

      // Bound analysis canvas to max 640px edge for instant, responsive browser execution.
      const maxEdge = 640;
      const scale = Math.min(1, maxEdge / Math.max(img.naturalWidth, img.naturalHeight, 1));
      const w = Math.max(16, Math.round(img.naturalWidth * scale));
      const h = Math.max(16, Math.round(img.naturalHeight * scale));

      const canvas = document.createElement('canvas');
      canvas.width = w;
      canvas.height = h;
      const ctx = canvas.getContext('2d');
      if (!ctx) throw new Error('2D canvas unavailable in this browser.');
      ctx.drawImage(img, 0, 0, w, h);
      const imageData = ctx.getImageData(0, 0, w, h);

      regions = detectLayoutRegionsRgba(imageData.data, w, h);

      if (sauvolaEnabled) {
        const cleaned = applySauvolaRgba(imageData.data, w, h, 12, sauvolaK);
        ctx.putImageData(new ImageData(new Uint8ClampedArray(cleaned), w, h), 0, 0);
      }

      const blob = await new Promise<Blob | null>((res) => canvas.toBlob(res, 'image/png'));
      if (!blob) throw new Error('Failed to encode restored preview image.');
      if (afterUrl) URL.revokeObjectURL(afterUrl);
      afterUrl = URL.createObjectURL(blob);
      afterBytes = blob.size;
      viewMode = 'compare';
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    } finally {
      isRunning = false;
    }
  }

  function toggleLayer(kind: RestoreLayerKind) {
    visibleLayers = { ...visibleLayers, [kind]: !visibleLayers[kind] };
  }

  const cliCommand = $derived(
    buildRestoreCliCommand({
      fileName: scanFile?.name ?? 'scan_page.png',
      sauvola: sauvolaEnabled,
      upscale2x,
      exportFormat
    })
  );

  const visibleRegions = $derived(regions.filter((r) => visibleLayers[r.kind]));

  async function copyCli() {
    try {
      await navigator.clipboard.writeText(cliCommand);
      copiedCmd = true;
      setTimeout(() => (copiedCmd = false), 1800);
    } catch {
      errorMsg = 'Clipboard unavailable; copy the command below manually.';
    }
  }
</script>

<div class="restore-wb">
  {#if !scanFile}
    <FileDropZone onFilesInspected={handleScanSelected} />
    <p class="hint">
      Drop a scanned page (PNG / JPEG / WebP) to run offline Sauvola shadow removal, inspect detected Text / Table / Diagram / Photo layers, and compare Before / After using the Split-Curtain viewer.
    </p>
  {:else}
    <div class="wb-grid">
      <!-- Controls -->
      <div class="wb-col">
        <div class="panel row-between">
          <div class="file-meta">
            <strong>{scanFile.name}</strong>
            <span>{formatBytes(scanFile.size)}</span>
          </div>
          <button type="button" class="mini-btn" onclick={() => { scanFile = null; regions = []; }}>Change</button>
        </div>

        <section class="panel">
          <h4 class="title">Pipeline Controls (Local Offline)</h4>
          <label class="toggle">
            <input type="checkbox" bind:checked={sauvolaEnabled} />
            <span>Sauvola Adaptive Shadow Removal</span>
          </label>
          {#if sauvolaEnabled}
            <div class="row-between">
              <span class="sub">Sensitivity (k = {sauvolaK.toFixed(2)})</span>
              <input type="range" min="0.10" max="0.40" step="0.02" bind:value={sauvolaK} />
            </div>
          {/if}
          <label class="toggle">
            <input type="checkbox" bind:checked={upscale2x} />
            <span>2x Low-DPI Super-Resolution (CLI / Real-ESRGAN)</span>
          </label>
          <div class="chip-row">
            {#each [
              { id: 'pdfa-1b', label: 'PDF/A-1b' },
              { id: 'docx', label: 'DOCX' },
              { id: 'markdown', label: 'Markdown' }
            ] as fmt}
              <button
                type="button"
                class="chip"
                class:active={exportFormat === fmt.id}
                onclick={() => (exportFormat = fmt.id as RestoreExportFormat)}
              >
                {fmt.label}
              </button>
            {/each}
          </div>
          <button type="button" class="run-btn" disabled={isRunning} onclick={runLocalRestoration}>
            {isRunning ? 'Restoring Scan...' : 'Run Local Restoration Preview'}
          </button>
          {#if errorMsg}
            <p class="err">{errorMsg}</p>
          {/if}
        </section>

        <section class="panel">
          <div class="row-between">
            <h4 class="title">Detected Layer Overlays ({regions.length})</h4>
          </div>
          <div class="layer-list">
            {#each Object.entries(LAYER_COLORS) as [key, meta]}
              {@const kind = key as RestoreLayerKind}
              {@const count = regions.filter((r) => r.kind === kind).length}
              <button
                type="button"
                class="layer-pill"
                class:off={!visibleLayers[kind]}
                style:border-color={visibleLayers[kind] ? meta.color : 'var(--ff-border)'}
                onclick={() => toggleLayer(kind)}
              >
                <span class="dot" style:background={meta.color}></span>
                <span>{meta.label} ({count})</span>
              </button>
            {/each}
          </div>
        </section>

        <section class="panel">
          <div class="row-between">
            <span class="sub">Full 5-Stage CLI Pipeline</span>
            <button type="button" class="link-btn" onclick={copyCli}>{copiedCmd ? 'Copied!' : 'Copy'}</button>
          </div>
          <code class="cli-box">{cliCommand}</code>
        </section>
      </div>

      <!-- Visual Stage -->
      <div class="wb-col">
        <section class="panel">
          <div class="row-between">
            <h4 class="title">{viewMode === 'compare' && afterUrl ? 'Before / After Scan Diff' : 'Layer Inspection Canvas'}</h4>
            <div class="chip-row">
              <button type="button" class="chip" class:active={viewMode === 'overlays'} onclick={() => (viewMode = 'overlays')}>
                Layer Boxes
              </button>
              <button
                type="button"
                class="chip"
                class:active={viewMode === 'compare'}
                disabled={!afterUrl}
                onclick={() => (viewMode = 'compare')}
              >
                Split-Curtain
              </button>
            </div>
          </div>

          {#if viewMode === 'compare' && beforeUrl && afterUrl}
            <SplitCurtainDiff
              beforeSrc={beforeUrl}
              afterSrc={afterUrl}
              beforeLabel="Original Scan"
              afterLabel={sauvolaEnabled ? 'Sauvola Restored' : 'Processed'}
              beforeBytes={scanFile.size}
              afterBytes={afterBytes}
            />
          {:else if beforeUrl}
            <div class="overlay-stage">
              <img src={beforeUrl} alt={`Scan input ${scanFile.name}`} />
              {#each visibleRegions as box (box.id)}
                <div
                  class="region-box"
                  style:left={`${box.x * 100}%`}
                  style:top={`${box.y * 100}%`}
                  style:width={`${box.width * 100}%`}
                  style:height={`${box.height * 100}%`}
                  style:border-color={LAYER_COLORS[box.kind].color}
                >
                  <span class="region-tag" style:background={LAYER_COLORS[box.kind].color}>
                    #{box.id} {box.kind}
                  </span>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      </div>
    </div>
  {/if}
</div>

<style>
  .restore-wb,
  .wb-col {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .wb-grid {
    display: grid;
    grid-template-columns: minmax(280px, 370px) minmax(0, 1fr);
    gap: 16px;
    align-items: start;
  }

  @media (max-width: 900px) {
    .wb-grid {
      grid-template-columns: 1fr;
    }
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
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .file-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-size: 0.8rem;
  }

  .file-meta span,
  .sub,
  .hint {
    margin: 0;
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .title {
    margin: 0;
    font-size: 0.88rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
  }

  .chip-row,
  .layer-list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip,
  .mini-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    border-radius: var(--ff-radius-sm);
    padding: 5px 10px;
    font-size: 0.74rem;
    font-weight: 600;
    cursor: pointer;
  }

  .chip.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
  }

  .layer-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 9px;
    border-radius: var(--ff-radius-full);
    border: 1.5px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
    font-size: 0.72rem;
    font-weight: 600;
    cursor: pointer;
  }

  .layer-pill.off {
    opacity: 0.45;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .run-btn {
    border: none;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-primary);
    color: #020617;
    padding: 9px 14px;
    font-size: 0.82rem;
    font-weight: 700;
    cursor: pointer;
  }

  .run-btn:disabled {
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
    font-size: 0.72rem;
    word-break: break-all;
  }

  .overlay-stage {
    position: relative;
    overflow: hidden;
    border-radius: var(--ff-radius-sm);
    background: #020617;
  }

  .overlay-stage img {
    display: block;
    width: 100%;
    height: auto;
  }

  .region-box {
    position: absolute;
    border: 2px solid;
    background: rgba(255, 255, 255, 0.06);
    pointer-events: none;
  }

  .region-tag {
    display: inline-block;
    color: #020617;
    font-size: 0.62rem;
    font-weight: 800;
    padding: 1px 4px;
  }

  .err {
    margin: 0;
    font-size: 0.76rem;
    color: var(--ff-danger);
  }
</style>
