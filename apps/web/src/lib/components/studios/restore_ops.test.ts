import { describe, expect, it } from 'vitest';
import { applySauvolaRgba, buildRestoreCliCommand, detectLayoutRegionsRgba } from './restore_ops';

describe('restore_ops', () => {
  it('cleans uneven shadows with Sauvola adaptive thresholding', () => {
    const w = 80;
    const h = 40;
    const rgba = new Uint8ClampedArray(w * h * 4);
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const bg = Math.round(110 + (x / w) * 130);
        const isInk = y === 20 && x >= 10 && x <= 70;
        const v = isInk ? bg - 60 : bg;
        const o = (y * w + x) * 4;
        rgba[o] = v;
        rgba[o + 1] = v;
        rgba[o + 2] = v;
        rgba[o + 3] = 255;
      }
    }
    const out = applySauvolaRgba(rgba, w, h, 10, 0.22);
    expect(out[(5 * w + 12) * 4]).toBe(255);
    expect(out[(5 * w + 68) * 4]).toBe(255);
    expect(out[(20 * w + 20) * 4]).toBe(0);
  });

  it('detects normalized layout boxes sorted top-to-bottom and builds CLI commands', () => {
    const w = 100;
    const h = 120;
    const rgba = new Uint8ClampedArray(w * h * 4).fill(250);
    // Top text block
    for (let y = 10; y < 26; y += 3) {
      for (let x = 12; x < 88; x++) {
        const o = (y * w + x) * 4;
        rgba[o] = 20;
        rgba[o + 1] = 20;
        rgba[o + 2] = 20;
        rgba[o + 3] = 255;
      }
    }
    // Bottom photo patch
    for (let y = 70; y < 105; y++) {
      for (let x = 20; x < 80; x++) {
        const v = 100 + ((x + y) % 50);
        const o = (y * w + x) * 4;
        rgba[o] = v;
        rgba[o + 1] = v;
        rgba[o + 2] = v;
        rgba[o + 3] = 255;
      }
    }
    const regions = detectLayoutRegionsRgba(rgba, w, h);
    expect(regions.length).toBeGreaterThanOrEqual(2);
    expect(regions[0].y).toBeLessThan(regions[1].y);
    expect(regions.some((r) => r.kind === 'photo')).toBe(true);

    const cmd = buildRestoreCliCommand({
      fileName: 'scan_1924.png',
      sauvola: true,
      upscale2x: true,
      exportFormat: 'pdfa-1b'
    });
    expect(cmd).toBe('filefusion restore "scan_1924.png" -o "scan_1924_restored.pdf" --format pdfa-1b --sauvola --upscale-2x');
  });
});
