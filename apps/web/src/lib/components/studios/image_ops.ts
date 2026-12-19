export type ImageTargetFormat = 'webp' | 'jpeg' | 'png';

export interface DimensionPair {
  width: number;
  height: number;
  resized: boolean;
}

export interface SsimBadgeInfo {
  label: string;
  tone: 'success' | 'primary' | 'warning' | 'danger';
  formatted: string;
}

export const IMAGE_FORMAT_META: Record<
  ImageTargetFormat,
  { label: string; mime: string; ext: string; supportsQuality: boolean; note: string }
> = {
  webp: {
    label: 'WebP',
    mime: 'image/webp',
    ext: 'webp',
    supportsQuality: true,
    note: 'Best balance of small size and perceptual quality for web and mobile.'
  },
  jpeg: {
    label: 'JPEG',
    mime: 'image/jpeg',
    ext: 'jpg',
    supportsQuality: true,
    note: 'Universal photo compatibility; drops alpha transparency onto solid canvas.'
  },
  png: {
    label: 'PNG',
    mime: 'image/png',
    ext: 'png',
    supportsQuality: false,
    note: 'Lossless raster encoding with full alpha channel preservation.'
  }
};

export const RESIZE_PRESETS: Array<{ label: string; maxDimension: number }> = [
  { label: 'Original', maxDimension: 0 },
  { label: '2560px', maxDimension: 2560 },
  { label: '1920px', maxDimension: 1920 },
  { label: '1280px', maxDimension: 1280 },
  { label: '800px', maxDimension: 800 }
];

/**
 * Computes aspect-ratio-preserving target dimensions for a bounding maxDimension.
 * Returns original dimensions unchanged if maxDimension <= 0 or image already fits.
 */
export function estimateDimensions(width: number, height: number, maxDimension: number): DimensionPair {
  if (width <= 0 || height <= 0 || maxDimension <= 0) {
    return { width: Math.max(0, width), height: Math.max(0, height), resized: false };
  }
  const largest = Math.max(width, height);
  if (largest <= maxDimension) {
    return { width, height, resized: false };
  }
  const scale = maxDimension / largest;
  return {
    width: Math.max(1, Math.round(width * scale)),
    height: Math.max(1, Math.round(height * scale)),
    resized: true
  };
}

/**
 * Maps an empirical SSIM score (0..1) into an honest perceptual quality badge.
 */
export function computeSsimBadge(ssim: number): SsimBadgeInfo {
  const clamped = Number.isFinite(ssim) ? Math.max(0, Math.min(1, ssim)) : 0;
  const formatted = clamped.toFixed(4);
  if (clamped >= 0.97) {
    return { label: 'Excellent', tone: 'success', formatted };
  }
  if (clamped >= 0.92) {
    return { label: 'High', tone: 'primary', formatted };
  }
  if (clamped >= 0.85) {
    return { label: 'Balanced', tone: 'warning', formatted };
  }
  return { label: 'Aggressive', tone: 'danger', formatted };
}

/**
 * Builds the output filename with the chosen target format extension.
 */
export function buildImageOutputName(fileName: string, targetFormat: ImageTargetFormat): string {
  const ext = IMAGE_FORMAT_META[targetFormat].ext;
  const base = fileName.includes('.') ? fileName.slice(0, fileName.lastIndexOf('.')) : fileName;
  const safeBase = base.trim() || 'image';
  return `${safeBase}_optimized.${ext}`;
}

/**
 * Explains honestly how EXIF / metadata stripping behaves in browser OffscreenCanvas encoding.
 */
export function describeMetadataPolicy(stripMetadata: boolean): string {
  return stripMetadata
    ? 'EXIF, GPS, IPTC, and XMP segments are dropped automatically when re-encoding via OffscreenCanvas.'
    : 'Browser canvas re-encoding cannot re-inject raw EXIF segments; keep Original format to retain metadata byte-for-byte.';
}

/**
 * Returns true if the filename or MIME type represents a browser-decodable raster image.
 */
export function isImageFile(fileName: string, mimeType: string): boolean {
  if (mimeType.startsWith('image/')) return true;
  const ext = fileName.includes('.') ? fileName.split('.').pop()?.toLowerCase() ?? '' : '';
  return ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'avif', 'heic'].includes(ext);
}
