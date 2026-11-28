import { describe, it, expect } from 'vitest';
import { computeShannonEntropy, inspectFileBytes, formatBytes } from '$lib/wasm/inspection';

describe('Web File Inspection and Entropy Analysis', () => {
  it('computes Shannon entropy correctly', () => {
    // Empty array has 0 entropy
    expect(computeShannonEntropy(new Uint8Array([]))).toBe(0);

    // Uniform bytes (all zeroes) has 0 entropy
    const zeroes = new Uint8Array(100).fill(0);
    expect(computeShannonEntropy(zeroes)).toBe(0);

    // Diverse bytes should have high entropy
    const randomLike = new Uint8Array(256);
    for (let i = 0; i < 256; i++) {
      randomLike[i] = i;
    }
    const entropy = computeShannonEntropy(randomLike);
    expect(entropy).toBeCloseTo(8.0, 1);
  });

  it('detects PNG magic bytes and MIME type', () => {
    const pngBytes = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00]);
    const report = inspectFileBytes('photo.png', pngBytes);

    expect(report.format).toBe('png');
    expect(report.mimeType).toBe('image/png');
    expect(report.isSpoofed).toBe(false);
    expect(report.magicBytesHex).toContain('89 50 4E 47');
    expect(report.suggestedActions).toContain('image_compress_lossless');
  });

  it('detects PDF magic bytes and MIME type', () => {
    const pdfBytes = new Uint8Array([0x25, 0x50, 0x44, 0x46, 0x2d, 0x31, 0x2e, 0x37]);
    const report = inspectFileBytes('document.pdf', pdfBytes);

    expect(report.format).toBe('pdf');
    expect(report.mimeType).toBe('application/pdf');
    expect(report.isSpoofed).toBe(false);
    expect(report.suggestedActions).toContain('pdf_compress');
  });

  it('detects ZIP archive magic bytes', () => {
    const zipBytes = new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x14, 0x00]);
    const report = inspectFileBytes('bundle.zip', zipBytes);

    expect(report.format).toBe('zip');
    expect(report.mimeType).toBe('application/zip');
    expect(report.isSpoofed).toBe(false);
  });

  it('detects spoofing when image has executable (MZ) magic bytes', () => {
    const fakeImageBytes = new Uint8Array([0x4d, 0x5a, 0x90, 0x00, 0x03, 0x00]);
    const report = inspectFileBytes('malicious.png', fakeImageBytes);

    expect(report.format).toBe('exe');
    expect(report.isSpoofed).toBe(true);
    expect(report.spoofReason).toContain('executable binary signature');
  });

  it('formats bytes into human-readable strings', () => {
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(1536)).toBe('1.5 KB');
    expect(formatBytes(1048576)).toBe('1.0 MB');
    expect(formatBytes(1073741824)).toBe('1.00 GB');
  });
});
