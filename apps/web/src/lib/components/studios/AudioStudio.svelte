<!--
  @file AudioStudio.svelte
  Dedicated Web Audio Studio (`15.1.2`):
  - Interactive Canvas waveform visualizer with click-drag trim & fade-in/out handles
  - Real offline Web Audio decode + adaptive voice denoise gate + 10-band parametric EQ
    + fade ramps + EBU R128 loudness normalization (-14 / -16 / -23 LUFS) -> 16-bit PCM WAV download
  - FLAC / Opus / AAC / MP3 & RNNoise / DeepFilterNet ONNX CLI / REST API offload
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
    apply10BandEqOffline,
    applyAdaptiveDenoiseGate,
    applyFadeRamps,
    AUDIO_CODECS,
    buildAudioCliCommand,
    computeGainForTargetLufs,
    computeWaveformPeaks,
    DENOISE_MODELS,
    encodePcm16Wav,
    EQ_BANDS,
    EQ_PRESETS,
    estimateLoudnessLufs,
    formatDuration,
    LOUDNESS_PRESETS,
    probeBrowserMediaCapabilities,
    type AudioCodecId,
    type LoudnessTargetLufs,
    type VoiceDenoiseMode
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
  let fadeInSec = $state<number>(0);
  let fadeOutSec = $state<number>(0);
  let durationSec = $state<number>(0);
  let measuredLufs = $state<number | null>(null);
  let sampleRate = $state<number>(0);
  let channelCount = $state<number>(0);

  // Waveform visualizer state
  let waveformPeaks = $state<number[]>([]);
  let waveformLoading = $state<boolean>(false);
  let waveformCanvas = $state<HTMLCanvasElement | null>(null);
  let dragHandle = $state<'start' | 'end' | null>(null);

  // 10-band parametric EQ & voice denoising state
  let eqGains = $state<number[]>([0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
  let activeEqPreset = $state<string>('flat');
  let denoiseMode = $state<VoiceDenoiseMode>('none');
  let denoiseStrength = $state<number>(65);

  let isProcessing = $state<boolean>(false);
  let copiedCmd = $state<boolean>(false);
  let statusMessage = $state<string | null>(null);
  let errorMessage = $state<string | null>(null);
  const mediaCaps = probeBrowserMediaCapabilities();

  $effect(() => {
    if (!activeFile && initialFiles.length > 0) {
      loadAudioFile(initialFiles[0].file);
    }
  });

  $effect(() => {
    drawWaveform(waveformCanvas, waveformPeaks, durationSec, trimStartSec, trimEndSec, fadeInSec, fadeOutSec);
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
    fadeInSec = 0;
    fadeOutSec = 0;
    waveformPeaks = [];
    statusMessage = null;
    errorMessage = null;
    void decodeWaveformPreview(file);
  }

  async function decodeWaveformPreview(file: File) {
    const AudioCtx =
      typeof window !== 'undefined'
        ? window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext
        : undefined;
    if (!AudioCtx) return;

    waveformLoading = true;
    const ctx = new AudioCtx();
    try {
      const raw = await file.arrayBuffer();
      const decoded = await ctx.decodeAudioData(raw.slice(0));
      if (activeFile !== file) return;
      sampleRate = decoded.sampleRate;
      channelCount = decoded.numberOfChannels;
      durationSec = decoded.duration;
      if (trimEndSec === 0) {
        trimEndSec = Math.round(decoded.duration * 10) / 10;
      }
      const channels: Float32Array[] = [];
      for (let c = 0; c < decoded.numberOfChannels; c++) {
        channels.push(decoded.getChannelData(c));
      }
      waveformPeaks = computeWaveformPeaks(channels, 120);
      measuredLufs = estimateLoudnessLufs(channels);
    } catch {
      // Browser could not decode waveform preview; audio element may still play or offload to CLI.
    } finally {
      waveformLoading = false;
      await ctx.close();
    }
  }

  function drawWaveform(
    canvas: HTMLCanvasElement | null,
    peaks: number[],
    totalDur: number,
    startSec: number,
    endSec: number,
    fIn: number,
    fOut: number
  ) {
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    ctx.fillStyle = 'rgba(15, 23, 42, 0.55)';
    ctx.fillRect(0, 0, w, h);

    const bars = peaks.length > 0 ? peaks : new Array<number>(80).fill(0.12);
    const barW = w / bars.length;
    const safeDur = totalDur > 0 ? totalDur : 1;
    const sRatio = Math.max(0, Math.min(1, startSec / safeDur));
    const eRatio = endSec > startSec ? Math.max(sRatio + 0.01, Math.min(1, endSec / safeDur)) : 1;
    const startX = sRatio * w;
    const endX = eRatio * w;

    for (let i = 0; i < bars.length; i++) {
      const x = i * barW;
      const center = x + barW / 2;
      const active = center >= startX && center <= endX;
      const amp = bars[i] * (h * 0.78);
      ctx.fillStyle = active ? '#00f0ff' : 'rgba(148, 163, 184, 0.35)';
      ctx.fillRect(x + 1, (h - amp) / 2, Math.max(1.5, barW - 2), amp);
    }

    // Dim excluded trim regions
    ctx.fillStyle = 'rgba(2, 6, 23, 0.52)';
    if (startX > 0) ctx.fillRect(0, 0, startX, h);
    if (endX < w) ctx.fillRect(endX, 0, w - endX, h);

    // Fade-in / fade-out envelope triangles
    const winDur = Math.max(0.1, (endSec > startSec ? endSec : safeDur) - startSec);
    if (fIn > 0) {
      const fx = Math.min(endX - startX, (fIn / winDur) * (endX - startX));
      ctx.fillStyle = 'rgba(16, 185, 129, 0.25)';
      ctx.beginPath();
      ctx.moveTo(startX, h);
      ctx.lineTo(startX, 0);
      ctx.lineTo(startX + fx, 0);
      ctx.closePath();
      ctx.fill();
    }
    if (fOut > 0) {
      const fx = Math.min(endX - startX, (fOut / winDur) * (endX - startX));
      ctx.fillStyle = 'rgba(245, 158, 11, 0.25)';
      ctx.beginPath();
      ctx.moveTo(endX, h);
      ctx.lineTo(endX, 0);
      ctx.lineTo(endX - fx, 0);
      ctx.closePath();
      ctx.fill();
    }

    // Trim handle bars
    ctx.fillStyle = '#00f0ff';
    ctx.fillRect(Math.max(0, startX - 2), 0, 4, h);
    ctx.fillRect(Math.min(w - 4, endX - 2), 0, 4, h);
  }

  function pointerToSec(event: PointerEvent): number | null {
    if (!waveformCanvas || durationSec <= 0) return null;
    const rect = waveformCanvas.getBoundingClientRect();
    if (rect.width <= 0) return null;
    const ratio = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    return Math.round(ratio * durationSec * 10) / 10;
  }

  function handleWaveDown(event: PointerEvent) {
    const sec = pointerToSec(event);
    if (sec === null) return;
    const curEnd = trimEndSec > trimStartSec ? trimEndSec : durationSec;
    dragHandle = Math.abs(sec - trimStartSec) <= Math.abs(sec - curEnd) ? 'start' : 'end';
    updateTrimFromSec(sec);
  }

  function handleWaveMove(event: PointerEvent) {
    if (!dragHandle) return;
    const sec = pointerToSec(event);
    if (sec === null) return;
    updateTrimFromSec(sec);
  }

  function updateTrimFromSec(sec: number) {
    if (dragHandle === 'start') {
      const maxStart = Math.max(0, (trimEndSec > 0 ? trimEndSec : durationSec) - 0.2);
      trimStartSec = Math.max(0, Math.min(maxStart, sec));
    } else if (dragHandle === 'end') {
      trimEndSec = Math.max(trimStartSec + 0.2, Math.min(durationSec, sec));
    }
  }

  function applyEqPreset(presetId: string) {
    const preset = EQ_PRESETS.find((p) => p.id === presetId);
    if (!preset) return;
    activeEqPreset = presetId;
    eqGains = [...preset.gainsDb];
  }

  function setEqBand(idx: number, val: number) {
    activeEqPreset = 'custom';
    eqGains = eqGains.map((g, i) => (i === idx ? val : g));
  }

  function handleFilesSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      loadAudioFile(items[0].file);
    }
  }

  function handleMetadata(e: Event) {
    const el = e.currentTarget as HTMLAudioElement;
    if (durationSec === 0 && Number.isFinite(el.duration)) {
      durationSec = el.duration;
      trimEndSec = Math.round(durationSec * 10) / 10;
    }
  }

  const codecMeta = $derived(AUDIO_CODECS.find((c) => c.id === codec) ?? AUDIO_CODECS[0]);
  const denoiseMeta = $derived(DENOISE_MODELS.find((m) => m.id === denoiseMode) ?? DENOISE_MODELS[0]);
  const cliCommand = $derived(
    buildAudioCliCommand({
      fileName: activeFile?.name ?? 'input.wav',
      codec,
      bitrateKbps,
      targetLufs,
      extractStreamOnly,
      fadeInSec,
      fadeOutSec,
      denoiseMode,
      eqGainsDb: eqGains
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

        // DSP chain: Adaptive denoise -> 10-band EQ -> Fade ramps -> EBU R128 LUFS normalize
        if (denoiseMode === 'adaptive-gate') {
          applyAdaptiveDenoiseGate(channels, decoded.sampleRate, denoiseStrength / 100);
        }
        apply10BandEqOffline(channels, decoded.sampleRate, eqGains);
        applyFadeRamps(channels, decoded.sampleRate, fadeInSec, fadeOutSec);

        const measured = estimateLoudnessLufs(channels);
        measuredLufs = measured;
        const gain = computeGainForTargetLufs(measured, targetLufs);
        const wavBytes = encodePcm16Wav(channels, decoded.sampleRate, gain);

        if (outputPreviewUrl) URL.revokeObjectURL(outputPreviewUrl);
        outputWavBytes = wavBytes;
        outputPreviewUrl = URL.createObjectURL(new Blob([wavBytes as BlobPart], { type: 'audio/wav' }));
        const extraNote =
          denoiseMode === 'rnnoise' || denoiseMode === 'deepfilternet'
            ? ` (Note: ${denoiseMeta.label} neural model runs via native CLI; exported without ONNX stage.)`
            : '';
        statusMessage =
          targetLufs === 0
            ? `Exported WAV (${formatBytes(wavBytes.byteLength)}) with EQ/fades applied.${extraNote}`
            : `Normalized from ${measured} LUFS to ${targetLufs} LUFS target (${formatBytes(wavBytes.byteLength)} WAV ready).${extraNote}`;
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
            <span class={`badge ${codecMeta.localReady ? 'local' : 'offload'}`}>
              {codecMeta.badge} &bull; {mediaCaps.audioEncoder ? 'WebCodecs' : mediaCaps.audioContext ? 'WebAudio' : 'CLI'}
            </span>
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
          <h3 class="panel-title">Trim, Fades &amp; Stream Extraction</h3>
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
            <label>
              <span>Fade In (s)</span>
              <input type="number" min="0" max="15" step="0.2" bind:value={fadeInSec} />
            </label>
            <label>
              <span>Fade Out (s)</span>
              <input type="number" min="0" max="15" step="0.2" bind:value={fadeOutSec} />
            </label>
          </div>
          <label class="toggle-row">
            <input type="checkbox" bind:checked={extractStreamOnly} />
            <span>Extract audio stream only (strip video/cover art tracks)</span>
          </label>
        </section>

        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Local Voice Denoising</h3>
            <span class={`badge ${denoiseMeta.localBrowser ? 'local' : 'offload'}`}>
              {denoiseMeta.localBrowser ? 'Browser Ready' : 'ONNX CLI'}
            </span>
          </div>
          <div class="codec-grid">
            {#each DENOISE_MODELS as model}
              <button
                type="button"
                class="pill-card"
                class:active={denoiseMode === model.id}
                onclick={() => (denoiseMode = model.id)}
              >
                <span>{model.label}</span>
                <small>{model.localBrowser ? 'Local' : 'Native ONNX'}</small>
              </button>
            {/each}
          </div>
          {#if denoiseMode !== 'none'}
            <div class="panel-head">
              <span class="muted-note">Reduction Strength</span>
              <span class="badge local">{denoiseStrength}%</span>
            </div>
            <input type="range" class="slider" min="15" max="100" step="5" bind:value={denoiseStrength} />
          {/if}
          <p class="muted-note">{denoiseMeta.note}</p>
        </section>
      </div>

      <div class="col">
        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Interactive Waveform &amp; Playback</h3>
            <span class="muted-note">
              {waveformLoading ? 'Decoding waveform...' : 'Drag cyan handles to trim'}
            </span>
          </div>
          <canvas
            class="waveform-canvas"
            width="640"
            height="120"
            bind:this={waveformCanvas}
            onpointerdown={handleWaveDown}
            onpointermove={handleWaveMove}
            onpointerup={() => (dragHandle = null)}
            onpointerleave={() => (dragHandle = null)}
          ></canvas>
          {#if sourcePreviewUrl}
            <audio src={sourcePreviewUrl} controls class="audio-player" onloadedmetadata={handleMetadata}></audio>
          {/if}

          {#if outputPreviewUrl && outputWavBytes}
            <h3 class="panel-title spaced">Processed Output Preview</h3>
            <audio src={outputPreviewUrl} controls class="audio-player"></audio>
            <button type="button" class="primary-btn" onclick={downloadWav}>
              <UiIcon name="upload" size={16} />
              <span>Download Processed WAV ({formatBytes(outputWavBytes.byteLength)})</span>
            </button>
          {/if}
        </section>

        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">10-Band Parametric EQ</h3>
            <button type="button" class="link-btn" onclick={() => applyEqPreset('flat')}>Reset Flat</button>
          </div>
          <div class="eq-presets">
            {#each EQ_PRESETS as preset}
              <button
                type="button"
                class="eq-preset-btn"
                class:active={activeEqPreset === preset.id}
                onclick={() => applyEqPreset(preset.id)}
              >
                {preset.label}
              </button>
            {/each}
          </div>
          <div class="eq-grid">
            {#each EQ_BANDS as band, idx}
              <div class="eq-band">
                <span class="eq-db">{eqGains[idx] > 0 ? `+${eqGains[idx]}` : eqGains[idx]}</span>
                <input
                  type="range"
                  class="eq-slider"
                  min="-12"
                  max="12"
                  step="1"
                  aria-label={`EQ ${band.label} Hz`}
                  value={eqGains[idx]}
                  oninput={(e) => setEqBand(idx, Number((e.currentTarget as HTMLInputElement).value))}
                />
                <span class="eq-freq">{band.label}</span>
              </div>
            {/each}
          </div>
        </section>

        <section class="panel">
          {#if codecMeta.localReady}
            <h3 class="panel-title">Run Offline in Browser</h3>
            <p class="muted-note">
              Decodes the audio track with the Web Audio API, applies your trim window, adaptive voice gate, 10-band parametric EQ, fades, and LUFS normalization gain (with +/-18 dB safety clamp &amp; peak limiting), and exports a downloadable 16-bit PCM <code>.wav</code> file locally.
            </p>
            <button type="button" class="primary-btn" disabled={isProcessing} onclick={processLocalWav}>
              <UiIcon name={isProcessing ? 'cpu' : 'sparkles'} size={16} />
              <span>{isProcessing ? 'Processing Audio...' : 'Process & Export WAV Locally'}</span>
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
                    studioId: 'audio',
                    action: `Audio ${codec.toUpperCase()} (${targetLufs} LUFS)`
                  }
                ]);
                statusMessage = `Added ${activeFile.name} to Activity Batch Queue.`;
              }}
            >
              Add to Batch Queue
            </button>
          {:else}
            <h3 class="panel-title">CLI / REST API Offload</h3>
            <p class="muted-note">
              Encoding {codecMeta.label} requires the native Rust CLI (<code>filefusion</code>) or an enabled REST API offload server.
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

  .waveform-canvas {
    width: 100%;
    height: 112px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    cursor: ew-resize;
    display: block;
    touch-action: none;
  }

  .eq-presets {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .eq-preset-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    border-radius: var(--ff-radius-sm);
    padding: 4px 8px;
    font-size: 0.72rem;
    font-weight: 600;
    cursor: pointer;
  }

  .eq-preset-btn.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
  }

  .eq-grid {
    display: grid;
    grid-template-columns: repeat(10, minmax(0, 1fr));
    gap: 4px;
    align-items: center;
  }

  @media (max-width: 600px) {
    .eq-grid {
      grid-template-columns: repeat(5, minmax(0, 1fr));
      row-gap: 10px;
    }
  }

  .eq-band {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }

  .eq-slider {
    writing-mode: vertical-lr;
    direction: rtl;
    width: 20px;
    height: 82px;
    accent-color: var(--ff-primary);
    cursor: pointer;
  }

  .eq-db,
  .eq-freq {
    font-size: 0.66rem;
    color: var(--ff-text-muted);
    font-variant-numeric: tabular-nums;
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
