<!--
  @file AudioStudio.svelte
  Dedicated Web Audio Studio (`15.2.2`):
  - Real offline Web Audio decode + EBU R128 loudness normalization (-14 / -16 / -23 LUFS) + trim -> 16-bit PCM WAV download
  - FLAC / Opus / AAC / MP3 codec selector, stream extraction, and honest CLI / REST API offload
  - Live HTML5 `<audio>` source & processed preview
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { offloadClient } from '$lib/api/offload_client.svelte';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import {
    AUDIO_CODECS,
    buildAudioCliCommand,
    computeGainForTargetLufs,
    encodePcm16Wav,
    estimateLoudnessLufs,
    formatDuration,
    LOUDNESS_PRESETS,
    type AudioCodecId,
    type LoudnessTargetLufs
  } from './media_ops';

  interface Props {
    initialFiles?: InspectedItem[];
  }

  let { initialFiles = [] }: Props = $props();

  let activeFile = $state<File | null>(null);
  let sourcePreviewUrl = $state<string | null>(null);
  let outputPreviewUrl = $state<string | null>(null);
  let outputWavBytes = $state<Uint8Array | null>(null);

  let codec = $state<AudioCodecId>('wav');
  let bitrateKbps = $state<number>(160);
  let targetLufs = $state<LoudnessTargetLufs>(-16);
  let extractStreamOnly = $state<boolean>(false);
  let trimStartSec = $state<number>(0);
  let trimEndSec = $state<number>(0);
  let durationSec = $state<number>(0);
  let measuredLufs = $state<number | null>(null);
  let sampleRate = $state<number>(0);
  let channelCount = $state<number>(0);

  let isProcessing = $state<boolean>(false);
  let copiedCmd = $state<boolean>(false);
  let statusMessage = $state<string | null>(null);
  let errorMessage = $state<string | null>(null);

  $effect(() => {
    if (!activeFile && initialFiles.length > 0) {
      loadAudioFile(initialFiles[0].file);
    }
  });

  onDestroy(() => {
    if (sourcePreviewUrl) URL.revokeObjectURL(sourcePreviewUrl);
    if (outputPreviewUrl) URL.revokeObjectURL(outputPreviewUrl);
  });

  function loadAudioFile(file: File) {
    if (sourcePreviewUrl) URL.revokeObjectURL(sourcePreviewUrl);
    if (outputPreviewUrl) URL.revokeObjectURL(outputPreviewUrl);
    activeFile = file;
    sourcePreviewUrl = URL.createObjectURL(file);
    outputPreviewUrl = null;
    outputWavBytes = null;
    measuredLufs = null;
    sampleRate = 0;
    channelCount = 0;
    durationSec = 0;
    trimStartSec = 0;
    trimEndSec = 0;
    statusMessage = null;
    errorMessage = null;
  }

  function handleFilesSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      loadAudioFile(items[0].file);
    }
  }

  function handleMetadata(e: Event) {
    const el = e.currentTarget as HTMLAudioElement;
    durationSec = Number.isFinite(el.duration) ? el.duration : 0;
    if (durationSec > 0 && trimEndSec === 0) {
      trimEndSec = Math.round(durationSec * 10) / 10;
    }
  }

  const codecMeta = $derived(AUDIO_CODECS.find((c) => c.id === codec) ?? AUDIO_CODECS[0]);
  const cliCommand = $derived(
    buildAudioCliCommand({
      fileName: activeFile?.name ?? 'input.wav',
      codec,
      bitrateKbps,
      targetLufs,
      extractStreamOnly
    })
  );

  async function processLocalWav() {
    if (!activeFile) return;
    isProcessing = true;
    errorMessage = null;
    statusMessage = null;

    try {
      const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      if (!AudioCtx) {
        throw new Error('Web Audio API is unavailable in this browser.');
      }
      const ctx = new AudioCtx();
      try {
        const raw = await activeFile.arrayBuffer();
        const decoded = await ctx.decodeAudioData(raw.slice(0));
        sampleRate = decoded.sampleRate;
        channelCount = decoded.numberOfChannels;
        durationSec = decoded.duration;

        const startSample = Math.max(0, Math.min(decoded.length, Math.floor(trimStartSec * decoded.sampleRate)));
        const rawEnd = trimEndSec > trimStartSec ? Math.floor(trimEndSec * decoded.sampleRate) : decoded.length;
        const endSample = Math.max(startSample + 1, Math.min(decoded.length, rawEnd));

        const channels: Float32Array[] = [];
        for (let c = 0; c < decoded.numberOfChannels; c++) {
          channels.push(decoded.getChannelData(c).slice(startSample, endSample));
        }

        const measured = estimateLoudnessLufs(channels);
        measuredLufs = measured;
        const gain = computeGainForTargetLufs(measured, targetLufs);
        const wavBytes = encodePcm16Wav(channels, decoded.sampleRate, gain);

        if (outputPreviewUrl) URL.revokeObjectURL(outputPreviewUrl);
        outputWavBytes = wavBytes;
        outputPreviewUrl = URL.createObjectURL(new Blob([wavBytes as BlobPart], { type: 'audio/wav' }));
        statusMessage =
          targetLufs === 0
            ? `Exported WAV (${formatBytes(wavBytes.byteLength)}) with original dynamics preserved.`
            : `Normalized from ${measured} LUFS to ${targetLufs} LUFS target (${formatBytes(wavBytes.byteLength)} WAV ready).`;
      } finally {
        await ctx.close();
      }
    } catch (err) {
      errorMessage = err instanceof Error ? err.message : String(err);
    } finally {
      isProcessing = false;
    }
  }

  function downloadWav() {
    if (!activeFile || !outputWavBytes) return;
    const base = activeFile.name.includes('.') ? activeFile.name.slice(0, activeFile.name.lastIndexOf('.')) : activeFile.name;
    const url = URL.createObjectURL(new Blob([outputWavBytes as BlobPart], { type: 'audio/wav' }));
    const a = document.createElement('a');
    a.href = url;
    a.download = `${base}_normalized.wav`;
    a.click();
    URL.revokeObjectURL(url);
  }

  async function copyCommand() {
    try {
      await navigator.clipboard.writeText(cliCommand);
      copiedCmd = true;
      setTimeout(() => (copiedCmd = false), 1800);
    } catch {
      errorMessage = 'Clipboard unavailable; copy the command manually.';
    }
  }
