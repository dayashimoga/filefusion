<!--
  @file ImageStudio.svelte
  Dedicated Web Image Studio (`15.1.1`): format conversion (WebP/JPEG/PNG/AVIF),
  quality/SSIM slider, interactive crop/rotate/flip/aspect-ratio canvas,
  blur/pixelate redaction brush, aspect-preserving resize, EXIF strip,
  and draggable Split-Curtain Diff Viewer with live SSIM/PSNR telemetry.
  Executes off the main thread via FileFusionWorkerClient (`transformImage`).
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { FileFusionWorkerClient, type WasmImageTransformOutcome } from '@filefusion/wasm';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import SplitCurtainDiff from '$lib/components/diff/SplitCurtainDiff.svelte';
  import {
    applySharpenKernelRgba,
    ASPECT_RATIO_PRESETS,
    buildCanvasFilterString,
    buildImageOutputName,
    clampCropRect,
    computeCenteredCropRect,
    computeSsimBadge,
    DEFAULT_IMAGE_ADJUSTMENTS,
    describeMetadataPolicy,
    estimateDimensions,
    FULL_CROP,
    hasImageAdjustments,
    IMAGE_FORMAT_META,
    isCropActive,
    RESIZE_PRESETS,
    resolveOutputFormatFromMime,
    type AspectRatioPresetId,
    type CropRect,
    type ImageAdjustments,
    type ImageTargetFormat,
    type ImageToolMode,
    type RedactionBox,
    type RedactionMode
  } from './image_ops';

  interface Props {
    initialFiles?: InspectedItem[];
  }

  let { initialFiles = [] }: Props = $props();

  const workerClient = new FileFusionWorkerClient();

  let activeFile = $state<File | null>(null);
  let sourceWidth = $state<number>(0);
  let sourceHeight = $state<number>(0);
  let sourcePreviewUrl = $state<string | null>(null);

  let targetFormat = $state<ImageTargetFormat>('webp');
  let quality = $state<number>(82);
  let maxDimension = $state<number>(0);
  let stripMetadata = $state<boolean>(true);

  // Interactive geometry & redaction state
  let rotateDeg = $state<0 | 90 | 180 | 270>(0);
  let flipH = $state<boolean>(false);
  let flipV = $state<boolean>(false);
  let aspectPreset = $state<AspectRatioPresetId>('free');
  let cropRect = $state<CropRect>({ ...FULL_CROP });
  let toolMode = $state<ImageToolMode>('none');
  let redactionMode = $state<RedactionMode>('pixelate');
  let redactionStrength = $state<number>(14);
  let redactions = $state<RedactionBox[]>([]);
  let adjustments = $state<ImageAdjustments>({ ...DEFAULT_IMAGE_ADJUSTMENTS });
  let showDiffPreview = $state<boolean>(true);

  // Pointer drag state on interactive editor stage
  let editorStageEl = $state<HTMLDivElement | null>(null);
  let dragStart = $state<{ x: number; y: number } | null>(null);
  let draftRect = $state<CropRect | null>(null);

  let isProcessing = $state<boolean>(false);
  let progressPercent = $state<number>(0);
  let progressStage = $state<string>('');
  let errorMessage = $state<string | null>(null);

  let outputBuffer = $state<ArrayBuffer | null>(null);
  let outputPreviewUrl = $state<string | null>(null);
  let outcome = $state<WasmImageTransformOutcome | null>(null);

  $effect(() => {
    if (!activeFile && initialFiles.length > 0) {
      loadImageFile(initialFiles[0].file);
    }
  });

  onDestroy(() => {
    revokeUrl(sourcePreviewUrl);
    revokeUrl(outputPreviewUrl);
    workerClient.terminate();
  });

  function revokeUrl(url: string | null) {
    if (url) URL.revokeObjectURL(url);
  }

  function resetEdits() {
    rotateDeg = 0;
    flipH = false;
    flipV = false;
    aspectPreset = 'free';
    cropRect = { ...FULL_CROP };
    toolMode = 'none';
    redactions = [];
    adjustments = { ...DEFAULT_IMAGE_ADJUSTMENTS };
    dragStart = null;
    draftRect = null;
  }

  function loadImageFile(file: File) {
    revokeUrl(sourcePreviewUrl);
    revokeUrl(outputPreviewUrl);
    activeFile = file;
    sourceWidth = 0;
    sourceHeight = 0;
    outputBuffer = null;
    outputPreviewUrl = null;
    outcome = null;
    errorMessage = null;
    progressPercent = 0;
    progressStage = '';
    resetEdits();

    const url = URL.createObjectURL(file);
    sourcePreviewUrl = url;

    if (typeof Image !== 'undefined') {
      const img = new Image();
      img.onload = () => {
        if (sourcePreviewUrl === url) {
          sourceWidth = img.naturalWidth;
          sourceHeight = img.naturalHeight;
        }
      };
      img.src = url;
    }
  }

  function handleFilesSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      loadImageFile(items[0].file);
    }
  }

  function resetFile() {
    revokeUrl(sourcePreviewUrl);
    revokeUrl(outputPreviewUrl);
    sourcePreviewUrl = null;
    outputPreviewUrl = null;
    activeFile = null;
    sourceWidth = 0;
    sourceHeight = 0;
    outputBuffer = null;
    outcome = null;
    errorMessage = null;
    resetEdits();
  }

  const orientedWidth = $derived(rotateDeg === 90 || rotateDeg === 270 ? sourceHeight : sourceWidth);
  const orientedHeight = $derived(rotateDeg === 90 || rotateDeg === 270 ? sourceWidth : sourceHeight);
  const croppedWidth = $derived(Math.max(0, Math.round(orientedWidth * cropRect.width)));
  const croppedHeight = $derived(Math.max(0, Math.round(orientedHeight * cropRect.height)));
  const formatMeta = $derived(IMAGE_FORMAT_META[targetFormat]);
  const actualFormat = $derived(resolveOutputFormatFromMime(targetFormat, outcome?.actualMime));
  const actualFormatMeta = $derived(IMAGE_FORMAT_META[actualFormat]);
  const projectedDims = $derived(estimateDimensions(croppedWidth, croppedHeight, maxDimension));
  const cropActive = $derived(isCropActive(cropRect));
  const ssimBadge = $derived(outcome ? computeSsimBadge(outcome.ssim) : null);
  const savingsPercent = $derived.by(() => {
    if (!outcome || outcome.bytesIn <= 0) return 0;
    return Math.round(((outcome.bytesIn - outcome.bytesOut) / outcome.bytesIn) * 100);
  });
  const qualityTargetHint = $derived.by(() => {
    if (!formatMeta.supportsQuality) return 'Lossless (pixel-exact)';
    if (quality >= 90) return 'Target SSIM >= 0.97 (Archival)';
    if (quality >= 75) return 'Target SSIM >= 0.93 (Balanced)';
    if (quality >= 55) return 'Target SSIM >= 0.87 (Web compact)';
    return 'Aggressive size reduction';
  });
  const editSummary = $derived.by(() => {
    const parts: string[] = [];
    if (rotateDeg !== 0) parts.push(`rot ${rotateDeg}°`);
    if (Math.abs(adjustments.straightenDeg) > 0.05) parts.push(`tilt ${adjustments.straightenDeg.toFixed(1)}°`);
    if (flipH) parts.push('flipH');
    if (flipV) parts.push('flipV');
    if (cropActive) parts.push(`crop ${Math.round(cropRect.width * 100)}x${Math.round(cropRect.height * 100)}%`);
    if (redactions.length > 0) parts.push(`${redactions.length} redact`);
    if (adjustments.sharpen > 0.01) parts.push(`sharp ${Math.round(adjustments.sharpen * 100)}%`);
    return parts.length > 0 ? parts.join(' • ') : '';
  });
  const adjustmentsActive = $derived(hasImageAdjustments(adjustments));
  const cssFilter = $derived(adjustmentsActive ? buildCanvasFilterString(adjustments) : 'none');
  const cssTransform = $derived(
    `rotate(${rotateDeg + adjustments.straightenDeg}deg) scale(${flipH ? -1 : 1}, ${flipV ? -1 : 1})`
  );

  function rotateBy(delta: 90 | -90) {
    const next = ((rotateDeg + delta) % 360 + 360) % 360;
    rotateDeg = next as 0 | 90 | 180 | 270;
    if (aspectPreset !== 'free') {
      applyAspectPreset(aspectPreset);
    }
  }

  function applyAspectPreset(presetId: AspectRatioPresetId) {
    aspectPreset = presetId;
    const preset = ASPECT_RATIO_PRESETS.find((p) => p.id === presetId);
    cropRect = computeCenteredCropRect(orientedWidth, orientedHeight, preset?.ratio ?? null);
  }

  function pointToNorm(event: PointerEvent): { x: number; y: number } | null {
    if (!editorStageEl) return null;
    const rect = editorStageEl.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return null;
    return {
      x: Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width)),
      y: Math.max(0, Math.min(1, (event.clientY - rect.top) / rect.height))
    };
  }

  function handleStagePointerDown(event: PointerEvent) {
    if (toolMode === 'none') return;
    const pt = pointToNorm(event);
    if (!pt) return;
    dragStart = pt;
    draftRect = { x: pt.x, y: pt.y, width: 0.01, height: 0.01 };
  }

  function handleStagePointerMove(event: PointerEvent) {
    if (!dragStart || toolMode === 'none') return;
    const pt = pointToNorm(event);
    if (!pt) return;
    const x = Math.min(dragStart.x, pt.x);
    const y = Math.min(dragStart.y, pt.y);
    const width = Math.abs(pt.x - dragStart.x);
    const height = Math.abs(pt.y - dragStart.y);
    draftRect = { x, y, width, height };
  }

  function handleStagePointerUp() {
    if (!dragStart || !draftRect) {
      dragStart = null;
      draftRect = null;
      return;
    }
    if (draftRect.width >= 0.02 && draftRect.height >= 0.02) {
      const clamped = clampCropRect(draftRect);
      if (toolMode === 'crop') {
        aspectPreset = 'free';
        cropRect = clamped;
      } else if (toolMode === 'redact') {
        redactions = [
          ...redactions,
          {
            id: `rd-${Date.now()}-${redactions.length}`,
            ...clamped,
            mode: redactionMode,
            strength: redactionStrength
          }
        ];
      }
    }
    dragStart = null;
    draftRect = null;
  }

  async function runTransform() {
    if (!activeFile) return;
    isProcessing = true;
    errorMessage = null;
    progressPercent = 8;
    progressStage = 'Reading image bytes';

    try {
      let inputBuffer = await activeFile.arrayBuffer();
      if (adjustmentsActive && sourcePreviewUrl) {
        progressStage = 'Baking exposure, color, sharpen & straighten adjustments';
        const img = new Image();
        img.src = sourcePreviewUrl;
        await img.decode();
        const canvas = document.createElement('canvas');
        canvas.width = Math.max(1, img.naturalWidth);
        canvas.height = Math.max(1, img.naturalHeight);
        const ctx = canvas.getContext('2d');
        if (ctx) {
          ctx.filter = buildCanvasFilterString(adjustments);
          if (Math.abs(adjustments.straightenDeg) > 0.05) {
            const rad = (adjustments.straightenDeg * Math.PI) / 180;
            const zoom = Math.abs(Math.cos(rad)) + Math.abs(Math.sin(rad));
            ctx.translate(canvas.width / 2, canvas.height / 2);
            ctx.rotate(rad);
            ctx.scale(zoom, zoom);
            ctx.drawImage(img, -canvas.width / 2, -canvas.height / 2);
          } else {
            ctx.drawImage(img, 0, 0);
          }
          ctx.setTransform(1, 0, 0, 1, 0, 0);
          ctx.filter = 'none';
          if (adjustments.sharpen > 0.01) {
            const data = ctx.getImageData(0, 0, canvas.width, canvas.height);
            const sharpened = applySharpenKernelRgba(data.data, canvas.width, canvas.height, adjustments.sharpen);
            ctx.putImageData(new ImageData(new Uint8ClampedArray(sharpened), canvas.width, canvas.height), 0, 0);
          }
          const adjustedBlob = await new Promise<Blob | null>((res) => canvas.toBlob(res, 'image/png'));
          if (adjustedBlob) {
            inputBuffer = await adjustedBlob.arrayBuffer();
          }
        }
      }
      const { buffer, outcome: result } = await workerClient.transformImage(
        inputBuffer,
        activeFile.name,
        {
          targetFormat,
          quality,
          maxDimension: maxDimension > 0 ? maxDimension : undefined,
          stripMetadata,
          rotateDeg,
          flipH,
          flipV,
          crop: cropActive ? cropRect : undefined,
          redactions: redactions.length > 0
            ? redactions.map((r) => ({
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
                mode: r.mode,
                strength: r.strength
              }))
            : undefined
        },
        (percent, stage) => {
          progressPercent = percent;
          progressStage = stage;
        }
      );

      revokeUrl(outputPreviewUrl);
      outputBuffer = buffer;
      outcome = result;
      const outMime = result.actualMime ?? formatMeta.mime;
      const blob = new Blob([buffer], { type: outMime });
      outputPreviewUrl = URL.createObjectURL(blob);
      showDiffPreview = true;
      progressPercent = 100;
      progressStage = 'Complete';
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
    } finally {
      isProcessing = false;
    }
  }

  function downloadOutput() {
    if (!activeFile || !outputBuffer) return;
    const outMime = outcome?.actualMime ?? formatMeta.mime;
    const blob = new Blob([outputBuffer], { type: outMime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = buildImageOutputName(activeFile.name, actualFormat);
    a.click();
    URL.revokeObjectURL(url);
  }

  function enqueueBatchJob() {
    if (!activeFile) return;
    const suffix = editSummary ? ` [${editSummary}]` : '';
    batchQueue.enqueue([
      {
        fileName: activeFile.name,
        sizeBytes: activeFile.size,
        studioId: 'image',
        action: `Image -> ${formatMeta.label}${formatMeta.supportsQuality ? ` Q${quality}` : ''}${maxDimension > 0 ? ` <=${maxDimension}px` : ''}${suffix}`
      }
    ]);
  }
</script>

<div class="image-studio">
  {#if !activeFile}
    <div class="intake-shell">
      <FileDropZone onFilesInspected={handleFilesSelected} />
      <p class="intake-hint">
        Supports PNG, JPEG, WebP, GIF, BMP, and AVIF where browser codecs allow. All encoding runs locally inside a Web Worker with zero uploads.
      </p>
    </div>
  {:else}
    <div class="workspace-grid">
      <!-- Left: Controls -->
      <div class="controls-col">
        <div class="file-bar">
          <div class="file-icon">
            <UiIcon name="file" size={18} color="var(--ff-primary)" />
          </div>
          <div class="file-info">
            <span class="file-name">{activeFile.name}</span>
            <span class="file-meta">
              {formatBytes(activeFile.size)}
              {#if sourceWidth > 0 && sourceHeight > 0}
                &bull; {sourceWidth} &times; {sourceHeight} px
              {/if}
            </span>
          </div>
          <button type="button" class="secondary-btn" onclick={resetFile}>Change File</button>
        </div>

        <!-- Format Selection -->
        <section class="panel" aria-label="Target Format">
          <div class="panel-head">
            <h3 class="panel-title">Target Format</h3>
            <span class="badge-chip">OffscreenCanvas Worker</span>
          </div>
          <div class="format-grid">
            {#each Object.entries(IMAGE_FORMAT_META) as [key, meta]}
              {@const id = key as ImageTargetFormat}
              <button
                type="button"
                class="format-pill"
                class:active={targetFormat === id}
                onclick={() => (targetFormat = id)}
              >
                <span class="pill-label">{meta.label}</span>
                <span class="pill-ext">.{meta.ext}</span>
              </button>
            {/each}
          </div>
          <p class="panel-note">{formatMeta.note}</p>
        </section>

        <!-- Quality & SSIM Slider -->
        <section class="panel" aria-label="Quality and SSIM">
          <div class="panel-head">
            <h3 class="panel-title">Quality &amp; Perceptual Target</h3>
            <span class="value-chip">{formatMeta.supportsQuality ? `${quality}%` : 'Lossless'}</span>
          </div>
          <input
            type="range"
            class="slider"
            min="10"
            max="100"
            step="1"
            bind:value={quality}
            disabled={!formatMeta.supportsQuality}
            aria-label="Encoding Quality"
          />
          <div class="slider-meta">
            <span>Smaller file</span>
            <span class="ssim-hint">{qualityTargetHint}</span>
            <span>Higher fidelity</span>
          </div>
        </section>

        <!-- Crop, Rotate & Redaction Brush -->
        <section class="panel" aria-label="Crop, Rotate and Redaction">
          <div class="panel-head">
            <h3 class="panel-title">Crop, Rotate &amp; Redaction</h3>
            {#if editSummary}
              <button type="button" class="link-btn" onclick={resetEdits}>Reset Edits</button>
            {/if}
          </div>

          <div class="tool-row" role="group" aria-label="Canvas Tool">
            <button
              type="button"
              class="preset-btn"
              class:active={toolMode === 'none'}
              onclick={() => (toolMode = 'none')}
            >
              Inspect
            </button>
            <button
              type="button"
              class="preset-btn"
              class:active={toolMode === 'crop'}
              onclick={() => (toolMode = 'crop')}
            >
              Crop Box
            </button>
            <button
              type="button"
              class="preset-btn"
              class:active={toolMode === 'redact'}
              onclick={() => (toolMode = 'redact')}
            >
              Redact Brush
            </button>
          </div>

          <div class="tool-row" role="group" aria-label="Orientation Controls">
            <button type="button" class="preset-btn" onclick={() => rotateBy(-90)}>&#8634; -90&deg;</button>
            <button type="button" class="preset-btn" onclick={() => rotateBy(90)}>&#8635; +90&deg;</button>
            <button type="button" class="preset-btn" class:active={flipH} onclick={() => (flipH = !flipH)}>
              Flip H
            </button>
            <button type="button" class="preset-btn" class:active={flipV} onclick={() => (flipV = !flipV)}>
              Flip V
            </button>
          </div>

          <div class="preset-row" role="group" aria-label="Aspect Ratio Presets">
            {#each ASPECT_RATIO_PRESETS as preset}
              <button
                type="button"
                class="preset-btn"
                class:active={aspectPreset === preset.id}
                onclick={() => applyAspectPreset(preset.id)}
              >
                {preset.label}
              </button>
            {/each}
          </div>

          {#if toolMode === 'redact' || redactions.length > 0}
            <div class="redact-controls">
              <div class="tool-row">
                <button
                  type="button"
                  class="preset-btn"
                  class:active={redactionMode === 'pixelate'}
                  onclick={() => (redactionMode = 'pixelate')}
                >
                  Pixelate
                </button>
                <button
                  type="button"
                  class="preset-btn"
                  class:active={redactionMode === 'blur'}
                  onclick={() => (redactionMode = 'blur')}
                >
                  Blur
                </button>
                {#if redactions.length > 0}
                  <button
                    type="button"
                    class="preset-btn"
                    onclick={() => (redactions = redactions.slice(0, -1))}
                  >
                    Undo ({redactions.length})
                  </button>
                  <button type="button" class="preset-btn" onclick={() => (redactions = [])}>
                    Clear
                  </button>
                {/if}
              </div>
              <div class="custom-dim-row">
                <label for="redact-strength">Strength ({redactionStrength}px)</label>
                <input
                  id="redact-strength"
                  type="range"
                  class="slider"
                  min="6"
                  max="40"
                  step="2"
                  bind:value={redactionStrength}
                />
              </div>
            </div>
          {/if}

          <p class="panel-note">
            {#if toolMode === 'crop'}
              Drag directly on the image canvas to draw a custom crop rectangle.
            {:else if toolMode === 'redact'}
              Drag rectangles over sensitive areas to apply irreversible {redactionMode} redaction during export.
            {:else}
              Select <strong>Crop Box</strong> or <strong>Redact Brush</strong> to edit directly on the canvas.
            {/if}
          </p>
        </section>

        <!-- Color, Exposure, Sharpen & Straighten (20.4.1) -->
        <section class="panel" aria-label="Color Exposure and Straighten">
          <div class="panel-head">
            <h3 class="panel-title">Color, Exposure, Sharpen &amp; Straighten</h3>
            {#if adjustmentsActive}
              <button type="button" class="link-btn" onclick={() => (adjustments = { ...DEFAULT_IMAGE_ADJUSTMENTS })}>
                Reset
              </button>
            {/if}
          </div>
          <div class="custom-dim-row">
            <label for="img-straighten">Straighten ({adjustments.straightenDeg.toFixed(1)}&deg;)</label>
            <input id="img-straighten" type="range" class="slider" min="-15" max="15" step="0.5" bind:value={adjustments.straightenDeg} />
          </div>
          <div class="custom-dim-row">
            <label for="img-exposure">Exposure ({adjustments.exposureEv >= 0 ? '+' : ''}{adjustments.exposureEv.toFixed(2)} EV)</label>
            <input id="img-exposure" type="range" class="slider" min="-1" max="1" step="0.05" bind:value={adjustments.exposureEv} />
          </div>
          <div class="custom-dim-row">
            <label for="img-contrast">Contrast ({Math.round(adjustments.contrast * 100)}%)</label>
            <input id="img-contrast" type="range" class="slider" min="0.5" max="1.8" step="0.05" bind:value={adjustments.contrast} />
          </div>
          <div class="custom-dim-row">
            <label for="img-saturation">Saturation ({Math.round(adjustments.saturation * 100)}%)</label>
            <input id="img-saturation" type="range" class="slider" min="0" max="2" step="0.05" bind:value={adjustments.saturation} />
          </div>
          <div class="custom-dim-row">
            <label for="img-sharpen">Sharpen ({Math.round(adjustments.sharpen * 100)}%)</label>
            <input id="img-sharpen" type="range" class="slider" min="0" max="1" step="0.05" bind:value={adjustments.sharpen} />
          </div>
        </section>

        <!-- Resize & Resampling -->
        <section class="panel" aria-label="Resize Options">
          <div class="panel-head">
            <h3 class="panel-title">Resize (Max Bounding Edge)</h3>
            <span class="value-chip">{maxDimension > 0 ? `${maxDimension}px` : 'Original'}</span>
          </div>
          <div class="preset-row">
            {#each RESIZE_PRESETS as preset}
              <button
                type="button"
                class="preset-btn"
                class:active={maxDimension === preset.maxDimension}
                onclick={() => (maxDimension = preset.maxDimension)}
              >
                {preset.label}
              </button>
            {/each}
          </div>
          <div class="custom-dim-row">
            <label for="img-max-dim">Custom max px (0 = original)</label>
            <input
              id="img-max-dim"
              type="number"
              min="0"
              max="16384"
              step="16"
              bind:value={maxDimension}
            />
          </div>
          {#if sourceWidth > 0 && sourceHeight > 0}
            <p class="panel-note">
              Output dimensions:
              <strong>{projectedDims.width} &times; {projectedDims.height} px</strong>
              {projectedDims.resized ? ' (aspect ratio preserved, high-quality smoothing)' : ' (no scaling applied)'}
            </p>
          {/if}
          <p class="resample-note">
            Browser worker uses high-quality smoothing; desktop CLI uses SIMD Lanczos3 via <code>fast_image_resize</code>.
          </p>
        </section>

        <!-- Metadata / EXIF Strip -->
        <section class="panel" aria-label="Metadata Privacy">
          <label class="toggle-row">
            <input type="checkbox" bind:checked={stripMetadata} />
            <div class="toggle-copy">
              <span class="toggle-title">Strip EXIF, GPS &amp; Camera Metadata</span>
              <span class="toggle-desc">{describeMetadataPolicy(stripMetadata)}</span>
            </div>
          </label>
        </section>

        {#if errorMessage}
          <div class="error-banner" role="alert">
            <UiIcon name="alert" size={16} color="var(--ff-danger)" />
            <span>{errorMessage}</span>
          </div>
        {/if}

        <div class="action-row">
          <button type="button" class="primary-btn" disabled={isProcessing} onclick={runTransform}>
            <UiIcon name={isProcessing ? 'cpu' : 'sparkles'} size={16} />
            <span>{isProcessing ? `Processing ${progressPercent}%...` : `Convert to ${formatMeta.label}`}</span>
          </button>
          <button type="button" class="secondary-btn" onclick={enqueueBatchJob}>Queue Batch</button>
        </div>

        {#if isProcessing}
          <div class="progress-wrap" role="progressbar" aria-valuenow={progressPercent} aria-valuemin={0} aria-valuemax={100}>
            <div class="progress-track">
              <div class="progress-fill" style:width={`${progressPercent}%`}></div>
            </div>
            <span class="progress-label">{progressStage} ({progressPercent}%)</span>
          </div>
        {/if}
      </div>

      <!-- Right: Visual Preview & Outcome Telemetry -->
      <div class="preview-col">
        <div class="panel preview-card">
          <div class="panel-head">
            <h3 class="panel-title">
              {sourcePreviewUrl && outputPreviewUrl && outcome && showDiffPreview
                ? 'Before / After Split-Curtain Diff'
                : 'Interactive Edit Canvas'}
            </h3>
            <div class="head-actions">
              {#if sourcePreviewUrl && outputPreviewUrl && outcome}
                <button
                  type="button"
                  class="preset-btn"
                  class:active={showDiffPreview}
                  onclick={() => (showDiffPreview = true)}
                >
                  Diff
                </button>
                <button
                  type="button"
                  class="preset-btn"
                  class:active={!showDiffPreview}
                  onclick={() => (showDiffPreview = false)}
                >
                  Edit Canvas
                </button>
              {/if}
              {#if ssimBadge}
                <span class={`ssim-badge ${ssimBadge.tone}`}>
                  SSIM {ssimBadge.formatted} &bull; {ssimBadge.label}
                </span>
              {/if}
            </div>
          </div>

          {#if sourcePreviewUrl && outputPreviewUrl && outcome && showDiffPreview}
            <SplitCurtainDiff
              beforeSrc={sourcePreviewUrl}
              afterSrc={outputPreviewUrl}
              beforeLabel="Original"
              afterLabel={actualFormatMeta.label}
              beforeBytes={outcome.bytesIn}
              afterBytes={outcome.bytesOut}
              ssim={outcome.ssim}
              psnrDb={outcome.psnrDb}
            />
          {:else}
            <div class="compare-grid">
              <figure class="img-frame">
                <figcaption>
                  Source ({formatBytes(activeFile.size)})
                  {#if editSummary}
                    &bull; {editSummary}
                  {/if}
                </figcaption>
                {#if sourcePreviewUrl}
                  <!-- svelte-ignore a11y_no_static_element_interactions -->
                  <div
                    class="editor-stage"
                    class:crosshair={toolMode !== 'none'}
                    bind:this={editorStageEl}
                    onpointerdown={handleStagePointerDown}
                    onpointermove={handleStagePointerMove}
                    onpointerup={handleStagePointerUp}
                    onpointerleave={handleStagePointerUp}
                  >
                    <img
                      src={sourcePreviewUrl}
                      alt={`Source preview of ${activeFile.name}`}
                      draggable="false"
                      style:transform={cssTransform}
                      style:filter={cssFilter}
                    />
                    {#if cropActive}
                      <div
                        class="crop-overlay"
                        style:left={`${cropRect.x * 100}%`}
                        style:top={`${cropRect.y * 100}%`}
                        style:width={`${cropRect.width * 100}%`}
                        style:height={`${cropRect.height * 100}%`}
                      ></div>
                    {/if}
                    {#each redactions as box (box.id)}
                      <div
                        class={`redact-overlay ${box.mode}`}
                        style:left={`${box.x * 100}%`}
                        style:top={`${box.y * 100}%`}
                        style:width={`${box.width * 100}%`}
                        style:height={`${box.height * 100}%`}
                      >
                        <span>{box.mode === 'pixelate' ? 'PX' : 'BLUR'}</span>
                      </div>
                    {/each}
                    {#if draftRect}
                      <div
                        class={toolMode === 'crop' ? 'crop-overlay draft' : 'redact-overlay draft'}
                        style:left={`${draftRect.x * 100}%`}
                        style:top={`${draftRect.y * 100}%`}
                        style:width={`${draftRect.width * 100}%`}
                        style:height={`${draftRect.height * 100}%`}
                      ></div>
                    {/if}
                  </div>
                {/if}
              </figure>
            </div>
          {/if}
        </div>

        {#if outcome}
          <div class="panel outcome-card" class:noop={outcome.isNoop}>
            <div class="outcome-head">
              <UiIcon
                name={outcome.isNoop ? 'alert' : 'check'}
                size={18}
                color={outcome.isNoop ? 'var(--ff-warning)' : 'var(--ff-success)'}
              />
              <h3 class="panel-title">
                {outcome.isNoop ? 'No Size Reduction / Fallback Retained' : 'Image Transform Complete'}
              </h3>
            </div>

            {#if outcome.encoderFallbackNote}
              <p class="fallback-note" role="status">{outcome.encoderFallbackNote}</p>
            {/if}

            <div class="stats-grid">
              <div class="stat">
                <span class="stat-label">Input</span>
                <span class="stat-val">{formatBytes(outcome.bytesIn)}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Output</span>
                <span class="stat-val success">{formatBytes(outcome.bytesOut)}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Delta</span>
                <span class="stat-val">{savingsPercent >= 0 ? `-${savingsPercent}%` : `+${Math.abs(savingsPercent)}%`}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Time</span>
                <span class="stat-val">{outcome.durationMs} ms</span>
              </div>
            </div>

            {#if outcome.isNoop}
              <p class="panel-note">
                Output was not smaller than the input (or <code>OffscreenCanvas</code> is unavailable in this environment). Original image bytes were preserved safely.
              </p>
            {/if}

            <div class="action-row">
              <button type="button" class="primary-btn" onclick={downloadOutput}>
                <UiIcon name="upload" size={16} />
                <span>Download {actualFormatMeta.label}</span>
              </button>
            </div>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .image-studio {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .intake-shell {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .intake-hint {
    font-size: 0.82rem;
    color: var(--ff-text-muted);
    margin: 0;
  }

  .workspace-grid {
    display: grid;
    grid-template-columns: minmax(320px, 440px) minmax(0, 1fr);
    gap: 20px;
    align-items: start;
  }

  @media (max-width: 960px) {
    .workspace-grid {
      grid-template-columns: 1fr;
    }
  }

  .controls-col,
  .preview-col {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .file-bar,
  .panel {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    padding: 14px 16px;
  }

  .file-bar {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .file-icon {
    width: 36px;
    height: 36px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .file-info {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }

  .file-name {
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .file-meta {
    font-size: 0.78rem;
    color: var(--ff-text-muted);
  }

  .panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .panel-title {
    margin: 0;
    font-size: 0.92rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .badge-chip,
  .value-chip {
    font-size: 0.72rem;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-elevated);
    color: var(--ff-primary);
    border: 1px solid var(--ff-border);
  }

  .format-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 8px;
  }

  @media (max-width: 520px) {
    .format-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  .tool-row,
  .head-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .redact-controls {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .link-btn {
    background: transparent;
    border: none;
    color: var(--ff-primary);
    font-size: 0.74rem;
    font-weight: 600;
    cursor: pointer;
    padding: 0;
  }

  .editor-stage {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    border-radius: 4px;
    background: repeating-conic-gradient(rgba(128, 128, 128, 0.14) 0% 25%, transparent 0% 50%) 50% / 16px 16px;
    user-select: none;
  }

  .editor-stage.crosshair {
    cursor: crosshair;
  }

  .editor-stage img {
    display: block;
    width: 100%;
    max-height: 380px;
    object-fit: contain;
    transition: transform 160ms ease;
    pointer-events: none;
  }

  .crop-overlay {
    position: absolute;
    border: 2px dashed var(--ff-primary);
    box-shadow: 0 0 0 9999px rgba(2, 6, 23, 0.45);
    pointer-events: none;
  }

  .crop-overlay.draft {
    border-style: solid;
  }

  .redact-overlay {
    position: absolute;
    border: 1.5px solid var(--ff-warning);
    background: rgba(245, 158, 11, 0.25);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.65rem;
    font-weight: 800;
    color: #fff;
    pointer-events: none;
  }

  .redact-overlay.blur {
    backdrop-filter: blur(6px);
    background: rgba(14, 165, 233, 0.2);
    border-color: var(--ff-primary);
  }

  .redact-overlay.pixelate {
    background: repeating-conic-gradient(rgba(245, 158, 11, 0.35) 0% 25%, rgba(15, 23, 42, 0.35) 0% 50%) 0 0 / 8px 8px;
  }

  .fallback-note {
    margin: 0;
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-warning);
    color: var(--ff-warning);
    font-size: 0.78rem;
    line-height: 1.35;
  }

  .format-pill,
  .preset-btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    cursor: pointer;
    font-size: 0.82rem;
    font-weight: 600;
  }

  .format-pill.active,
  .preset-btn.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
    background: color-mix(in srgb, var(--ff-primary) 12%, transparent);
  }

  .pill-ext {
    font-size: 0.7rem;
    font-weight: 400;
    color: var(--ff-text-muted);
  }

  .slider {
    width: 100%;
    accent-color: var(--ff-primary);
  }

  .slider-meta {
    display: flex;
    justify-content: space-between;
    font-size: 0.74rem;
    color: var(--ff-text-muted);
    gap: 8px;
  }

  .ssim-hint {
    color: var(--ff-text-secondary);
    font-weight: 500;
    text-align: center;
  }

  .preset-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .preset-btn {
    flex-direction: row;
    padding: 6px 10px;
    font-size: 0.76rem;
  }

  .custom-dim-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
  }

  .custom-dim-row input {
    width: 100px;
    padding: 5px 8px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
  }

  .panel-note,
  .resample-note {
    margin: 0;
    font-size: 0.78rem;
    color: var(--ff-text-muted);
    line-height: 1.4;
  }

  .toggle-row {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    cursor: pointer;
  }

  .toggle-row input {
    margin-top: 3px;
    accent-color: var(--ff-primary);
  }

  .toggle-copy {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .toggle-title {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .toggle-desc {
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .action-row {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }

  .primary-btn,
  .secondary-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.84rem;
    font-weight: 600;
    padding: 9px 14px;
    cursor: pointer;
  }

  .primary-btn {
    flex: 1;
    border: none;
    background: var(--ff-primary);
    color: #020617;
  }

  .primary-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .secondary-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
  }

  .progress-wrap {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .progress-track {
    height: 6px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-elevated);
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: var(--ff-primary);
    transition: width 150ms ease;
  }

  .progress-label {
    font-size: 0.74rem;
    color: var(--ff-text-muted);
  }

  .error-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-danger);
    color: var(--ff-danger);
    font-size: 0.82rem;
  }

  .compare-grid {
    display: grid;
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .compare-grid.dual {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  @media (max-width: 640px) {
    .compare-grid.dual {
      grid-template-columns: 1fr;
    }
  }

  .img-frame {
    margin: 0;
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .img-frame figcaption {
    font-size: 0.76rem;
    color: var(--ff-text-secondary);
    font-weight: 500;
  }

  .img-frame img {
    width: 100%;
    max-height: 360px;
    object-fit: contain;
    border-radius: 4px;
    background: repeating-conic-gradient(rgba(128, 128, 128, 0.14) 0% 25%, transparent 0% 50%) 50% / 16px 16px;
  }

  .ssim-badge {
    font-size: 0.74rem;
    font-weight: 700;
    padding: 3px 9px;
    border-radius: var(--ff-radius-full);
    border: 1px solid currentColor;
  }

  .ssim-badge.success {
    color: var(--ff-success);
  }
  .ssim-badge.primary {
    color: var(--ff-primary);
  }
  .ssim-badge.warning {
    color: var(--ff-warning);
  }
  .ssim-badge.danger {
    color: var(--ff-danger);
  }

  .outcome-card.noop {
    border-color: var(--ff-warning);
  }

  .outcome-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
  }

  @media (max-width: 600px) {
    .stats-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
  }

  .stat-label {
    font-size: 0.72rem;
    color: var(--ff-text-muted);
  }

  .stat-val {
    font-size: 0.9rem;
    font-weight: 700;
    color: var(--ff-text-primary);
  }

  .stat-val.success {
    color: var(--ff-success);
  }
</style>
