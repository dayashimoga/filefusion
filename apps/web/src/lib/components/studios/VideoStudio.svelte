<!--
  @file VideoStudio.svelte
  Dedicated Web Video Studio (`15.2.2`):
  - Real container probe (ISO BMFF `ftyp`/boxes, WebM EBML) & browser `<video>` preview
  - H.264 / HEVC / VP9 / AV1 codec selector, CRF slider, remux (`copy`), trim range, strip audio
  - Honest REST API offload toggle (`offloadClient`) & copyable native CLI command
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { offloadClient } from '$lib/api/offload_client.svelte';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import {
    buildVideoCliCommand,
    formatDuration,
    probeVideoContainer,
    VIDEO_CODECS,
    type VideoCodecId,
    type VideoContainerId,
    type VideoContainerProbe
  } from './media_ops';

  interface Props {
    initialFiles?: InspectedItem[];
  }

  let { initialFiles = [] }: Props = $props();

  let activeFile = $state<File | null>(null);
  let previewUrl = $state<string | null>(null);
  let probe = $state<VideoContainerProbe | null>(null);
  let durationSec = $state<number>(0);
  let videoWidth = $state<number>(0);
  let videoHeight = $state<number>(0);

  let codec = $state<VideoCodecId>('h264');
  let container = $state<VideoContainerId>('mp4');
  let crf = $state<number>(23);
  let remuxOnly = $state<boolean>(false);
  let stripAudio = $state<boolean>(false);
  let trimStartSec = $state<number>(0);
  let trimEndSec = $state<number>(0);

  let offloadEnabled = $state<boolean>(offloadClient.config.enabled);
  let copiedCmd = $state<boolean>(false);
  let isSubmitting = $state<boolean>(false);
  let statusMessage = $state<string | null>(null);
  let errorMessage = $state<string | null>(null);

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
    videoWidth = 0;
    videoHeight = 0;
    trimStartSec = 0;
    trimEndSec = 0;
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
      if (!meta.recommendedContainers.includes(container)) {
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
  }

  function toggleOffload(checked: boolean) {
    offloadEnabled = checked;
    offloadClient.updateConfig({ enabled: checked });
  }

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
      trimEndSec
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
        trimEndSec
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
            <span class="badge">CLI / API Offload</span>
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
            {#each ['mp4', 'mkv', 'webm'] as ext}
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

          <label class="toggle-row">
            <input type="checkbox" bind:checked={remuxOnly} />
            <span>Remux only (lossless stream copy, instant container swap)</span>
          </label>
          <label class="toggle-row">
            <input type="checkbox" bind:checked={stripAudio} />
            <span>Strip audio track (`--no-audio`)</span>
          </label>
        </section>

        <section class="panel">
          <h3 class="panel-title">Trim Range (seconds)</h3>
          <div class="trim-row">
            <label>
              <span>Start</span>
              <input type="number" min="0" step="0.5" bind:value={trimStartSec} />
            </label>
            <label>
              <span>End</span>
              <input type="number" min="0" step="0.5" bind:value={trimEndSec} />
            </label>
          </div>
        </section>
      </div>

      <!-- Preview + Offload -->
      <div class="col">
        <section class="panel">
          <h3 class="panel-title">Local Playback Preview</h3>
          {#if previewUrl}
            <!-- svelte-ignore a11y_media_has_caption -->
            <video src={previewUrl} controls class="video-player" onloadedmetadata={handleMetadata}></video>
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
                  <strong>Fast-Start `moov`:</strong>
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
            Heavy H.264/HEVC/VP9/AV1 video encoding executes in the native Rust CLI (`ffmpeg`) or your optional REST API server so browser memory stays safe.
          </p>

          <code class="cli-box">{cliCommand}</code>

          <div class="action-row">
            <button type="button" class="secondary-btn" onclick={copyCommand}>
              <UiIcon name={copiedCmd ? 'check' : 'file'} size={15} />
              <span>{copiedCmd ? 'Copied CLI Command' : 'Copy CLI Command'}</span>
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
