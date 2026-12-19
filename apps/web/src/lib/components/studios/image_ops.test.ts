import { describe, expect, it } from 'vitest';
import {
  applySharpenKernelRgba,
  buildCanvasFilterString,
  buildImageOutputName,
  clampCropRect,
  computeCenteredCropRect,
  computeSsimBadge,
  DEFAULT_IMAGE_ADJUSTMENTS,
  describeMetadataPolicy,
  estimateDimensions,
  FULL_CROP,
  hasImageAdjustments,
  IMAGE_FORMAT_META,
  isCropActive,
  isImageFile,
  resolveOutputFormatFromMime
} from './image_ops';

describe('image_ops', () => {
  it('preserves aspect ratio when resizing beyond maxDimension', () => {
    expect(estimateDimensions(4000, 2000, 1280)).toEqual({ width: 1280, height: 640, resized: true });
    expect(estimateDimensions(1000, 2000, 1000)).toEqual({ width: 500, height: 1000, resized: true });
    expect(estimateDimensions(800, 600, 1920)).toEqual({ width: 800, height: 600, resized: false });
    expect(estimateDimensions(800, 600, 0)).toEqual({ width: 800, height: 600, resized: false });
  });

  it('maps SSIM scores to honest perceptual tiers', () => {
    expect(computeSsimBadge(0.9921)).toEqual({ label: 'Excellent', tone: 'success', formatted: '0.9921' });
    expect(computeSsimBadge(0.941)).toEqual({ label: 'High', tone: 'primary', formatted: '0.9410' });
    expect(computeSsimBadge(0.88)).toEqual({ label: 'Balanced', tone: 'warning', formatted: '0.8800' });
    expect(computeSsimBadge(0.72)).toEqual({ label: 'Aggressive', tone: 'danger', formatted: '0.7200' });
    expect(computeSsimBadge(1.4).formatted).toBe('1.0000');
  });

  it('supports AVIF metadata, centered aspect crops, and actual MIME fallback resolution', () => {
    expect(IMAGE_FORMAT_META.avif.mime).toBe('image/avif');
    expect(buildImageOutputName('scan.png', 'avif')).toBe('scan_optimized.avif');
    expect(resolveOutputFormatFromMime('avif', 'image/webp')).toBe('webp');
    expect(resolveOutputFormatFromMime('avif', 'image/avif')).toBe('avif');

    const squareFromWide = computeCenteredCropRect(2000, 1000, 1);
    expect(squareFromWide).toEqual({ x: 0.25, y: 0, width: 0.5, height: 1 });
    expect(isCropActive(squareFromWide)).toBe(true);
    expect(isCropActive(FULL_CROP)).toBe(false);

    const tallFromSquare = computeCenteredCropRect(1000, 1000, 9 / 16);
    expect(tallFromSquare.height).toBe(1);
    expect(tallFromSquare.width).toBeCloseTo(0.5625, 3);

    expect(clampCropRect({ x: -0.2, y: 0.9, width: 2, height: 2 })).toEqual({
      x: 0,
      y: 0.9,
      width: 1,
      height: 0.1
    });
  });

  it('builds sanitized output filenames and identifies image files', () => {
    expect(buildImageOutputName('photo.raw.png', 'webp')).toBe('photo.raw_optimized.webp');
    expect(buildImageOutputName('avatar', 'jpeg')).toBe('avatar_optimized.jpg');
    expect(isImageFile('shot.webp', '')).toBe(true);
    expect(isImageFile('doc.pdf', 'application/pdf')).toBe(false);
    expect(describeMetadataPolicy(true)).toContain('EXIF');
  });

  it('computes color/exposure filters, sharpen convolution, and straighten state (20.4.1)', () => {
    expect(hasImageAdjustments(DEFAULT_IMAGE_ADJUSTMENTS)).toBe(false);
    const adj = { exposureEv: 1, contrast: 1.2, saturation: 0.8, sharpen: 0.5, straightenDeg: -2.5 };
    expect(hasImageAdjustments(adj)).toBe(true);
    expect(buildCanvasFilterString(adj)).toBe('brightness(2.000) contrast(1.200) saturate(0.800)');

    // 3x3 RGBA image with a brighter center pixel; sharpening must amplify contrast while preserving alpha.
    const rgba = new Uint8ClampedArray(3 * 3 * 4).fill(100);
    for (let i = 3; i < rgba.length; i += 4) rgba[i] = 255;
    const c = (1 * 3 + 1) * 4;
    rgba[c] = 150;
    rgba[c + 1] = 150;
    rgba[c + 2] = 150;
    const sharp = applySharpenKernelRgba(rgba, 3, 3, 0.5);
    expect(sharp[c]).toBeGreaterThan(150);
    expect(sharp[c + 3]).toBe(255);
  });
});
