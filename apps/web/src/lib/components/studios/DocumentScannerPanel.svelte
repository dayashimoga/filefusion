<!--
  @file DocumentScannerPanel.svelte
  Intelligent Document Scanner (`20.3.2`) mounted inside PDF & Restore Studio:
  - File/batch scan upload AND live camera capture (`getUserMedia` with honest fallback)
  - Interactive 4-corner draggable perspective handles (auto-snapped via Web Worker)
  - Curved-baseline rectification & adaptive clarity enhancement modes
  - Live Before / After Split-Curtain clarity comparison
  - 1-click export to Searchable PDF/A, DOCX, PNG, or batch ZIP
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import {
    FileFusionWorkerClient,
    type WasmClarityMode,
    type WasmDocumentQuad,
    type WasmScanRectifyReport
  } from '@filefusion/wasm';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import SplitCurtainDiff from '$lib/components/diff/SplitCurtainDiff.svelte';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import {
    buildScannerCliCommand,
    buildScannerExportPayload,
    defaultScannerQuad,
    grayscaleToRgba,
    packScannedBatchZip,
    rgbaToGrayscale,
    SCANNER_CLARITY_OPTIONS,
    SCANNER_CORNER_LABELS,
    updateQuadCorner,
    type ScannerCornerKey,
    type ScannerExportFormat
  } from './scanner_ops';

  interface Props {
    initialFiles?: InspectedItem[];
  }

  let { initialFiles = [] }: Props = $props();

  const workerClient = new FileFusionWorkerClient();
  const cornerKeys: ScannerCornerKey[] = ['topLeft', 'topRight', 'bottomRight', 'bottomLeft'];

  interface ScanEntry {
    file: File;
    sourceUrl: string;
    afterUrl: string | null;
    afterPngBytes: Uint8Array | null;
    quad: WasmDocumentQuad;
    report: WasmScanRectifyReport | null;
  }

  let scans = $state<ScanEntry[]>([]);
  let activeIdx = $state<number>(0);

  let clarityMode = $state<WasmClarityMode>('document_text');
  let rectifyCurves = $state<boolean>(true);
  let upscale2x = $state<boolean>(false);
  let viewMode = $state<'corners' | 'compare'>('corners');

  let isProcessing = $state<boolean>(false);
  let draggingCorner = $state<ScannerCornerKey | null>(null);
  let svgRef = $state<SVGSVGElement | null>(null);

  // Camera capture state
  let cameraActive = $state<boolean>(false);
  let cameraError = $state<string | null>(null);
  let cameraStream = $state<MediaStream | null>(null);
  let videoEl = $state<HTMLVideoElement | null>(null);

  let statusMsg = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);
  let copiedCmd = $state<boolean>(false);

  const activeScan = $derived(scans[activeIdx] ?? null);

  $effect(() => {
    if (scans.length === 0 && initialFiles.length > 0) {
      const imgs = initialFiles.filter(
        (i) => i.file.type.startsWith('image/') || /\.(png|jpe?g|webp|bmp)$/i.test(i.file.name)
      );
      if (imgs.length > 0) {
        appendFiles(imgs.map((i) => i.file));
      }
    }
  });

  onDestroy(() => {
    stopCamera();
    for (const entry of scans) {
      URL.revokeObjectURL(entry.sourceUrl);
      if (entry.afterUrl) URL.revokeObjectURL(entry.afterUrl);
    }
    workerClient.terminate();
  });

  function appendFiles(files: File[]) {
    const newEntries: ScanEntry[] = files.map((file) => ({
      file,
      sourceUrl: URL.createObjectURL(file),
      afterUrl: null,
      afterPngBytes: null,
      quad: defaultScannerQuad(),
      report: null
    }));
    const prevLen = scans.length;
    scans = [...scans, ...newEntries];
    activeIdx = prevLen === 0 ? 0 : activeIdx;
    viewMode = 'corners';
    statusMsg = null;
    errorMsg = null;
  }

  function handleDrop(items: InspectedItem[]) {
    if (items.length === 0) return;
    appendFiles(items.map((i) => i.file));
  }

  function removeScan(idx: number) {
    const target = scans[idx];
    if (target) {
      URL.revokeObjectURL(target.sourceUrl);
      if (target.afterUrl) URL.revokeObjectURL(target.afterUrl);
    }
    scans = scans.filter((_, i) => i !== idx);
    activeIdx = Math.max(0, Math.min(activeIdx, scans.length - 1));
  }

  async function startCamera() {
    cameraError = null;
    if (typeof navigator === 'undefined' || !navigator.mediaDevices?.getUserMedia) {
      cameraError = 'Live camera capture is unavailable in this browser context. Upload a scan image instead.';
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: 'environment' },
        audio: false
      });
      cameraStream = stream;
      cameraActive = true;
      queueMicrotask(() => {
        if (videoEl) {
          videoEl.srcObject = stream;
          void videoEl.play().catch(() => {});
        }
      });
    } catch (err) {
      cameraError = `Camera access unavailable: ${err instanceof Error ? err.message : String(err)}`;
    }
  }

  function stopCamera() {
    if (cameraStream) {
      for (const track of cameraStream.getTracks()) track.stop();
      cameraStream = null;
    }
    cameraActive = false;
  }

  async function captureCameraFrame() {
    if (!videoEl || !cameraActive) return;
    const w = Math.max(64, videoEl.videoWidth || 640);
    const h = Math.max(64, videoEl.videoHeight || 480);
    const canvas = document.createElement('canvas');
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.drawImage(videoEl, 0, 0, w, h);
    const blob = await new Promise<Blob | null>((res) => canvas.toBlob(res, 'image/png'));
    if (!blob) return;
    const captured = new File([blob], `camera_scan_${Date.now()}.png`, { type: 'image/png' });
    appendFiles([captured]);
    activeIdx = scans.length - 1;
    stopCamera();
    statusMsg = `Captured ${w}x${h} camera frame. Auto-detecting corners or drag handles to refine.`;
  }

  function handlePointerDown(corner: ScannerCornerKey, e: PointerEvent) {
    draggingCorner = corner;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
  }

  function handlePointerMove(e: PointerEvent) {
    if (!draggingCorner || !svgRef || !activeScan) return;
    const rect = svgRef.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const nx = (e.clientX - rect.left) / rect.width;
    const ny = (e.clientY - rect.top) / rect.height;
    const nextQuad = updateQuadCorner(activeScan.quad, draggingCorner, nx, ny);
    scans = scans.map((s, i) => (i === activeIdx ? { ...s, quad: nextQuad } : s));
  }

  function handlePointerUp() {
    draggingCorner = null;
  }

  async function processSingleScan(idx: number, useAutoDetect: boolean) {
    const entry = scans[idx];
    if (!entry) return;
    const img = new Image();
    img.src = entry.sourceUrl;
    await img.decode();

    const maxEdge = 720;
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
    const gray = rgbaToGrayscale(imageData.data, w, h);

    const { buffer, report } = await workerClient.scanAndRectifyDocument(
      gray.buffer as ArrayBuffer,
      w,
      h,
      {
        autoDetectQuad: useAutoDetect,
        manualQuad: useAutoDetect ? undefined : entry.quad,
        rectifyCurvesAndRegions: rectifyCurves,
        autoDeskew: true,
        clarityMode,
        upscaleLowDpi: upscale2x
      }
    );

    const outLuma = new Uint8Array(buffer);
    const outCanvas = document.createElement('canvas');
    outCanvas.width = report.outputWidth;
    outCanvas.height = report.outputHeight;
    const outCtx = outCanvas.getContext('2d');
    if (!outCtx) throw new Error('2D output canvas unavailable.');
    outCtx.putImageData(
      new ImageData(new Uint8ClampedArray(grayscaleToRgba(outLuma, report.outputWidth, report.outputHeight)), report.outputWidth, report.outputHeight),
      0,
      0
    );

    const blob = await new Promise<Blob | null>((res) => outCanvas.toBlob(res, 'image/png'));
    if (!blob) throw new Error('Failed to encode rectified scan preview.');
    const pngBytes = new Uint8Array(await blob.arrayBuffer());
    const afterUrl = URL.createObjectURL(blob);

    if (entry.afterUrl) URL.revokeObjectURL(entry.afterUrl);
    scans = scans.map((s, i) =>
      i === idx
        ? {
            ...s,
            quad: report.detectedQuad,
            afterUrl,
            afterPngBytes: pngBytes,
            report
          }
        : s
    );
  }

  async function runActiveScan(useAutoDetect: boolean) {
    if (!activeScan) return;
    isProcessing = true;
    errorMsg = null;
    statusMsg = null;
    try {
      await processSingleScan(activeIdx, useAutoDetect);
      viewMode = 'compare';
      const rep = scans[activeIdx]?.report;
      statusMsg = rep
        ? `Rectified ${rep.outputWidth}x${rep.outputHeight} px (${rep.activePerspectiveBackend}${rep.perspectiveApplied ? ', warped' : ''}${rep.curvedBaselineMaxPx > 0 ? `, curve ${rep.curvedBaselineMaxPx.toFixed(1)}px` : ''}).`
        : 'Scan completed.';
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    } finally {
      isProcessing = false;
    }
  }

  async function runBatchAll() {
    if (scans.length === 0) return;
    isProcessing = true;
    errorMsg = null;
    try {
      const queuedItems = [];
      for (let i = 0; i < scans.length; i++) {
        await processSingleScan(i, true);
        const s = scans[i];
        if (s?.afterPngBytes) {
          const stem = s.file.name.includes('.') ? s.file.name.slice(0, s.file.name.lastIndexOf('.')) : s.file.name;
          queuedItems.push({
            fileName: s.file.name,
            sizeBytes: s.file.size,
            studioId: 'pdf' as const,
            action: `Scan (${clarityMode})`,
            buffer: new Uint8Array(s.afterPngBytes).buffer,
            outputMime: 'image/png',
            outputFileName: `${stem}_scanned.png`,
            executor: async () => ({
              outputBuffer: new Uint8Array(s.afterPngBytes!).buffer,
              outputMime: 'image/png',
              outputFileName: `${stem}_scanned.png`,
              resultSize: s.afterPngBytes!.byteLength
            })
          });
        }
      }
      if (queuedItems.length > 0) {
        batchQueue.enqueue(queuedItems);
      }
      statusMsg = `Batch rectified ${scans.length} scan page(s) and recorded them in Activity Queue.`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    } finally {
      isProcessing = false;
    }
  }

  function triggerDownload(bytes: Uint8Array, mime: string, fileName: string) {
    const blob = new Blob([new Uint8Array(bytes)], { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = fileName;
    a.click();
    URL.revokeObjectURL(url);
  }

  function exportActive(format: ScannerExportFormat) {
    if (!activeScan?.afterPngBytes || !activeScan.report) return;
    const payload = buildScannerExportPayload({
      format,
      baseName: activeScan.file.name,
      pngBytes: activeScan.afterPngBytes,
      outputWidth: activeScan.report.outputWidth,
      outputHeight: activeScan.report.outputHeight,
      clarityMode,
      perspectiveApplied: activeScan.report.perspectiveApplied,
      curvedBaselineMaxPx: activeScan.report.curvedBaselineMaxPx
    });
    triggerDownload(payload.bytes, payload.mime, payload.fileName);
    statusMsg = `Exported ${payload.fileName} (${formatBytes(payload.bytes.byteLength)}).`;
  }

  function exportBatchZip(format: ScannerExportFormat) {
    const completed = scans.filter((s) => s.afterPngBytes && s.report);
    if (completed.length === 0) return;
    const entries = completed.map((s) => {
      const payload = buildScannerExportPayload({
        format,
        baseName: s.file.name,
        pngBytes: s.afterPngBytes!,
        outputWidth: s.report!.outputWidth,
        outputHeight: s.report!.outputHeight,
        clarityMode,
        perspectiveApplied: s.report!.perspectiveApplied,
        curvedBaselineMaxPx: s.report!.curvedBaselineMaxPx
      });
      return { fileName: payload.fileName, bytes: payload.bytes };
    });
    const zipBytes = packScannedBatchZip(entries);
    triggerDownload(zipBytes, 'application/zip', `filefusion_scans_${format}.zip`);
    statusMsg = `Downloaded ${entries.length} scan(s) as filefusion_scans_${format}.zip.`;
  }

  const cliCommand = $derived(
    buildScannerCliCommand({
      fileName: activeScan?.file.name ?? 'scan_page.pgm',
      clarityMode,
      rectifyCurves,
      upscale2x
    })
  );

  async function copyCli() {
    try {
      await navigator.clipboard.writeText(cliCommand);
      copiedCmd = true;
      setTimeout(() => (copiedCmd = false), 1500);
    } catch {
      copiedCmd = false;
    }
  }

  const polygonPoints = $derived(
    activeScan
      ? [
          `${activeScan.quad.topLeft.x * 100},${activeScan.quad.topLeft.y * 100}`,
          `${activeScan.quad.topRight.x * 100},${activeScan.quad.topRight.y * 100}`,
          `${activeScan.quad.bottomRight.x * 100},${activeScan.quad.bottomRight.y * 100}`,
          `${activeScan.quad.bottomLeft.x * 100},${activeScan.quad.bottomLeft.y * 100}`
        ].join(' ')
      : ''
  );
</script>

<div class="scanner-panel">
  <div class="scanner-header">
    <div>
      <h3>Intelligent Document Scanner</h3>
      <p class="muted">
        100% local 4-point corner detection, 2D perspective homography warp, curved-baseline straightening, and adaptive clarity enhancement.
      </p>
    </div>
    <div class="header-actions">
      {#if !cameraActive}
        <button type="button" class="btn-secondary" onclick={() => void startCamera()}>
          Live Camera Capture
        </button>
      {:else}
        <button type="button" class="btn-primary" onclick={() => void captureCameraFrame()}>
          Capture Frame
        </button>
        <button type="button" class="btn-secondary" onclick={stopCamera}>
          Stop Camera
        </button>
      {/if}
    </div>
  </div>

  {#if cameraError}
    <div class="banner warn">{cameraError}</div>
  {/if}

  {#if cameraActive}
    <div class="camera-box">
      <video bind:this={videoEl} autoplay playsinline muted class="camera-video"></video>
      <span class="camera-hint">Frame document corners inside view and press Capture Frame.</span>
    </div>
  {/if}

  {#if scans.length === 0}
    <FileDropZone onFilesInspected={handleDrop} />
  {:else}
    <div class="scan-strip" aria-label="Queued scan pages">
      {#each scans as item, idx}
        <div class="scan-thumb" class:active={idx === activeIdx}>
          <button type="button" class="thumb-select" onclick={() => { activeIdx = idx; viewMode = item.afterUrl ? 'compare' : 'corners'; }}>
            <img src={item.afterUrl ?? item.sourceUrl} alt={item.file.name} />
            <span class="thumb-name">{item.file.name}</span>
          </button>
          <button type="button" class="thumb-remove" aria-label="Remove scan" onclick={() => removeScan(idx)}>×</button>
        </div>
      {/each}
      <div class="add-drop-wrap">
        <FileDropZone onFilesInspected={handleDrop} />
      </div>
    </div>

    <div class="scanner-grid">
      <!-- Left: Controls -->
      <div class="controls-col card">
        <span class="section-label">Clarity Mode</span>
        <div class="clarity-grid">
          {#each SCANNER_CLARITY_OPTIONS as opt}
            <button
              type="button"
              class="clarity-btn"
              class:active={clarityMode === opt.id}
              onclick={() => (clarityMode = opt.id)}
            >
              <strong>{opt.label}</strong>
              <small>{opt.desc}</small>
            </button>
          {/each}
        </div>

        <label class="toggle-row">
          <input type="checkbox" bind:checked={rectifyCurves} />
          <span>Rectify curved baselines &amp; tilted text lines</span>
        </label>
        <label class="toggle-row">
          <input type="checkbox" bind:checked={upscale2x} />
          <span>2&times; low-DPI super-resolution (bilinear fallback)</span>
        </label>

        <div class="action-stack">
          <button type="button" class="btn-primary" disabled={isProcessing} onclick={() => void runActiveScan(true)}>
            {isProcessing ? 'Rectifying…' : 'Auto-Detect & Rectify'}
          </button>
          <button type="button" class="btn-secondary" disabled={isProcessing} onclick={() => void runActiveScan(false)}>
            Warp Using Manual Corners
          </button>
          {#if scans.length > 1}
            <button type="button" class="btn-secondary" disabled={isProcessing} onclick={() => void runBatchAll()}>
              Batch Rectify All ({scans.length})
            </button>
          {/if}
        </div>

        {#if activeScan?.afterPngBytes && activeScan.report}
          <div class="export-block">
            <span class="section-label">1-Click Export</span>
            <div class="export-row">
              <button type="button" class="export-btn" onclick={() => exportActive('pdfa')}>PDF/A</button>
              <button type="button" class="export-btn" onclick={() => exportActive('docx')}>DOCX</button>
              <button type="button" class="export-btn" onclick={() => exportActive('png')}>PNG</button>
            </div>
            {#if scans.filter((s) => s.afterPngBytes).length > 1}
              <button type="button" class="btn-secondary" onclick={() => exportBatchZip('png')}>
                Download Batch ZIP ({scans.filter((s) => s.afterPngBytes).length} PNG)
              </button>
            {/if}
          </div>
        {/if}

        <div class="cli-box">
          <div class="cli-top">
            <span class="section-label">Native CLI Parity</span>
            <button type="button" class="link-btn" onclick={() => void copyCli()}>
              {copiedCmd ? 'Copied!' : 'Copy'}
            </button>
          </div>
          <code>{cliCommand}</code>
        </div>
      </div>

      <!-- Right: Interactive 4-Corner Handle Canvas OR Split-Curtain Compare -->
      <div class="preview-col card">
        <div class="preview-tabs">
          <button type="button" class="tab-pill" class:active={viewMode === 'corners'} onclick={() => (viewMode = 'corners')}>
            4-Corner Perspective Handles
          </button>
          <button
            type="button"
            class="tab-pill"
            class:active={viewMode === 'compare'}
            disabled={!activeScan?.afterUrl}
            onclick={() => (viewMode = 'compare')}
          >
            Before / After Split-Curtain
          </button>
          <button
            type="button"
            class="link-btn"
            onclick={() => {
              scans = scans.map((s, i) => (i === activeIdx ? { ...s, quad: defaultScannerQuad() } : s));
            }}
          >
            Reset Corners
          </button>
        </div>

        {#if errorMsg}
          <div class="banner warn">{errorMsg}</div>
        {/if}
        {#if statusMsg}
          <div class="banner ok">{statusMsg}</div>
        {/if}

        {#if activeScan && viewMode === 'compare' && activeScan.afterUrl && activeScan.afterPngBytes}
          <SplitCurtainDiff
            beforeSrc={activeScan.sourceUrl}
            afterSrc={activeScan.afterUrl}
            beforeLabel="Original Capture"
            afterLabel="Rectified Scan"
            beforeBytes={activeScan.file.size}
            afterBytes={activeScan.afterPngBytes.byteLength}
          />
        {:else if activeScan}
          <div class="corner-stage">
            <img src={activeScan.sourceUrl} alt={activeScan.file.name} class="stage-img" />
            <svg
              bind:this={svgRef}
              viewBox="0 0 100 100"
              preserveAspectRatio="none"
              class="corner-svg"
              role="application"
              aria-label="Draggable 4-corner document perspective handles"
              onpointermove={handlePointerMove}
              onpointerup={handlePointerUp}
              onpointercancel={handlePointerUp}
            >
              <polygon points={polygonPoints} class="quad-poly" />
              {#each cornerKeys as key}
                {@const pt = activeScan.quad[key]}
                <g
                  role="slider"
                  tabindex="0"
                  aria-label={`${SCANNER_CORNER_LABELS[key]} corner handle`}
                  aria-valuenow={Math.round(pt.x * 100)}
                  class="handle-group"
                  onpointerdown={(e) => handlePointerDown(key, e)}
                >
                  <circle cx={pt.x * 100} cy={pt.y * 100} r="3.2" class="handle-dot" />
                </g>
              {/each}
            </svg>
          </div>
          <p class="muted small">Drag the 4 cyan corner handles onto the page corners, then click <strong>Warp Using Manual Corners</strong>.</p>
        {/if}

        {#if activeScan?.report}
          <div class="telemetry-row">
            <div><small>Output</small><strong>{activeScan.report.outputWidth}&times;{activeScan.report.outputHeight}</strong></div>
            <div><small>Auto-Quad</small><strong>{activeScan.report.quadAutoDetected ? 'Detected' : 'Manual'}</strong></div>
            <div><small>Warp</small><strong>{activeScan.report.perspectiveApplied ? 'Applied' : 'Skipped'}</strong></div>
            <div><small>Curve Fix</small><strong>{activeScan.report.curvedBaselineMaxPx.toFixed(1)} px</strong></div>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .scanner-panel {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .scanner-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
    flex-wrap: wrap;
  }

  .scanner-header h3 {
    margin: 0;
    font-size: 1rem;
    color: var(--ff-text-primary);
  }

  .muted {
    margin: 4px 0 0;
    font-size: 0.8125rem;
    color: var(--ff-text-muted);
  }

  .muted.small {
    font-size: 0.75rem;
  }

  .header-actions {
    display: flex;
    gap: 8px;
  }

  .camera-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 10px;
    border-radius: var(--ff-radius-md);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-well, var(--ff-surface));
  }

  .camera-video {
    width: 100%;
    max-height: 300px;
    border-radius: var(--ff-radius-sm);
    background: #000;
  }

  .camera-hint {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
  }

  .scan-strip {
    display: flex;
    gap: 8px;
    align-items: stretch;
    overflow-x: auto;
    padding-bottom: 4px;
  }

  .scan-thumb {
    position: relative;
    width: 112px;
    flex-shrink: 0;
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-card);
    overflow: hidden;
  }

  .scan-thumb.active {
    border-color: var(--ff-primary);
  }

  .thumb-select {
    width: 100%;
    padding: 4px;
    background: transparent;
    border: none;
    display: flex;
    flex-direction: column;
    gap: 4px;
    cursor: pointer;
    color: var(--ff-text-primary);
  }

  .thumb-select img {
    width: 100%;
    height: 64px;
    object-fit: cover;
    border-radius: 4px;
  }

  .thumb-name {
    font-size: 0.6875rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }

  .thumb-remove {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 20px;
    height: 20px;
    border-radius: 999px;
    border: none;
    background: rgba(2, 6, 23, 0.75);
    color: #fff;
    cursor: pointer;
    font-size: 0.75rem;
    line-height: 1;
  }

  .add-drop-wrap {
    min-width: 200px;
    flex: 1;
  }

  .scanner-grid {
    display: grid;
    grid-template-columns: minmax(260px, 340px) 1fr;
    gap: 16px;
  }

  .card {
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .section-label {
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--ff-text-muted);
  }

  .clarity-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .clarity-btn {
    text-align: left;
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-primary);
    display: flex;
    flex-direction: column;
    gap: 2px;
    cursor: pointer;
  }

  .clarity-btn small {
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .clarity-btn.active {
    border-color: var(--ff-primary);
    box-shadow: 0 0 0 1px var(--ff-primary);
  }

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
    color: var(--ff-text-secondary);
  }

  .action-stack {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .btn-primary {
    padding: 9px 14px;
    border-radius: var(--ff-radius-sm);
    border: none;
    background: var(--ff-primary);
    color: #020617;
    font-weight: 700;
    font-size: 0.8125rem;
    cursor: pointer;
  }

  .btn-secondary {
    padding: 8px 12px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-primary);
    font-size: 0.8125rem;
    font-weight: 600;
    cursor: pointer;
  }

  .btn-primary:disabled,
  .btn-secondary:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .export-block {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--ff-border);
  }

  .export-row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }

  .export-btn {
    padding: 7px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-primary);
    background: transparent;
    color: var(--ff-primary);
    font-weight: 700;
    font-size: 0.75rem;
    cursor: pointer;
  }

  .cli-box {
    padding: 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-well, #080c14);
    border: 1px solid var(--ff-border);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .cli-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .cli-box code {
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
    word-break: break-all;
  }

  .preview-tabs {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .tab-pill {
    padding: 6px 12px;
    border-radius: 999px;
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-muted);
    font-size: 0.75rem;
    font-weight: 600;
    cursor: pointer;
  }

  .tab-pill.active {
    border-color: var(--ff-primary);
    color: var(--ff-text-primary);
  }

  .link-btn {
    margin-left: auto;
    background: transparent;
    border: none;
    color: var(--ff-primary);
    font-size: 0.75rem;
    font-weight: 600;
    cursor: pointer;
  }

  .corner-stage {
    position: relative;
    width: 100%;
    max-height: 460px;
    overflow: hidden;
    border-radius: var(--ff-radius-md);
    border: 1px solid var(--ff-border);
    background: #080c14;
    display: flex;
    justify-content: center;
  }

  .stage-img {
    display: block;
    width: 100%;
    max-height: 460px;
    object-fit: contain;
    user-select: none;
    pointer-events: none;
  }

  .corner-svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    touch-action: none;
  }

  .quad-poly {
    fill: rgba(0, 240, 255, 0.14);
    stroke: #00f0ff;
    stroke-width: 0.6;
  }

  .handle-dot {
    fill: #020617;
    stroke: #00f0ff;
    stroke-width: 0.9;
    cursor: grab;
  }

  .handle-group:active .handle-dot {
    cursor: grabbing;
  }

  .banner {
    padding: 8px 12px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.8125rem;
  }

  .banner.warn {
    border: 1px solid #f59e0b;
    color: #fde68a;
    background: rgba(245, 158, 11, 0.1);
  }

  .banner.ok {
    border: 1px solid #10b981;
    color: #a7f3d0;
    background: rgba(16, 185, 129, 0.1);
  }

  .telemetry-row {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--ff-border);
  }

  .telemetry-row small {
    display: block;
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .telemetry-row strong {
    font-size: 0.8125rem;
    color: var(--ff-text-primary);
  }

  @media (max-width: 900px) {
    .scanner-grid {
      grid-template-columns: 1fr;
    }

    .telemetry-row {
      grid-template-columns: repeat(2, 1fr);
    }
  }
</style>
