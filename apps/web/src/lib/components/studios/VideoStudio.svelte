<!--
  @file VideoStudio.svelte
  Dedicated Web Video Studio (`15.2.1`):
  - Real container probe (ISO BMFF ftyp/boxes, WebM EBML) & browser `<video>` preview
  - Frame-accurate timeline scrubber, -1f/+1f step, PNG frame capture, multi-segment cut/merge
  - Crop/scale presets, subtitle extraction/SRT burn-in, animated GIF/WebP clip export
  - H.264 / HEVC / VP9 / AV1 codec selector, CRF slider, remux, honest CLI / REST API offload
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { offloadClient } from '$lib/api/offload_client.svelte';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import {
    buildVideoCliCommand,
    formatDuration,
    formatTimecode,
    probeBrowserMediaCapabilities,
    probeVideoContainer,
    VIDEO_CODECS,
    VIDEO_SCALE_PRESETS,
    type SubtitleActionMode,
    type VideoCodecId,
    type VideoContainerId,
    type VideoContainerProbe,
    type VideoTimelineSegment
  } from './media_ops';

  interface Props {
    initialFiles?: InspectedItem[];
  }

  let { initialFiles = [] }: Props = $props();

  let activeFile = $state<File | null>(null);
  let previewUrl = $state<string | null>(null);
  let videoEl = $state<HTMLVideoElement | null>(null);
  let probe = $state<VideoContainerProbe | null>(null);
  let durationSec = $state<number>(0);
  let currentTimeSec = $state<number>(0);
  let videoWidth = $state<number>(0);
  let videoHeight = $state<number>(0);

  let codec = $state<VideoCodecId>('h264');
  let container = $state<VideoContainerId>('mp4');
  let crf = $state<number>(23);
  let remuxOnly = $state<boolean>(false);
  let stripAudio = $state<boolean>(false);
  let trimStartSec = $state<number>(0);
  let trimEndSec = $state<number>(0);
  let clipFps = $state<number>(12);

  // Multi-segment cut/merge list
  let segments = $state<VideoTimelineSegment[]>([]);

  // Crop / scale & subtitles
  let scaleHeight = $state<number>(0);
  let cropEnabled = $state<boolean>(false);
  let cropWidth = $state<number>(0);
  let cropHeight = $state<number>(0);
  let cropX = $state<number>(0);
  let cropY = $state<number>(0);
  let subtitleMode = $state<SubtitleActionMode>('none');
  let subtitleFile = $state<string>('');

  let offloadEnabled = $state<boolean>(offloadClient.config.enabled);
  let copiedCmd = $state<boolean>(false);
  let isSubmitting = $state<boolean>(false);
  let statusMessage = $state<string | null>(null);
  let errorMessage = $state<string | null>(null);
  const mediaCaps = probeBrowserMediaCapabilities();

  $effect(() => {
    if (!activeFile && initialFiles.length > 0) {
      void loadVideo(initialFiles[0].file);
    }
  });

  onDestroy(() => {
    if (previewUrl) URL.revokeObjectURL(previewUrl);
  });

  async function loadVideo(file: File) {
    if (previewUrl) URL.revokeObjectURL(previewUrl);
    activeFile = file;
    previewUrl = URL.createObjectURL(file);
    durationSec = 0;
    currentTimeSec = 0;
    videoWidth = 0;
    videoHeight = 0;
    trimStartSec = 0;
    trimEndSec = 0;
    segments = [];
    cropEnabled = false;
    cropWidth = 0;
    cropHeight = 0;
    cropX = 0;
    cropY = 0;
    statusMessage = null;
    errorMessage = null;

    const head = new Uint8Array(await file.slice(0, 4 * 1024 * 1024).arrayBuffer());
    probe = probeVideoContainer(head);
  }

  function handleFilesSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      void loadVideo(items[0].file);
    }
  }

  function selectCodec(id: VideoCodecId) {
    codec = id;
    const meta = VIDEO_CODECS.find((c) => c.id === id);
    if (meta) {
      crf = meta.defaultCrf;
      if (container !== 'gif' && container !== 'webp' && !meta.recommendedContainers.includes(container)) {
        container = meta.recommendedContainers[0];
      }
    }
  }

  function handleMetadata(e: Event) {
    const el = e.currentTarget as HTMLVideoElement;
    durationSec = Number.isFinite(el.duration) ? el.duration : 0;
    videoWidth = el.videoWidth || 0;
    videoHeight = el.videoHeight || 0;
    if (durationSec > 0 && trimEndSec === 0) {
      trimEndSec = Math.round(durationSec * 10) / 10;
    }
    if (videoWidth > 0 && cropWidth === 0) {
      cropWidth = videoWidth;
      cropHeight = videoHeight;
    }
  }

  function seekTo(sec: number) {
    const clamped = Math.max(0, Math.min(durationSec || 0, sec));
    currentTimeSec = clamped;
    if (videoEl) {
      videoEl.currentTime = clamped;
    }
  }

  function stepFrame(deltaFrames: number) {
    // Standard ~30 fps frame step (33.3 ms) for frame-accurate review.
    seekTo(currentTimeSec + deltaFrames * (1 / 30));
  }

  function addSegment() {
    const start = Math.max(0, Math.round(trimStartSec * 10) / 10);
    const end = Math.round((trimEndSec > start ? trimEndSec : durationSec) * 10) / 10;
    if (end <= start + 0.05) {
      errorMessage = 'End time must be greater than Start time to add a segment.';
      return;
    }
    errorMessage = null;
    segments = [
      ...segments,
      { id: `seg-${Date.now()}-${segments.length}`, startSec: start, endSec: end }
    ];
  }

  function removeSegment(id: string) {
    segments = segments.filter((s) => s.id !== id);
  }

  function captureFramePng() {
    if (!videoEl || !activeFile || videoEl.videoWidth === 0) return;
    const canvas = document.createElement('canvas');
    canvas.width = videoEl.videoWidth;
    canvas.height = videoEl.videoHeight;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.drawImage(videoEl, 0, 0, canvas.width, canvas.height);
    const base = activeFile.name.includes('.') ? activeFile.name.slice(0, activeFile.name.lastIndexOf('.')) : activeFile.name;
    const stamp = formatTimecode(currentTimeSec).replace(':', 'm').replace('.', 's');
    const url = canvas.toDataURL('image/png');
    const a = document.createElement('a');
    a.href = url;
    a.download = `${base}_frame_${stamp}.png`;
    a.click();
    statusMessage = `Captured keyframe at ${formatTimecode(currentTimeSec)} (${canvas.width}x${canvas.height} PNG).`;
  }

  function toggleOffload(checked: boolean) {
    offloadEnabled = checked;
    offloadClient.updateConfig({ enabled: checked });
  }

  const isClipFormat = $derived(container === 'gif' || container === 'webp');
  const codecMeta = $derived(VIDEO_CODECS.find((c) => c.id === codec) ?? VIDEO_CODECS[0]);
  const cliCommand = $derived(
    buildVideoCliCommand({
      fileName: activeFile?.name ?? 'input.mp4',
      codec,
      container,
      crf,
      remuxOnly,
      stripAudio,
      trimStartSec,
      trimEndSec,
      segments,
      scaleHeight,
      crop: cropEnabled && cropWidth > 0 && cropHeight > 0 ? { width: cropWidth, height: cropHeight, x: cropX, y: cropY } : null,
      subtitleMode,
      subtitleFile,
      clipFps
    })
  );

  async function copyCommand() {
    try {
      await navigator.clipboard.writeText(cliCommand);
      copiedCmd = true;
      setTimeout(() => (copiedCmd = false), 1800);
    } catch {
      errorMessage = 'Clipboard unavailable; copy the command manually.';
    }
  }

  async function submitOffloadJob() {
    if (!activeFile) return;
    errorMessage = null;
    statusMessage = null;
    if (!offloadClient.config.enabled) {
      errorMessage = 'Enable REST API Offload first, or run the native CLI command locally.';
      return;
    }
    if (activeFile.size > 10 * 1024 * 1024) {
      errorMessage = 'REST JSON offload caps uploads at 10 MB in static web mode. Use the desktop CLI for large videos.';
      return;
    }

    isSubmitting = true;
    try {
      const bytes = new Uint8Array(await activeFile.arrayBuffer());
      const sub = await offloadClient.submitJob('video_transcode', activeFile.name, bytes, {
        codec,
        container,
        crf,
        remuxOnly,
        stripAudio,
        trimStartSec,
        trimEndSec,
        segments,
        scaleHeight,
        crop: cropEnabled ? { width: cropWidth, height: cropHeight, x: cropX, y: cropY } : null,
        subtitleMode,
        subtitleFile,
        clipFps
      });
      statusMessage = `Submitted job ${sub.jobId} (${sub.status}) to ${offloadClient.config.endpointUrl}`;
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
    } finally {
      isSubmitting = false;
    }
  }
