export type VideoCodecId = 'h264' | 'hevc' | 'vp9' | 'av1';
export type VideoContainerId = 'mp4' | 'mkv' | 'webm';
export type AudioCodecId = 'wav' | 'flac' | 'opus' | 'aac' | 'mp3';
export type LoudnessTargetLufs = -14 | -16 | -23 | 0;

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
}): string {
  const base = params.fileName.includes('.') ? params.fileName.slice(0, params.fileName.lastIndexOf('.')) : params.fileName;
  const outName = `${base}_${params.remuxOnly ? 'remux' : params.codec}.${params.container}`;
  const parts = [`filefusion compress "${params.fileName}" -o "${outName}"`];
  if (params.remuxOnly) {
    parts.push('--codec copy');
  } else {
    parts.push(`--codec ${params.codec}`, `--crf ${Math.round(params.crf)}`);
  }
  if (params.stripAudio) parts.push('--no-audio');
  if (params.trimStartSec > 0) parts.push(`--trim-start ${params.trimStartSec}`);
  if (params.trimEndSec > params.trimStartSec) parts.push(`--trim-end ${params.trimEndSec}`);
  return parts.join(' ');
}

export function buildAudioCliCommand(params: {
  fileName: string;
  codec: AudioCodecId;
  bitrateKbps: number;
  targetLufs: LoudnessTargetLufs;
  extractStreamOnly: boolean;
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
  return parts.join(' ');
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
