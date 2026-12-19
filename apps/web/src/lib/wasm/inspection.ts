import type { WasmInspectionReport } from '@filefusion/wasm';
import { MAX_SINGLE_FILE_BYTES } from '@filefusion/wasm';

/**
 * Computes Shannon entropy on a Uint8Array: H = -sum(p_i * log2(p_i)).
 * Returns a value between 0.0 (uniform) and 8.0 (completely random / high-density encrypted/compressed).
 */
export function computeShannonEntropy(bytes: Uint8Array): number {
  if (bytes.length === 0) return 0.0;

  const counts = new Uint32Array(256);
  for (let i = 0; i < bytes.length; i++) {
    counts[bytes[i]]++;
  }

  let entropy = 0.0;
  const len = bytes.length;
  for (let i = 0; i < 256; i++) {
    if (counts[i] > 0) {
      const p = counts[i] / len;
      entropy -= p * Math.log2(p);
    }
  }

  return Math.round(entropy * 1000) / 1000;
}

/**
 * Inspects file bytes and metadata to detect magic bytes, MIME type, entropy, and spoofing.
 */
export function inspectFileBytes(fileName: string, bytes: Uint8Array): WasmInspectionReport {
  const ext = fileName.includes('.') ? fileName.split('.').pop()?.toLowerCase() ?? '' : '';
  const size = bytes.length;

  // Extract up to 16 bytes for magic bytes representation
  const magicLength = Math.min(bytes.length, 16);
  const magicHex = Array.from(bytes.subarray(0, magicLength))
    .map((b) => b.toString(16).padStart(2, '0').toUpperCase())
    .join(' ');

  const entropy = computeShannonEntropy(bytes.subarray(0, Math.min(bytes.length, 65536)));

  // Detect signature from magic bytes
  let detectedFormat = 'unknown';
  let detectedMime = 'application/octet-stream';
  let isSpoofed = false;
  let spoofReason: string | undefined = undefined;

  if (bytes.length >= 4 && bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47) {
    detectedFormat = 'png';
    detectedMime = 'image/png';
  } else if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
    detectedFormat = 'jpeg';
    detectedMime = 'image/jpeg';
  } else if (bytes.length >= 4 && bytes[0] === 0x25 && bytes[1] === 0x50 && bytes[2] === 0x44 && bytes[3] === 0x46) {
    detectedFormat = 'pdf';
    detectedMime = 'application/pdf';
  } else if (bytes.length >= 4 && bytes[0] === 0x50 && bytes[1] === 0x4b && bytes[2] === 0x03 && bytes[3] === 0x04) {
    detectedFormat = 'zip';
    detectedMime = 'application/zip';
  } else if (bytes.length >= 4 && bytes[0] === 0x52 && bytes[1] === 0x49 && bytes[2] === 0x46 && bytes[3] === 0x46) {
    detectedFormat = 'riff';
    detectedMime = 'application/x-riff';
  } else if (bytes.length >= 12 && bytes[4] === 0x66 && bytes[5] === 0x74 && bytes[6] === 0x79 && bytes[7] === 0x70) {
    const ftyp = detectIsoBmff(bytes);
    if (ftyp) {
      detectedFormat = ftyp.format;
      detectedMime = ftyp.mime;
    }
  } else if (bytes.length >= 4 && bytes[0] === 0x1a && bytes[1] === 0x45 && bytes[2] === 0xdf && bytes[3] === 0xa3) {
    detectedFormat = 'mkv';
    detectedMime = 'video/x-matroska';
  } else if (bytes.length >= 4 && bytes[0] === 0x4f && bytes[1] === 0x67 && bytes[2] === 0x67 && bytes[3] === 0x53) {
    detectedFormat = 'ogg';
    detectedMime = 'audio/ogg';
  } else if (bytes.length >= 2 && bytes[0] === 0x4d && bytes[1] === 0x5a) {
    detectedFormat = 'exe';
    detectedMime = 'application/x-dosexec';
  } else if (isPlainText(bytes.subarray(0, Math.min(bytes.length, 1024)))) {
    detectedFormat = 'txt';
    detectedMime = 'text/plain';
  }

  // Check for spoofing mismatch (e.g. file is .png or .jpg but magic bytes are MZ executable or ZIP)
  if (['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'heic'].includes(ext)) {
    if (detectedFormat === 'exe') {
      isSpoofed = true;
      spoofReason = `Security Alert: File named '${fileName}' has image extension but contains executable binary signature (MZ).`;
    } else if (detectedFormat !== 'unknown' && !['png', 'jpeg', 'riff', 'avif', 'heic'].includes(detectedFormat)) {
      isSpoofed = true;
      spoofReason = `Extension mismatch: '${fileName}' claims image format but header signature is ${detectedFormat.toUpperCase()}.`;
    }
  } else if (ext === 'pdf' && detectedFormat !== 'pdf' && detectedFormat !== 'unknown') {
    isSpoofed = true;
    spoofReason = `Extension mismatch: '${fileName}' has .pdf extension but signature is ${detectedFormat.toUpperCase()}.`;
  } else if (['mp4', 'mov', 'm4a'].includes(ext) && detectedFormat === 'exe') {
    isSpoofed = true;
    spoofReason = `Security Alert: File named '${fileName}' has media extension but contains executable binary signature (MZ).`;
  }

  const suggested = getSuggestedActions(detectedFormat);

  return {
    fileName,
    sizeBytes: size,
    format: detectedFormat,
    mimeType: detectedMime,
    isSpoofed,
    spoofReason,
    entropy,
    blake3Hash: 'local-wasm-staged',
    suggestedActions: suggested,
    magicBytesHex: magicHex
  };
}

