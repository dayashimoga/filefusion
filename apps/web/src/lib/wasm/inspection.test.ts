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

  it('detects ISO Base Media ftyp containers (mp4, mov, heic, m4a)', () => {
    const enc = (str: string) => new Uint8Array(Array.from(str, (c) => c.charCodeAt(0)));
    const cases: Array<[Uint8Array, string, string, string, string]> = [
      [enc('\x00\x00\x00 ftypisom\x00\x00\x02\x00isomiso2'), 'sample-5s.mp4', 'mp4', 'video/mp4', 'video_transcode_av1'],
      [enc('\x00\x00\x00\x18ftypmp42\x00\x00\x00\x00mp42isom'), 'clip.mp4', 'mp4', 'video/mp4', 'video_transcode_av1'],
      [enc('\x00\x00\x00\x14ftypqt  \x20\x05\x03\x00qt  '), 'movie.mov', 'mov', 'video/quicktime', 'video_transcode_av1'],
      [enc('\x00\x00\x00\x18ftypheic\x00\x00\x00\x00heicmif1'), 'photo.heic', 'heic', 'image/heic', 'image_compress_lossless'],
      [enc('\x00\x00\x00\x18ftypM4A \x00\x00\x00\x00M4A mp42'), 'track.m4a', 'm4a', 'audio/mp4', 'audio_transcode_opus']
    ];

    for (const [bytes, name, expectedFmt, expectedMime, expectedAction] of cases) {
      const report = inspectFileBytes(name, bytes);
      expect(report.format).toBe(expectedFmt);
      expect(report.mimeType).toBe(expectedMime);
      expect(report.isSpoofed).toBe(false);
      expect(report.suggestedActions).toContain(expectedAction);
    }
  });

  it('formats bytes into human-readable strings', () => {
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(1536)).toBe('1.5 KB');
    expect(formatBytes(1048576)).toBe('1.0 MB');
    expect(formatBytes(1073741824)).toBe('1.00 GB');
  });
});
