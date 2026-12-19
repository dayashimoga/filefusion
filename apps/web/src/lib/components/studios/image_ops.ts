export type ImageTargetFormat = 'webp' | 'jpeg' | 'png' | 'avif';
export type AspectRatioPresetId = 'free' | '1:1' | '4:3' | '16:9' | '3:2' | '9:16';
export type RedactionMode = 'blur' | 'pixelate';
export type ImageToolMode = 'none' | 'crop' | 'redact';

export interface CropRect {
  /** Normalized 0..1 coordinates relative to the oriented (rotated/flipped) image. */
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface RedactionBox extends CropRect {
  id: string;
  mode: RedactionMode;
  strength: number;
}

export const FULL_CROP: CropRect = { x: 0, y: 0, width: 1, height: 1 };

export const ASPECT_RATIO_PRESETS: Array<{ id: AspectRatioPresetId; label: string; ratio: number | null }> = [
  { id: 'free', label: 'Free', ratio: null },
  { id: '1:1', label: '1:1', ratio: 1 },
  { id: '4:3', label: '4:3', ratio: 4 / 3 },
  { id: '16:9', label: '16:9', ratio: 16 / 9 },
  { id: '3:2', label: '3:2', ratio: 3 / 2 },
  { id: '9:16', label: '9:16', ratio: 9 / 16 }
];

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
  },
  avif: {
    label: 'AVIF',
    mime: 'image/avif',
    ext: 'avif',
    supportsQuality: true,
    note: 'Next-gen AV1 still compression; falls back cleanly to WebP when browser OffscreenCanvas lacks native AVIF.'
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
 * Clamps a normalized crop or redaction rectangle safely inside `[0, 1] x [0, 1]`.
 */
export function clampCropRect(rect: CropRect): CropRect {
  const x = Math.max(0, Math.min(0.98, rect.x));
  const y = Math.max(0, Math.min(0.98, rect.y));
  const width = Math.max(0.02, Math.min(1 - x, rect.width));
  const height = Math.max(0.02, Math.min(1 - y, rect.height));
  return {
    x: Number(x.toFixed(4)),
    y: Number(y.toFixed(4)),
    width: Number(width.toFixed(4)),
    height: Number(height.toFixed(4))
  };
}

/**
 * Computes a centered normalized crop rectangle matching `targetRatio` (width/height)
 * for an oriented image of pixel dimensions `(width, height)`.
 */
export function computeCenteredCropRect(width: number, height: number, targetRatio: number | null): CropRect {
  if (!targetRatio || width <= 0 || height <= 0) {
    return { ...FULL_CROP };
  }
  const srcRatio = width / height;
  if (Math.abs(srcRatio - targetRatio) < 0.005) {
    return { ...FULL_CROP };
  }
  if (srcRatio > targetRatio) {
    const cropW = targetRatio / srcRatio;
    return clampCropRect({ x: (1 - cropW) / 2, y: 0, width: cropW, height: 1 });
  }
  const cropH = srcRatio / targetRatio;
  return clampCropRect({ x: 0, y: (1 - cropH) / 2, width: 1, height: cropH });
}

/**
 * Checks whether a normalized crop rect meaningfully trims the full image.
 */
export function isCropActive(rect: CropRect): boolean {
  return rect.x > 0.001 || rect.y > 0.001 || rect.width < 0.999 || rect.height < 0.999;
}

/**
 * Maps a MIME type returned by OffscreenCanvas to a matching output file extension.
 */
export function resolveOutputFormatFromMime(requested: ImageTargetFormat, actualMime?: string): ImageTargetFormat {
  if (!actualMime) return requested;
  if (actualMime === 'image/avif') return 'avif';
  if (actualMime === 'image/webp') return 'webp';
  if (actualMime === 'image/jpeg') return 'jpeg';
  if (actualMime === 'image/png') return 'png';
  return requested;
}

/**
 * Returns true if the filename or MIME type represents a browser-decodable raster image.
 */
export function isImageFile(fileName: string, mimeType: string): boolean {
  if (mimeType.startsWith('image/')) return true;
  const ext = fileName.includes('.') ? fileName.split('.').pop()?.toLowerCase() ?? '' : '';
  return ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'avif', 'heic'].includes(ext);
}

/**
 * Interactive color, exposure, sharpen, and perspective-straighten adjustments (`20.4.1`).
 */
export interface ImageAdjustments {
  /** Exposure compensation in EV stops (`-1.0` to `+1.0`). */
  exposureEv: number;
  /** Contrast multiplier (`0.5` to `1.8`, default `1.0`). */
  contrast: number;
  /** Saturation multiplier (`0.0` to `2.0`, default `1.0`). */
  saturation: number;
  /** Unsharp-mask sharpen intensity (`0.0` to `1.0`, default `0.0`). */
  sharpen: number;
  /** Fine perspective-horizon straighten angle in degrees (`-15` to `+15`). */
  straightenDeg: number;
}

export const DEFAULT_IMAGE_ADJUSTMENTS: ImageAdjustments = {
  exposureEv: 0,
  contrast: 1,
  saturation: 1,
  sharpen: 0,
  straightenDeg: 0
};

export function hasImageAdjustments(adj: ImageAdjustments): boolean {
  return (
    Math.abs(adj.exposureEv) > 0.01 ||
    Math.abs(adj.contrast - 1) > 0.01 ||
    Math.abs(adj.saturation - 1) > 0.01 ||
    adj.sharpen > 0.01 ||
    Math.abs(adj.straightenDeg) > 0.05
  );
}

/**
 * Maps exposure EV, contrast, and saturation to a standard CSS/Canvas2D filter string.
 */
export function buildCanvasFilterString(adj: ImageAdjustments): string {
  const brightness = Math.pow(2, adj.exposureEv);
  return `brightness(${brightness.toFixed(3)}) contrast(${adj.contrast.toFixed(3)}) saturate(${adj.saturation.toFixed(3)})`;
}

/**
 * Applies a 3x3 unsharp-mask convolution kernel to an RGBA buffer while preserving alpha.
 */
export function applySharpenKernelRgba(
  rgba: Uint8ClampedArray,
  width: number,
  height: number,
  amount: number
): Uint8ClampedArray {
  const out = new Uint8ClampedArray(rgba);
  const k = Math.max(0, Math.min(1, amount));
  if (k <= 0.01 || width < 3 || height < 3) return out;
  const center = 1 + 4 * k;
  const side = -k;

  for (let y = 1; y < height - 1; y++) {
    for (let x = 1; x < width - 1; x++) {
      const idx = (y * width + x) * 4;
      const up = ((y - 1) * width + x) * 4;
      const dn = ((y + 1) * width + x) * 4;
      const lf = (y * width + (x - 1)) * 4;
      const rt = (y * width + (x + 1)) * 4;
      for (let c = 0; c < 3; c++) {
        const val =
          rgba[idx + c] * center +
          (rgba[up + c] + rgba[dn + c] + rgba[lf + c] + rgba[rt + c]) * side;
        out[idx + c] = Math.max(0, Math.min(255, Math.round(val)));
      }
      out[idx + 3] = rgba[idx + 3];
    }
  }
  return out;
}
