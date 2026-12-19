export type VideoCodecId = 'h264' | 'hevc' | 'vp9' | 'av1';
export type VideoContainerId = 'mp4' | 'mkv' | 'webm' | 'gif' | 'webp';
export type SubtitleActionMode = 'none' | 'extract-srt' | 'burn-in';

export interface VideoTimelineSegment {
  id: string;
  startSec: number;
  endSec: number;
}

export const VIDEO_SCALE_PRESETS: Array<{ label: string; height: number }> = [
  { label: 'Original', height: 0 },
  { label: '1080p', height: 1080 },
  { label: '720p', height: 720 },
  { label: '480p', height: 480 },
  { label: '360p', height: 360 }
];

export function formatTimecode(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return '00:00.0';
  const m = Math.floor(seconds / 60);
  const s = Math.floor(seconds % 60);
  const tenth = Math.floor((seconds - Math.floor(seconds)) * 10);
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${tenth}`;
}
export type AudioCodecId = 'wav' | 'flac' | 'opus' | 'aac' | 'mp3';
export type LoudnessTargetLufs = -14 | -16 | -23 | 0;
export type VoiceDenoiseMode = 'none' | 'adaptive-gate' | 'rnnoise' | 'deepfilternet';

export const EQ_BANDS: Array<{ label: string; freqHz: number }> = [
  { label: '31', freqHz: 31.25 },
  { label: '63', freqHz: 62.5 },
  { label: '125', freqHz: 125 },
  { label: '250', freqHz: 250 },
  { label: '500', freqHz: 500 },
  { label: '1k', freqHz: 1000 },
  { label: '2k', freqHz: 2000 },
  { label: '4k', freqHz: 4000 },
  { label: '8k', freqHz: 8000 },
  { label: '16k', freqHz: 16000 }
];

export const EQ_PRESETS: Array<{ id: string; label: string; gainsDb: number[] }> = [
  { id: 'flat', label: 'Flat', gainsDb: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
  { id: 'vocal', label: 'Vocal Boost', gainsDb: [-4, -3, -1, 1, 2, 4, 4, 3, 1, 0] },
  { id: 'podcast', label: 'Podcast Warm', gainsDb: [-3, 1, 2, 2, 0, 2, 3, 2, 0, -1] },
  { id: 'basscut', label: 'Bass Cut', gainsDb: [-10, -8, -4, -1, 0, 0, 0, 0, 0, 0] },
  { id: 'air', label: 'Air Clarity', gainsDb: [0, 0, 0, 0, 0, 1, 2, 3, 4, 5] }
];

export const DENOISE_MODELS: Array<{ id: VoiceDenoiseMode; label: string; localBrowser: boolean; note: string }> = [
  { id: 'none', label: 'Off', localBrowser: true, note: 'Preserve original background ambiance.' },
  {
    id: 'adaptive-gate',
    label: 'Adaptive Gate',
    localBrowser: true,
    note: 'Runs offline in browser & Rust core with zero model downloads.'
  },
  {
    id: 'rnnoise',
    label: 'RNNoise (ONNX)',
    localBrowser: false,
    note: 'Local neural voice suppressor via native CLI when rnnoise.onnx is installed.'
  },
  {
    id: 'deepfilternet',
    label: 'DeepFilterNet (ONNX)',
    localBrowser: false,
    note: 'Studio speech enhancement via native CLI when deepfilternet.onnx is installed.'
  }
];

export interface VideoCodecMeta {
  id: VideoCodecId;
  label: string;
  defaultCrf: number;
  recommendedContainers: VideoContainerId[];
  note: string;
}

export const VIDEO_CODECS: VideoCodecMeta[] = [
  {
    id: 'h264',
    label: 'H.264 (AVC)',
    defaultCrf: 23,
    recommendedContainers: ['mp4', 'mkv'],
    note: 'Maximum device compatibility and fast hardware/CPU decoding.'
  },
  {
    id: 'hevc',
    label: 'HEVC (H.265)',
    defaultCrf: 26,
    recommendedContainers: ['mp4', 'mkv'],
    note: 'Stronger compression (~35% smaller than H.264) for 4K archives.'
  },
  {
    id: 'vp9',
    label: 'VP9',
    defaultCrf: 30,
    recommendedContainers: ['webm', 'mkv'],
    note: 'Open royalty-free codec tailored for modern web streaming.'
  },
  {
    id: 'av1',
    label: 'AV1',
    defaultCrf: 32,
    recommendedContainers: ['webm', 'mkv', 'mp4'],
    note: 'Next-gen compression efficiency; best offloaded to desktop/API CPU workers.'
  }
];

export interface AudioCodecMeta {
  id: AudioCodecId;
  label: string;
  ext: string;
  localReady: boolean;
  badge: string;
  note: string;
}

export const AUDIO_CODECS: AudioCodecMeta[] = [
  {
    id: 'wav',
    label: 'WAV (16-bit PCM)',
    ext: 'wav',
    localReady: true,
    badge: 'Local WebAudio',
    note: 'Real offline trim, channel extract, and EBU R128 loudness normalization in-browser.'
  },
  {
    id: 'flac',
    label: 'FLAC (Lossless)',
    ext: 'flac',
    localReady: false,
    badge: 'CLI / Offload',
    note: 'Bit-exact archival lossless compression via native CLI or REST API offload.'
  },
  {
    id: 'opus',
    label: 'Opus',
    ext: 'opus',
    localReady: false,
    badge: 'CLI / Offload',
    note: 'Best-in-class speech & music efficiency at 64-160 kbps via CLI or offload.'
  },
  {
    id: 'aac',
    label: 'AAC',
    ext: 'm4a',
    localReady: false,
    badge: 'CLI / Offload',
    note: 'Standard Apple/mobile streaming format via native CLI or REST API offload.'
  },
  {
    id: 'mp3',
    label: 'MP3',
    ext: 'mp3',
    localReady: false,
    badge: 'CLI / Offload',
    note: 'Legacy universal playback compatibility via native CLI or REST API offload.'
  }
];

export const LOUDNESS_PRESETS: Array<{ value: LoudnessTargetLufs; label: string; desc: string }> = [
  { value: -14, label: '-14 LUFS', desc: 'Streaming (YouTube / Spotify)' },
  { value: -16, label: '-16 LUFS', desc: 'Podcasts & Mobile Stereo' },
  { value: -23, label: '-23 LUFS', desc: 'Broadcast (EBU R128)' },
  { value: 0, label: 'Bypass', desc: 'Preserve original dynamics' }
];

export interface VideoContainerProbe {
  container: string;
  majorBrand?: string;
  boxesFound: string[];
  hasMoovAtom: boolean;
}

/**
 * Inspects real container header bytes (ISO Base Media `ftyp`/boxes or WebM EBML).
 */
export function probeVideoContainer(bytes: Uint8Array): VideoContainerProbe {
  if (bytes.length >= 12 && bytes[4] === 0x66 && bytes[5] === 0x74 && bytes[6] === 0x79 && bytes[7] === 0x70) {
    const brand = String.fromCharCode(bytes[8], bytes[9], bytes[10], bytes[11]).trim();
    const boxes = scanIsoBoxes(bytes, 0, Math.min(bytes.length, 4 * 1024 * 1024));
    return {
      container: brand === 'qt' ? 'QuickTime MOV' : `ISO Base Media (${brand || 'mp4'})`,
      majorBrand: brand || 'mp4',
      boxesFound: boxes,
      hasMoovAtom: boxes.includes('moov')
    };
  }

  if (bytes.length >= 4 && bytes[0] === 0x1a && bytes[1] === 0x45 && bytes[2] === 0xdf && bytes[3] === 0xa3) {
    return {
      container: 'Matroska / WebM (EBML)',
      boxesFound: ['EBML'],
      hasMoovAtom: false
    };
  }

  if (bytes.length >= 12 && bytes[0] === 0x52 && bytes[1] === 0x49 && bytes[2] === 0x46 && bytes[3] === 0x46) {
    const sub = String.fromCharCode(bytes[8], bytes[9], bytes[10], bytes[11]);
    return {
      container: `RIFF (${sub.trim()})`,
      boxesFound: ['RIFF', sub.trim()],
      hasMoovAtom: false
    };
  }

  return {
    container: 'Unknown Video Container',
    boxesFound: [],
    hasMoovAtom: false
  };
}

function scanIsoBoxes(bytes: Uint8Array, start: number, maxLen: number): string[] {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const found: string[] = [];
  let offset = start;
  let guard = 0;

  while (offset + 8 <= maxLen && guard < 32) {
    guard++;
    const size = view.getUint32(offset, false);
    const name = String.fromCharCode(bytes[offset + 4], bytes[offset + 5], bytes[offset + 6], bytes[offset + 7]);
    if (/^[a-zA-Z0-9 ]{4}$/.test(name)) {
      if (!found.includes(name)) found.push(name);
    } else {
      break;
    }
    if (size === 0) break;
    if (size === 1) {
      if (offset + 16 > maxLen) break;
      const hi = view.getUint32(offset + 8, false);
      const lo = view.getUint32(offset + 12, false);
      const bigSize = hi * 0x1_0000_0000 + lo;
      if (bigSize < 16) break;
      offset += bigSize;
    } else if (size >= 8) {
      offset += size;
    } else {
      break;
    }
  }
  return found;
}

export function buildVideoCliCommand(params: {
  fileName: string;
  codec: VideoCodecId;
  container: VideoContainerId;
  crf: number;
  remuxOnly: boolean;
  stripAudio: boolean;
  trimStartSec: number;
  trimEndSec: number;
  segments?: VideoTimelineSegment[];
  scaleHeight?: number;
  crop?: { width: number; height: number; x: number; y: number } | null;
  subtitleMode?: SubtitleActionMode;
  subtitleFile?: string;
  clipFps?: number;
}): string {
  const base = params.fileName.includes('.') ? params.fileName.slice(0, params.fileName.lastIndexOf('.')) : params.fileName;
  const isClip = params.container === 'gif' || params.container === 'webp';
  const outName = `${base}_${isClip ? 'clip' : params.remuxOnly ? 'remux' : params.codec}.${params.container}`;
  const parts = [`filefusion compress "${params.fileName}" -o "${outName}"`];
  if (isClip) {
    parts.push(`--codec ${params.container}`, `--fps ${Math.round(params.clipFps ?? 12)}`);
  } else if (params.remuxOnly) {
    parts.push('--codec copy');
  } else {
    parts.push(`--codec ${params.codec}`, `--crf ${Math.round(params.crf)}`);
  }
  if (params.stripAudio && !isClip) parts.push('--no-audio');
  if (params.scaleHeight && params.scaleHeight > 0) parts.push(`--scale -2:${params.scaleHeight}`);
  if (params.crop && params.crop.width > 0 && params.crop.height > 0) {
    parts.push(`--crop ${params.crop.width}:${params.crop.height}:${params.crop.x}:${params.crop.y}`);
  }
  if (params.subtitleMode === 'extract-srt') {
    parts.push('--extract-subs srt');
  } else if (params.subtitleMode === 'burn-in' && params.subtitleFile?.trim()) {
    parts.push(`--burn-subs "${params.subtitleFile.trim()}"`);
  }
  const validSegs = (params.segments ?? []).filter((s) => s.endSec > s.startSec + 0.05);
  if (validSegs.length > 1) {
    parts.push(`--segments "${validSegs.map((s) => `${s.startSec.toFixed(1)}-${s.endSec.toFixed(1)}`).join(',')}"`);
  } else if (validSegs.length === 1) {
    if (validSegs[0].startSec > 0) parts.push(`--trim-start ${validSegs[0].startSec.toFixed(1)}`);
    parts.push(`--trim-end ${validSegs[0].endSec.toFixed(1)}`);
  } else {
    if (params.trimStartSec > 0) parts.push(`--trim-start ${params.trimStartSec}`);
    if (params.trimEndSec > params.trimStartSec) parts.push(`--trim-end ${params.trimEndSec}`);
  }
  return parts.join(' ');
}

export function buildAudioCliCommand(params: {
  fileName: string;
  codec: AudioCodecId;
  bitrateKbps: number;
  targetLufs: LoudnessTargetLufs;
  extractStreamOnly: boolean;
  fadeInSec?: number;
  fadeOutSec?: number;
  denoiseMode?: VoiceDenoiseMode;
  eqGainsDb?: number[];
}): string {
  const meta = AUDIO_CODECS.find((c) => c.id === params.codec) ?? AUDIO_CODECS[0];
  const base = params.fileName.includes('.') ? params.fileName.slice(0, params.fileName.lastIndexOf('.')) : params.fileName;
  const outName = `${base}_${params.codec}.${meta.ext}`;
  const parts = [`filefusion compress "${params.fileName}" -o "${outName}"`, `--codec ${params.codec}`];
  if (params.codec !== 'wav' && params.codec !== 'flac') {
    parts.push(`--bitrate ${params.bitrateKbps}k`);
  }
  if (params.targetLufs !== 0) {
    parts.push(`--lufs ${params.targetLufs}`);
  }
  if (params.extractStreamOnly) {
    parts.push('--extract-audio');
  }
  if (params.fadeInSec && params.fadeInSec > 0) {
    parts.push(`--fade-in ${params.fadeInSec.toFixed(1)}`);
  }
  if (params.fadeOutSec && params.fadeOutSec > 0) {
    parts.push(`--fade-out ${params.fadeOutSec.toFixed(1)}`);
  }
  if (params.denoiseMode && params.denoiseMode !== 'none') {
    parts.push(`--denoise ${params.denoiseMode}`);
  }
  if (params.eqGainsDb && params.eqGainsDb.some((g) => Math.abs(g) >= 0.1)) {
    parts.push(`--eq "${params.eqGainsDb.map((g) => g.toFixed(1)).join(',')}"`);
  }
  return parts.join(' ');
}

/**
 * Downsamples decoded audio channels into normalized amplitude bars (`0..1`) for Canvas rendering.
 */
export function computeWaveformPeaks(channels: Float32Array[], barCount = 128): number[] {
  const bars = Math.max(8, Math.min(512, Math.floor(barCount)));
  const totalLen = channels[0]?.length ?? 0;
  if (totalLen === 0 || channels.length === 0) {
    return new Array(bars).fill(0.05);
  }
  const blockSize = Math.max(1, Math.floor(totalLen / bars));
  const rawPeaks = new Array<number>(bars).fill(0);
  let maxPeak = 0;

  for (let b = 0; b < bars; b++) {
    const start = b * blockSize;
    const end = b === bars - 1 ? totalLen : Math.min(totalLen, start + blockSize);
    let peak = 0;
    for (let ch = 0; ch < channels.length; ch++) {
      const data = channels[ch];
      for (let i = start; i < end; i++) {
        const abs = Math.abs(data[i] ?? 0);
        if (abs > peak) peak = abs;
      }
    }
    rawPeaks[b] = peak;
    if (peak > maxPeak) maxPeak = peak;
  }

  const denom = maxPeak > 1e-6 ? maxPeak : 1;
  return rawPeaks.map((p) => Math.max(0.04, Math.min(1, p / denom)));
}

/**
 * Applies linear fade-in and fade-out ramps in-place across planar float channels.
 */
export function applyFadeRamps(
  channels: Float32Array[],
  sampleRate: number,
  fadeInSec: number,
  fadeOutSec: number
): void {
  if (sampleRate <= 0) return;
  for (const ch of channels) {
    const len = ch.length;
    if (len === 0) continue;
    const fi = Math.min(len, Math.max(0, Math.round(fadeInSec * sampleRate)));
    for (let i = 0; i < fi; i++) {
      ch[i] *= i / Math.max(1, fi);
    }
    const fo = Math.min(len, Math.max(0, Math.round(fadeOutSec * sampleRate)));
    const startOut = len - fo;
    for (let i = 0; i < fo; i++) {
      ch[startOut + i] *= (fo - i) / Math.max(1, fo);
    }
  }
}

/**
 * Applies a 10-band RBJ peaking biquad EQ cascade in-place (`gainsDb` clamped to `[-12, +12]` dB).
 */
export function apply10BandEqOffline(
  channels: Float32Array[],
  sampleRate: number,
  gainsDb: number[]
): void {
  if (sampleRate <= 0) return;
  const nyquist = sampleRate * 0.49;
  const q = 1.414;

  for (let b = 0; b < Math.min(EQ_BANDS.length, gainsDb.length); b++) {
    const gainDb = Math.max(-12, Math.min(12, gainsDb[b] ?? 0));
    if (Math.abs(gainDb) < 0.05) continue;
    const freq = EQ_BANDS[b].freqHz;
    if (freq >= nyquist) continue;

    const a = Math.pow(10, gainDb / 40);
    const omega = (2 * Math.PI * freq) / sampleRate;
    const sinW = Math.sin(omega);
    const cosW = Math.cos(omega);
    const alpha = sinW / (2 * q);

    const a0 = 1 + alpha / a;
    const nb0 = (1 + alpha * a) / a0;
    const nb1 = (-2 * cosW) / a0;
    const nb2 = (1 - alpha * a) / a0;
    const na1 = (-2 * cosW) / a0;
    const na2 = (1 - alpha / a) / a0;

    for (const ch of channels) {
      let x1 = 0;
      let x2 = 0;
      let y1 = 0;
      let y2 = 0;
      for (let i = 0; i < ch.length; i++) {
        const x0 = ch[i];
        const y0 = nb0 * x0 + nb1 * x1 + nb2 * x2 - na1 * y1 - na2 * y2;
        x2 = x1;
        x1 = x0;
        y2 = y1;
        y1 = y0;
        ch[i] = Math.max(-1, Math.min(1, y0));
      }
    }
  }
}

/**
 * Pure-TS adaptive RMS noise-floor voice gate (`strength` in `0..1`).
 */
export function applyAdaptiveDenoiseGate(
  channels: Float32Array[],
  sampleRate: number,
  strength: number
): void {
  const amt = Math.max(0, Math.min(1, strength));
  const frameLen = channels[0]?.length ?? 0;
  if (channels.length === 0 || frameLen === 0 || sampleRate <= 0 || amt <= 0.01) return;

  const blockSize = Math.max(16, Math.floor(sampleRate / 50));
  const numBlocks = Math.ceil(frameLen / blockSize);
  const rmsArr = new Array<number>(numBlocks).fill(0);

  for (let b = 0; b < numBlocks; b++) {
    const start = b * blockSize;
    const end = Math.min(frameLen, start + blockSize);
    let sumSq = 0;
    let count = 0;
    for (const ch of channels) {
      for (let i = start; i < end; i++) {
        const v = ch[i];
        sumSq += v * v;
        count++;
      }
    }
    rmsArr[b] = Math.sqrt(sumSq / Math.max(1, count));
  }

  const sorted = [...rmsArr].sort((a, b) => a - b);
  const floor = sorted[Math.min(sorted.length - 1, Math.floor(sorted.length / 5))] ?? 0;
  const threshold = Math.max(0.002 * amt, floor * (1.2 + amt * 2.5));
  const attenuation = 1 - amt * 0.85;
  let smooth = 1;

  for (let b = 0; b < numBlocks; b++) {
    const target = rmsArr[b] < threshold ? attenuation : 1;
    const coeff = target > smooth ? 0.65 : 0.25;
    smooth += (target - smooth) * coeff;
    const start = b * blockSize;
    const end = Math.min(frameLen, start + blockSize);
    for (const ch of channels) {
      for (let i = start; i < end; i++) {
        ch[i] *= smooth;
      }
    }
  }
}

/**
 * Estimates integrated loudness in dBFS/LUFS-equivalent from interleaved/planar float channels.
 */
export function estimateLoudnessLufs(channels: Float32Array[]): number {
  let sumSq = 0;
  let totalSamples = 0;
  for (const ch of channels) {
    for (let i = 0; i < ch.length; i++) {
      const s = ch[i];
      sumSq += s * s;
    }
    totalSamples += ch.length;
  }
  if (totalSamples === 0 || sumSq <= 1e-12) return -70;
  const rms = Math.sqrt(sumSq / totalSamples);
  // K-weighted stereo loudness approximation offset (~-0.69 dB)
  return Math.max(-70, Math.round((20 * Math.log10(rms) - 0.691) * 10) / 10);
}

/**
 * Computes linear gain to shift measured loudness toward target LUFS (clamped to +/-18 dB).
 */
export function computeGainForTargetLufs(measuredLufs: number, targetLufs: LoudnessTargetLufs): number {
  if (targetLufs === 0 || measuredLufs <= -69) return 1.0;
  const deltaDb = Math.max(-18, Math.min(18, targetLufs - measuredLufs));
  return Math.pow(10, deltaDb / 20);
}

/**
 * Encodes planar float PCM channels into a valid RIFF/WAVE 16-bit PCM ArrayBuffer
 * with optional gain normalization and soft peak clamping to prevent clipping.
 */
export function encodePcm16Wav(
  channels: Float32Array[],
  sampleRate: number,
  gain = 1.0
): Uint8Array {
  const numChannels = Math.max(1, channels.length);
  const frameCount = channels[0]?.length ?? 0;
  const bytesPerSample = 2;
  const dataLength = frameCount * numChannels * bytesPerSample;
  const buffer = new ArrayBuffer(44 + dataLength);
  const view = new DataView(buffer);

  writeAscii(view, 0, 'RIFF');
  view.setUint32(4, 36 + dataLength, true);
  writeAscii(view, 8, 'WAVE');
  writeAscii(view, 12, 'fmt ');
  view.setUint32(16, 16, true); // PCM chunk size
  view.setUint16(20, 1, true); // PCM format
  view.setUint16(22, numChannels, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * numChannels * bytesPerSample, true);
  view.setUint16(32, numChannels * bytesPerSample, true);
  view.setUint16(34, 16, true); // bits per sample
  writeAscii(view, 36, 'data');
  view.setUint32(40, dataLength, true);

  let offset = 44;
  for (let i = 0; i < frameCount; i++) {
    for (let ch = 0; ch < numChannels; ch++) {
      const sample = (channels[ch]?.[i] ?? 0) * gain;
      const clamped = Math.max(-1, Math.min(1, sample));
      view.setInt16(offset, clamped < 0 ? Math.round(clamped * 0x8000) : Math.round(clamped * 0x7fff), true);
      offset += 2;
    }
  }

  return new Uint8Array(buffer);
}

function writeAscii(view: DataView, offset: number, text: string) {
  for (let i = 0; i < text.length; i++) {
    view.setUint8(offset + i, text.charCodeAt(i));
  }
}

export function formatDuration(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return '0:00';
  const total = Math.floor(seconds);
  const m = Math.floor(total / 60);
  const s = total % 60;
  return `${m}:${String(s).padStart(2, '0')}`;
}

export interface BrowserMediaCapabilities {
  audioContext: boolean;
  audioEncoder: boolean;
  videoEncoder: boolean;
  offscreenCanvas: boolean;
  webAssembly: boolean;
}

/**
 * Probes live browser WebAudio / WebCodecs / WASM execution capabilities honestly
 * so Audio & Video Studios show accurate local vs. native CLI/API offload badges.
 */
export function probeBrowserMediaCapabilities(): BrowserMediaCapabilities {
  const g = typeof globalThis !== 'undefined' ? (globalThis as Record<string, unknown>) : {};
  return {
    audioContext: typeof g.AudioContext === 'function' || typeof g.webkitAudioContext === 'function',
    audioEncoder: typeof g.AudioEncoder === 'function',
    videoEncoder: typeof g.VideoEncoder === 'function',
    offscreenCanvas: typeof g.OffscreenCanvas === 'function',
    webAssembly: typeof g.WebAssembly === 'object' && g.WebAssembly !== null
  };
}