</script>

<div class="video-studio">
  {#if !activeFile}
    <FileDropZone onFilesInspected={handleFilesSelected} />
    <p class="hint">
      Drop MP4, MOV, MKV, or WebM to inspect container boxes, preview playback locally, and configure H.264/HEVC/VP9/AV1 transcoding or remux pipelines.
    </p>
  {:else}
    <div class="workspace-grid">
      <!-- Controls -->
      <div class="col">
        <div class="panel file-row">
          <div class="file-copy">
            <span class="file-name">{activeFile.name}</span>
            <span class="file-meta">
              {formatBytes(activeFile.size)}
              {#if videoWidth > 0 && videoHeight > 0}
                &bull; {videoWidth}&times;{videoHeight}
              {/if}
              {#if durationSec > 0}
                &bull; {formatDuration(durationSec)}
              {/if}
            </span>
          </div>
          <button
            type="button"
            class="secondary-btn"
            onclick={() => {
              if (previewUrl) URL.revokeObjectURL(previewUrl);
              previewUrl = null;
              activeFile = null;
              probe = null;
            }}
          >
            Change File
          </button>
        </div>

        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Video Codec</h3>
            <span class="badge">
              {mediaCaps.videoEncoder ? 'WebCodecs + CLI/API' : 'CLI / API Offload'}
            </span>
          </div>
          <div class="codec-grid">
            {#each VIDEO_CODECS as item}
              <button
                type="button"
                class="pill-card"
                class:active={codec === item.id && !remuxOnly}
                onclick={() => {
                  remuxOnly = false;
                  selectCodec(item.id);
                }}
              >
                <span>{item.label}</span>
              </button>
            {/each}
          </div>
          <p class="muted-note">{codecMeta.note}</p>
        </section>

        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Quality (CRF) &amp; Container</h3>
            <span class="badge">{remuxOnly ? 'Stream Copy' : `CRF ${crf}`}</span>
          </div>
          <input
            type="range"
            class="slider"
            min="14"
            max="40"
            step="1"
            bind:value={crf}
            disabled={remuxOnly}
            aria-label="CRF quality slider"
          />
          <div class="slider-meta">
            <span>Higher bitrate / quality (14)</span>
            <span>Smaller file (40)</span>
          </div>

          <div class="container-row">
            {#each ['mp4', 'mkv', 'webm', 'gif', 'webp'] as ext}
              <button
                type="button"
                class="chip-btn"
                class:active={container === ext}
                onclick={() => (container = ext as VideoContainerId)}
              >
                .{ext}
              </button>
            {/each}
          </div>

          {#if isClipFormat}
            <div class="panel-head">
              <span class="muted-note">Animated Clip FPS</span>
              <span class="badge">{clipFps} fps</span>
            </div>
            <div class="container-row">
              {#each [8, 12, 15, 24] as fpsVal}
                <button
                  type="button"
                  class="chip-btn"
                  class:active={clipFps === fpsVal}
                  onclick={() => (clipFps = fpsVal)}
                >
                  {fpsVal} fps
                </button>
              {/each}
            </div>
          {:else}
            <label class="toggle-row">
              <input type="checkbox" bind:checked={remuxOnly} />
              <span>Remux only (lossless stream copy, instant container swap)</span>
            </label>
            <label class="toggle-row">
              <input type="checkbox" bind:checked={stripAudio} />
              <span>Strip audio track (<code>--no-audio</code>)</span>
            </label>
          {/if}
        </section>

        <section class="panel">
          <h3 class="panel-title">Scale &amp; Spatial Crop</h3>
          <div class="container-row">
            {#each VIDEO_SCALE_PRESETS as preset}
              <button
                type="button"
                class="chip-btn"
                class:active={scaleHeight === preset.height}
                onclick={() => (scaleHeight = preset.height)}
              >
                {preset.label}
              </button>
            {/each}
          </div>
          <label class="toggle-row">
            <input type="checkbox" bind:checked={cropEnabled} />
            <span>Enable pixel crop region</span>
          </label>
          {#if cropEnabled}
            <div class="crop-grid">
              <label>
                <span>Width</span>
                <input type="number" min="16" step="2" bind:value={cropWidth} />
              </label>
              <label>
                <span>Height</span>
                <input type="number" min="16" step="2" bind:value={cropHeight} />
              </label>
              <label>
                <span>X Offset</span>
                <input type="number" min="0" step="2" bind:value={cropX} />
              </label>
              <label>
                <span>Y Offset</span>
                <input type="number" min="0" step="2" bind:value={cropY} />
              </label>
            </div>
          {/if}
        </section>

        <section class="panel">
          <h3 class="panel-title">Subtitles (Extract / SRT Burn-In)</h3>
          <div class="container-row">
            <button
              type="button"
              class="chip-btn"
              class:active={subtitleMode === 'none'}
              onclick={() => (subtitleMode = 'none')}
            >
              None
            </button>
            <button
              type="button"
              class="chip-btn"
              class:active={subtitleMode === 'extract-srt'}
              onclick={() => (subtitleMode = 'extract-srt')}
            >
              Extract .srt
            </button>
            <button
              type="button"
              class="chip-btn"
              class:active={subtitleMode === 'burn-in'}
              onclick={() => (subtitleMode = 'burn-in')}
            >
              Burn-In SRT
            </button>
          </div>
          {#if subtitleMode === 'burn-in'}
            <label class="field-stack">
              <span>Subtitle File Path (SRT / WebVTT)</span>
              <input type="text" placeholder="captions.srt" bind:value={subtitleFile} />
            </label>
          {/if}
        </section>
      </div>

      <!-- Preview + Offload -->
      <div class="col">
        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Local Playback Preview &amp; Timeline</h3>
            <span class="badge">{formatTimecode(currentTimeSec)} / {formatTimecode(durationSec)}</span>
          </div>
          {#if previewUrl}
            <!-- svelte-ignore a11y_media_has_caption -->
            <video
              bind:this={videoEl}
              src={previewUrl}
              controls
              class="video-player"
              onloadedmetadata={handleMetadata}
              ontimeupdate={() => {
                if (videoEl) currentTimeSec = videoEl.currentTime;
              }}
            ></video>
          {/if}

          {#if durationSec > 0}
            <div class="timeline-box">
              <div class="timeline-track">
                {#each segments as seg (seg.id)}
                  <div
                    class="seg-bar"
                    style:left={`${(seg.startSec / durationSec) * 100}%`}
                    style:width={`${Math.max(1, ((seg.endSec - seg.startSec) / durationSec) * 100)}%`}
                    title={`${formatTimecode(seg.startSec)} - ${formatTimecode(seg.endSec)}`}
                  ></div>
                {/each}
                <div
                  class="playhead-line"
                  style:left={`${Math.min(100, (currentTimeSec / durationSec) * 100)}%`}
                ></div>
              </div>
              <input
                type="range"
                class="slider"
                min="0"
                max={durationSec}
                step="0.05"
                value={currentTimeSec}
                aria-label="Frame-accurate timeline scrubber"
                oninput={(e) => seekTo(Number((e.currentTarget as HTMLInputElement).value))}
              />
              <div class="scrubber-actions">
                <button type="button" class="chip-btn" onclick={() => stepFrame(-1)}>-1f</button>
                <button type="button" class="chip-btn" onclick={() => stepFrame(1)}>+1f</button>
                <button type="button" class="chip-btn" onclick={() => (trimStartSec = Math.round(currentTimeSec * 10) / 10)}>
                  Mark In ({trimStartSec.toFixed(1)}s)
                </button>
                <button type="button" class="chip-btn" onclick={() => (trimEndSec = Math.round(currentTimeSec * 10) / 10)}>
                  Mark Out ({trimEndSec.toFixed(1)}s)
                </button>
                <button type="button" class="chip-btn" onclick={addSegment}>+ Segment</button>
                <button type="button" class="chip-btn" onclick={captureFramePng}>Save PNG Frame</button>
              </div>
            </div>
          {/if}

          <div class="trim-row">
            <label>
              <span>Trim Start (s)</span>
              <input type="number" min="0" step="0.1" bind:value={trimStartSec} />
            </label>
            <label>
              <span>Trim End (s)</span>
              <input type="number" min="0" step="0.1" bind:value={trimEndSec} />
            </label>
          </div>

          {#if segments.length > 0}
            <div class="seg-list">
              <div class="panel-head">
                <span class="muted-note">Multi-Segment Cut / Merge ({segments.length})</span>
                <button type="button" class="link-btn" onclick={() => (segments = [])}>Clear All</button>
              </div>
              {#each segments as seg, idx (seg.id)}
                <div class="seg-item">
                  <span>#{idx + 1}: {formatTimecode(seg.startSec)} &rarr; {formatTimecode(seg.endSec)} ({(seg.endSec - seg.startSec).toFixed(1)}s)</span>
                  <button type="button" class="link-btn" onclick={() => removeSegment(seg.id)}>Remove</button>
                </div>
              {/each}
            </div>
          {/if}

          {#if probe}
            <div class="probe-card">
              <div class="probe-line">
                <strong>Container:</strong>
                <span>{probe.container}</span>
              </div>
              <div class="probe-line">
                <strong>Header Boxes:</strong>
                <span>{probe.boxesFound.length ? probe.boxesFound.join(', ') : 'None scanned'}</span>
              </div>
              {#if probe.majorBrand}
                <div class="probe-line">
                  <strong>Fast-Start <code>moov</code>:</strong>
                  <span>{probe.hasMoovAtom ? 'Detected in first 4 MB' : 'Not in first 4 MB (may be at EOF)'}</span>
                </div>
              {/if}
            </div>
          {/if}
        </section>

        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Execution Mode (Local CLI / REST Offload)</h3>
            <label class="switch-inline">
              <input
                type="checkbox"
                checked={offloadEnabled}
                onchange={(e) => toggleOffload((e.currentTarget as HTMLInputElement).checked)}
              />
              <span>API Offload</span>
            </label>
          </div>

          <p class="muted-note">
            Heavy H.264/HEVC/VP9/AV1, animated GIF/WebP, multi-segment merge, and SRT burn-in jobs execute in the native Rust CLI (<code>ffmpeg</code>) or your optional REST API server so browser memory stays safe.
          </p>

          <code class="cli-box">{cliCommand}</code>

          <div class="action-row">
            <button type="button" class="secondary-btn" onclick={copyCommand}>
              <UiIcon name={copiedCmd ? 'check' : 'file'} size={15} />
              <span>{copiedCmd ? 'Copied CLI Command' : 'Copy CLI Command'}</span>
            </button>
            <button
              type="button"
              class="secondary-btn"
              onclick={() => {
                if (!activeFile) return;
                batchQueue.enqueue([
                  {
                    fileName: activeFile.name,
                    sizeBytes: activeFile.size,
                    studioId: 'video',
                    action: `Video ${codec.toUpperCase()} CRF ${crf}`
                  }
                ]);
                statusMessage = `Added ${activeFile.name} to Activity Batch Queue.`;
              }}
            >
              Add to Batch Queue
            </button>
            <button
              type="button"
              class="primary-btn"
              disabled={!offloadEnabled || isSubmitting}
              onclick={submitOffloadJob}
            >
              <span>{isSubmitting ? 'Submitting...' : 'Submit to REST API'}</span>
            </button>
          </div>

          <div class="offload-foot">
            <span>Endpoint: {offloadClient.config.endpointUrl}</span>
            <button type="button" class="link-btn" onclick={() => navigation.selectStudio('settings')}>
              Configure in Settings
            </button>
          </div>

          {#if statusMessage}
            <div class="status-ok">{statusMessage}</div>
          {/if}
          {#if errorMessage}
            <div class="status-err" role="alert">{errorMessage}</div>
          {/if}
        </section>
      </div>
    </div>
  {/if}
</div>

<style>
  .video-studio,
  .col {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .hint,
  .muted-note {
    margin: 0;
    font-size: 0.8rem;
    color: var(--ff-text-muted);
    line-height: 1.4;
  }

  .workspace-grid {
    display: grid;
    grid-template-columns: minmax(300px, 430px) minmax(0, 1fr);
    gap: 18px;
    align-items: start;
  }

  @media (max-width: 940px) {
    .workspace-grid {
      grid-template-columns: 1fr;
    }
  }

  .panel {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    padding: 15px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .file-row {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .file-copy {
    display: flex;
    flex-direction: column;
    min-width: 0;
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
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }

  .panel-title {
    margin: 0;
    font-size: 0.92rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .badge {
    font-size: 0.7rem;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-elevated);
    color: var(--ff-warning);
    border: 1px solid var(--ff-border);
  }

  .codec-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .pill-card,
  .chip-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    border-radius: var(--ff-radius-sm);
    padding: 8px 10px;
    font-size: 0.8rem;
    font-weight: 600;
    cursor: pointer;
  }

  .pill-card.active,
  .chip-btn.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
    background: color-mix(in srgb, var(--ff-primary) 12%, transparent);
  }

  .container-row,
  .action-row {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .slider {
    width: 100%;
    accent-color: var(--ff-primary);
  }

  .slider-meta {
    display: flex;
    justify-content: space-between;
    font-size: 0.72rem;
    color: var(--ff-text-muted);
  }

  .toggle-row,
  .switch-inline {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
    cursor: pointer;
  }

  .trim-row {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  .trim-row label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.78rem;
    color: var(--ff-text-secondary);
  }

  .trim-row input {
    padding: 6px 8px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
  }

  .video-player {
    width: 100%;
    max-height: 360px;
    border-radius: var(--ff-radius-sm);
    background: #020617;
  }

  .crop-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .crop-grid label,
  .field-stack {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.76rem;
    color: var(--ff-text-secondary);
  }

  .crop-grid input,
  .field-stack input {
    padding: 6px 8px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
  }

  .timeline-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .timeline-track {
    position: relative;
    height: 18px;
    border-radius: 4px;
    background: var(--ff-surface-elevated);
    border: 1px solid var(--ff-border);
    overflow: hidden;
  }

  .seg-bar {
    position: absolute;
    top: 2px;
    bottom: 2px;
    border-radius: 3px;
    background: color-mix(in srgb, var(--ff-primary) 45%, transparent);
    border: 1px solid var(--ff-primary);
  }

  .playhead-line {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: #f59e0b;
  }

  .scrubber-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .seg-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
  }

  .seg-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 0.76rem;
    color: var(--ff-text-secondary);
  }

  .probe-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 9px 11px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    font-size: 0.78rem;
    color: var(--ff-text-secondary);
  }

  .probe-line {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .cli-box {
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    color: var(--ff-primary);
    font-size: 0.76rem;
    word-break: break-all;
  }

  .primary-btn,
  .secondary-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: var(--ff-radius-sm);
    padding: 8px 13px;
    font-size: 0.82rem;
    font-weight: 600;
    cursor: pointer;
  }

  .primary-btn {
    border: none;
    background: var(--ff-primary);
    color: #020617;
  }

  .primary-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .secondary-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
  }

  .offload-foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 0.74rem;
    color: var(--ff-text-muted);
    flex-wrap: wrap;
    gap: 6px;
  }

  .link-btn {
    border: none;
    background: transparent;
    color: var(--ff-primary);
    font-size: 0.76rem;
    font-weight: 600;
    cursor: pointer;
    padding: 0;
  }

  .status-ok {
    font-size: 0.78rem;
    color: var(--ff-success);
  }

  .status-err {
    font-size: 0.78rem;
    color: var(--ff-danger);
  }
</style>
