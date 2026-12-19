import type { StudioId } from '$lib/navigation/studios';
import type { WasmInspectionReport } from '@filefusion/wasm';

export interface ConvertSourceAssessment {
  isTextConvertible: boolean;
  detectedLabel: string;
  recommendedStudioId?: StudioId;
  recommendedStudioLabel?: string;
  reason?: string;
}

const IMAGE_FORMATS = new Set(['png', 'jpeg', 'jpg', 'webp', 'avif', 'heic', 'gif', 'bmp', 'tiff', 'ico', 'riff']);
const VIDEO_FORMATS = new Set(['mp4', 'mov', 'mkv', 'webm', 'avi', 'm4v']);
const AUDIO_FORMATS = new Set(['m4a', 'm4b', 'm4p', 'mp3', 'wav', 'flac', 'ogg', 'opus', 'aac']);
const ARCHIVE_FORMATS = new Set(['zip', 'tar', 'gz', 'tgz', 'zst', 'bz2', 'xz', 'lz4', '7z', 'ffenc']);
const TEXT_FORMATS = new Set(['txt', 'md', 'markdown', 'html', 'htm', 'json', 'yaml', 'yml', 'csv', 'tsv', 'xml', 'svg', 'toml', 'ini', 'log']);

function getExt(name: string): string {
  const idx = name.lastIndexOf('.');
  return idx >= 0 ? name.slice(idx + 1).toLowerCase() : '';
}

/**
 * Guards Web Convert Studio's text-based preview & conversion pipeline against raw binary files.
 * Returns a 1-click studio routing recommendation for binary media, PDF, and archive inputs.
 */
export function evaluateConvertSource(
  report: Pick<WasmInspectionReport, 'format' | 'mimeType' | 'fileName'>
): ConvertSourceAssessment {
  const fmt = (report.format || '').toLowerCase();
  const mime = (report.mimeType || '').toLowerCase();
  const ext = getExt(report.fileName);
  const label = (fmt && fmt !== 'unknown' ? fmt : ext || 'BINARY').toUpperCase();

  if (mime === 'application/pdf' || fmt === 'pdf' || ext === 'pdf') {
    return {
      isTextConvertible: false,
      detectedLabel: 'PDF',
      recommendedStudioId: 'pdf',
      recommendedStudioLabel: 'PDF Studio',
      reason: 'PDF documents are binary containers and cannot be previewed or converted as raw markup text.'
    };
  }

  if ((mime.startsWith('image/') && mime !== 'image/svg+xml') || IMAGE_FORMATS.has(fmt) || (IMAGE_FORMATS.has(ext) && fmt !== 'txt')) {
    return {
      isTextConvertible: false,
      detectedLabel: label,
      recommendedStudioId: 'image',
      recommendedStudioLabel: 'Image Studio',
      reason: 'Binary image files cannot be rendered as text source. Open this image in Image Studio to convert or compress it.'
    };
  }

  if (mime.startsWith('video/') || VIDEO_FORMATS.has(fmt) || VIDEO_FORMATS.has(ext)) {
    return {
      isTextConvertible: false,
      detectedLabel: label,
      recommendedStudioId: 'video',
      recommendedStudioLabel: 'Video Studio',
      reason: 'Binary video containers cannot be previewed as markup text. Open this video in Video Studio instead.'
    };
  }

  if (mime.startsWith('audio/') || AUDIO_FORMATS.has(fmt) || AUDIO_FORMATS.has(ext)) {
    return {
      isTextConvertible: false,
      detectedLabel: label,
      recommendedStudioId: 'audio',
      recommendedStudioLabel: 'Audio Studio',
      reason: 'Binary audio files cannot be previewed as markup text. Open this track in Audio Studio instead.'
    };
  }

  if (
    mime === 'application/zip' ||
    mime === 'application/x-7z-compressed' ||
    mime === 'application/x-tar' ||
    ARCHIVE_FORMATS.has(fmt) ||
    ARCHIVE_FORMATS.has(ext)
  ) {
    return {
      isTextConvertible: false,
      detectedLabel: label,
      recommendedStudioId: 'archive',
      recommendedStudioLabel: 'Archive Studio',
      reason: 'Compressed archive containers cannot be converted as raw text. Open this file in Archive Studio to inspect contents.'
    };
  }

  if (fmt === 'exe' || mime === 'application/x-dosexec' || (fmt === 'unknown' && mime === 'application/octet-stream')) {
    return {
      isTextConvertible: false,
      detectedLabel: label,
      recommendedStudioId: 'intelligence',
      recommendedStudioLabel: 'Intelligence Studio',
      reason: 'Unrecognized or executable binary payload blocked from text preview for safety.'
    };
  }

  if (
    mime.startsWith('text/') ||
    mime === 'application/json' ||
    mime === 'application/xml' ||
    mime === 'image/svg+xml' ||
    TEXT_FORMATS.has(fmt) ||
    TEXT_FORMATS.has(ext)
  ) {
    return {
      isTextConvertible: true,
      detectedLabel: label
    };
  }

  return {
    isTextConvertible: false,
    detectedLabel: label,
    recommendedStudioId: 'intelligence',
    recommendedStudioLabel: 'Intelligence Studio',
    reason: 'Non-text file detected. Raw bytes are hidden to prevent unreadable output.'
  };
}