function readAsciiBrand(bytes: Uint8Array, offset: number): string {
  return String.fromCharCode(bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]);
}

function detectIsoBmff(bytes: Uint8Array): { format: string; mime: string } | null {
  const boxLen = ((bytes[0] << 24) | (bytes[1] << 16) | (bytes[2] << 8) | bytes[3]) >>> 0;
  const brandEnd = Math.min(boxLen, bytes.length, 64);
  const major = readAsciiBrand(bytes, 8);

  if (major === 'avif' || major === 'avis') {
    return { format: 'avif', mime: 'image/avif' };
  }
  if (['heic', 'heix', 'mif1', 'msf1', 'hevc'].includes(major)) {
    for (let pos = 16; pos + 4 <= brandEnd; pos += 4) {
      const compat = readAsciiBrand(bytes, pos);
      if (compat === 'avif' || compat === 'avis') {
        return { format: 'avif', mime: 'image/avif' };
      }
    }
    return { format: 'heic', mime: 'image/heic' };
  }
  if (major === 'qt  ') {
    return { format: 'mov', mime: 'video/quicktime' };
  }
  if (['M4A ', 'M4B ', 'M4P '].includes(major)) {
    return { format: 'm4a', mime: 'audio/mp4' };
  }
  if (['isom', 'iso2', 'iso4', 'iso5', 'iso6', 'mp41', 'mp42', 'avc1', 'dash', 'mmp4', 'M4V '].includes(major)) {
    return { format: 'mp4', mime: 'video/mp4' };
  }
  return null;
}

function isPlainText(bytes: Uint8Array): boolean {
  if (bytes.length === 0) return true;
  for (let i = 0; i < bytes.length; i++) {
    const b = bytes[i];
    if (b < 32 && b !== 9 && b !== 10 && b !== 13) {
      return false;
    }
  }
  return true;
}

function getSuggestedActions(format: string): string[] {
  switch (format) {
    case 'pdf':
      return ['pdf_compress', 'pdf_protect', 'pdf_split'];
    case 'png':
    case 'jpeg':
    case 'riff':
    case 'avif':
    case 'heic':
      return ['image_compress_lossless', 'image_to_avif', 'image_to_webp'];
    case 'mp4':
    case 'mov':
    case 'mkv':
      return ['video_transcode_av1', 'video_extract_audio'];
    case 'm4a':
    case 'ogg':
      return ['audio_transcode_opus', 'audio_normalize_loudness'];
    case 'zip':
      return ['archive_inspect', 'archive_safe_extract'];
    case 'txt':
      return ['doc_convert_pdf', 'doc_convert_html'];
    default:
      return ['hex_inspect', 'metadata_scrub'];
  }
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}
