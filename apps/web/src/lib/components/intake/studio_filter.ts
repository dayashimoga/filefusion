import type { StudioId } from '$lib/navigation/studios';

export interface FilterableItem {
  file: { name: string; type?: string };
  report: { format: string; mimeType: string };
}

export interface StudioFilterResult<T extends FilterableItem> {
  visible: T[];
  hiddenCount: number;
  totalCount: number;
}

const VIDEO_EXTS = new Set(['mp4', 'mov', 'mkv', 'webm', 'avi', 'm4v']);
const AUDIO_EXTS = new Set(['m4a', 'm4b', 'm4p', 'mp3', 'wav', 'flac', 'ogg', 'opus', 'aac']);
const IMAGE_EXTS = new Set(['png', 'jpg', 'jpeg', 'webp', 'avif', 'heic', 'gif', 'bmp', 'tiff', 'svg', 'ico', 'riff']);
const ARCHIVE_EXTS = new Set(['zip', 'tar', 'gz', 'tgz', 'zst', 'bz2', 'xz', 'lz4', '7z', 'ffenc']);

function getExtension(name: string): string {
  const idx = name.lastIndexOf('.');
  return idx >= 0 ? name.slice(idx + 1).toLowerCase() : '';
}

/**
 * Determines whether an inspected file belongs in the active studio's intake list.
 * Keeps Audio, Video, Image, Archive, and PDF studios cleanly isolated from cross-studio bleed.
 */
export function isItemCompatibleWithStudio(studioId: StudioId, item: FilterableItem): boolean {
  const mime = (item.report.mimeType || item.file.type || '').toLowerCase();
  const fmt = (item.report.format || '').toLowerCase();
  const ext = getExtension(item.file.name);

  switch (studioId) {
    case 'video':
      return mime.startsWith('video/') || VIDEO_EXTS.has(fmt) || VIDEO_EXTS.has(ext);
    case 'audio':
      return mime.startsWith('audio/') || AUDIO_EXTS.has(fmt) || AUDIO_EXTS.has(ext);
    case 'image':
      return mime.startsWith('image/') || IMAGE_EXTS.has(fmt) || (IMAGE_EXTS.has(ext) && fmt !== 'mp4' && fmt !== 'mov');
    case 'archive':
      return (
        mime === 'application/zip' ||
        mime === 'application/x-7z-compressed' ||
        mime === 'application/x-tar' ||
        ARCHIVE_EXTS.has(fmt) ||
        ARCHIVE_EXTS.has(ext)
      );
    case 'pdf':
      return mime === 'application/pdf' || fmt === 'pdf' || ext === 'pdf';
    default:
      return true;
  }
}

/**
 * Filters a shared workspace intake list down to files compatible with `studioId`,
 * reporting how many incompatible items were hidden.
 */
export function filterItemsForStudio<T extends FilterableItem>(
  studioId: StudioId,
  items: T[]
): StudioFilterResult<T> {
  const visible = items.filter((item) => isItemCompatibleWithStudio(studioId, item));
  return {
    visible,
    hiddenCount: items.length - visible.length,
    totalCount: items.length
  };
}