</script>

<div class="audio-studio">
  {#if !activeFile}
    <FileDropZone onFilesInspected={handleFilesSelected} />
    <p class="hint">
      Drop MP3, WAV, FLAC, OGG, M4A, or OPUS to preview audio, apply offline EBU R128 loudness normalization to WAV, or prepare FLAC/Opus/AAC/MP3 CLI &amp; API offload jobs.
    </p>
  {:else}
    <div class="workspace-grid">
      <div class="col">
        <div class="panel file-row">
          <div class="file-copy">
            <span class="file-name">{activeFile.name}</span>
            <span class="file-meta">
              {formatBytes(activeFile.size)}
              {#if durationSec > 0}
                &bull; {formatDuration(durationSec)}
              {/if}
              {#if sampleRate > 0}
                &bull; {(sampleRate / 1000).toFixed(1)} kHz &bull; {channelCount}ch
              {/if}
            </span>
          </div>
          <button
            type="button"
            class="secondary-btn"
            onclick={() => {
              if (sourcePreviewUrl) URL.revokeObjectURL(sourcePreviewUrl);
              if (outputPreviewUrl) URL.revokeObjectURL(outputPreviewUrl);
              activeFile = null;
              sourcePreviewUrl = null;
              outputPreviewUrl = null;
              outputWavBytes = null;
            }}
          >
            Change File
          </button>
        </div>

        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Target Audio Format</h3>
            <span class={`badge ${codecMeta.localReady ? 'local' : 'offload'}`}>{codecMeta.badge}</span>
          </div>
          <div class="codec-grid">
            {#each AUDIO_CODECS as item}
              <button
                type="button"
                class="pill-card"
                class:active={codec === item.id}
                onclick={() => (codec = item.id)}
              >
                <span>{item.label}</span>
                <small>{item.badge}</small>
              </button>
            {/each}
          </div>
          <p class="muted-note">{codecMeta.note}</p>
        </section>

        <section class="panel">
          <h3 class="panel-title">EBU R128 Loudness Normalization</h3>
          <div class="lufs-grid">
            {#each LOUDNESS_PRESETS as preset}
              <button
                type="button"
                class="lufs-card"
                class:active={targetLufs === preset.value}
                onclick={() => (targetLufs = preset.value)}
              >
                <strong>{preset.label}</strong>
                <span>{preset.desc}</span>
              </button>
            {/each}
          </div>
          {#if measuredLufs !== null}
            <p class="muted-note">Measured source loudness: <strong>{measuredLufs} LUFS (approx.)</strong></p>
          {/if}
        </section>

        <section class="panel">
          <h3 class="panel-title">Bitrate, Trim &amp; Stream Extraction</h3>
          {#if codec !== 'wav' && codec !== 'flac'}
            <div class="panel-head">
              <span class="muted-note">Target Bitrate</span>
              <span class="badge local">{bitrateKbps} kbps</span>
            </div>
            <input type="range" class="slider" min="64" max="320" step="16" bind:value={bitrateKbps} />
          {/if}
          <div class="trim-row">
            <label>
              <span>Trim Start (s)</span>
              <input type="number" min="0" step="0.5" bind:value={trimStartSec} />
            </label>
            <label>
              <span>Trim End (s)</span>
              <input type="number" min="0" step="0.5" bind:value={trimEndSec} />
            </label>
          </div>
          <label class="toggle-row">
            <input type="checkbox" bind:checked={extractStreamOnly} />
            <span>Extract audio stream only (strip video/cover art tracks)</span>
          </label>
        </section>
      </div>

      <div class="col">
        <section class="panel">
          <h3 class="panel-title">Source Playback Preview</h3>
          {#if sourcePreviewUrl}
            <audio src={sourcePreviewUrl} controls class="audio-player" onloadedmetadata={handleMetadata}></audio>
          {/if}

          {#if outputPreviewUrl && outputWavBytes}
            <h3 class="panel-title spaced">Normalized Output Preview</h3>
            <audio src={outputPreviewUrl} controls class="audio-player"></audio>
            <button type="button" class="primary-btn" onclick={downloadWav}>
              <UiIcon name="upload" size={16} />
              <span>Download Normalized WAV ({formatBytes(outputWavBytes.byteLength)})</span>
            </button>
          {/if}
        </section>

        <section class="panel">
          {#if codecMeta.localReady}
            <h3 class="panel-title">Run Offline in Browser</h3>
            <p class="muted-note">
              Decodes the audio track with the Web Audio API, applies your trim window and LUFS normalization gain (with +/-18 dB safety clamp &amp; peak limiting), and exports a downloadable 16-bit PCM `.wav` file locally.
            </p>
            <button type="button" class="primary-btn" disabled={isProcessing} onclick={processLocalWav}>
              <UiIcon name={isProcessing ? 'cpu' : 'sparkles'} size={16} />
              <span>{isProcessing ? 'Processing Audio...' : 'Normalize & Export WAV Locally'}</span>
            </button>
          {:else}
            <h3 class="panel-title">CLI / REST API Offload</h3>
            <p class="muted-note">
              Encoding {codecMeta.label} requires the native Rust CLI (`filefusion`) or an enabled REST API offload server.
            </p>
            <code class="cli-box">{cliCommand}</code>
            <div class="action-row">
              <button type="button" class="secondary-btn" onclick={copyCommand}>
                <UiIcon name={copiedCmd ? 'check' : 'file'} size={15} />
                <span>{copiedCmd ? 'Copied!' : 'Copy CLI Command'}</span>
              </button>
              <button type="button" class="link-btn" onclick={() => navigation.selectStudio('settings')}>
                Offload Settings ({offloadClient.config.enabled ? 'On' : 'Off'})
              </button>
            </div>
          {/if}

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
  .audio-studio,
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
    grid-template-columns: minmax(300px, 440px) minmax(0, 1fr);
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

  .panel-title.spaced {
    margin-top: 8px;
  }

  .badge {
    font-size: 0.7rem;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-elevated);
    border: 1px solid var(--ff-border);
  }

  .badge.local {
    color: var(--ff-success);
  }

  .badge.offload {
    color: var(--ff-warning);
  }

  .codec-grid,
  .lufs-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  @media (max-width: 520px) {
    .codec-grid,
    .lufs-grid {
      grid-template-columns: 1fr;
    }
  }

  .pill-card,
  .lufs-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
    border-radius: var(--ff-radius-sm);
    padding: 8px 10px;
    font-size: 0.8rem;
    text-align: left;
    cursor: pointer;
  }

  .pill-card small,
  .lufs-card span {
    font-size: 0.7rem;
    color: var(--ff-text-muted);
    font-weight: 400;
  }

  .pill-card.active,
  .lufs-card.active {
    border-color: var(--ff-primary);
    background: color-mix(in srgb, var(--ff-primary) 12%, transparent);
  }

  .slider {
    width: 100%;
    accent-color: var(--ff-primary);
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

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
    cursor: pointer;
  }

  .audio-player {
    width: 100%;
  }

  .cli-box {
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    color: var(--ff-primary);
    font-size: 0.76rem;
    word-break: break-all;
  }

  .action-row {
    display: flex;
    align-items: center;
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
    padding: 9px 14px;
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

  .link-btn {
    border: none;
    background: transparent;
    color: var(--ff-primary);
    font-size: 0.78rem;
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
