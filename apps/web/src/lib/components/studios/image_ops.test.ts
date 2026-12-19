import { describe, expect, it } from 'vitest';
import {
  buildImageOutputName,
  computeSsimBadge,
  describeMetadataPolicy,
  estimateDimensions,
  isImageFile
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

  it('builds sanitized output filenames and identifies image files', () => {
    expect(buildImageOutputName('photo.raw.png', 'webp')).toBe('photo.raw_optimized.webp');
    expect(buildImageOutputName('avatar', 'jpeg')).toBe('avatar_optimized.jpg');
    expect(isImageFile('shot.webp', '')).toBe(true);
    expect(isImageFile('doc.pdf', 'application/pdf')).toBe(false);
    expect(describeMetadataPolicy(true)).toContain('EXIF');
  });
});
