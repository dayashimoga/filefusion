import { describe, expect, it } from 'vitest';
import {
  buildScannerCliCommand,
  buildScannerExportPayload,
  defaultScannerQuad,
  grayscaleToRgba,
  packScannedBatchZip,
  rgbaToGrayscale,
  updateQuadCorner
} from './scanner_ops';

describe('scanner_ops (20.3.2)', () => {
  it('clamps corner drag updates inside normalized [0, 1] bounds', () => {
    const q = updateQuadCorner(defaultScannerQuad(), 'topLeft', -0.25, 1.4);
    expect(q.topLeft).toEqual({ x: 0, y: 1 });
    expect(q.bottomRight).toEqual({ x: 0.94, y: 0.94 });
  });

  it('round-trips RGBA <-> grayscale luma cleanly', () => {
    const rgba = new Uint8ClampedArray([100, 100, 100, 255, 220, 220, 220, 255]);
    const gray = rgbaToGrayscale(rgba, 2, 1);
    expect(Array.from(gray)).toEqual([100, 220]);
    const back = grayscaleToRgba(gray, 2, 1);
    expect(back[0]).toBe(100);
    expect(back[3]).toBe(255);
    expect(back[4]).toBe(220);
  });

  it('builds real PNG, PDF/A, DOCX, and batch ZIP exports plus CLI parity command', () => {
    const fakePng = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    const pngOut = buildScannerExportPayload({
      format: 'png',
      baseName: 'receipt.jpg',
      pngBytes: fakePng,
      outputWidth: 640,
      outputHeight: 480,
      clarityMode: 'document_text',
      perspectiveApplied: true,
      curvedBaselineMaxPx: 3.2
    });
    expect(pngOut.fileName).toBe('receipt_scanned.png');
    expect(pngOut.bytes).toEqual(fakePng);

    const pdfOut = buildScannerExportPayload({
      format: 'pdfa',
      baseName: 'receipt.jpg',
      pngBytes: fakePng,
      outputWidth: 640,
      outputHeight: 480,
      clarityMode: 'document_text',
      perspectiveApplied: true,
      curvedBaselineMaxPx: 3.2
    });
    expect(pdfOut.mime).toBe('application/pdf');
    expect(new TextDecoder().decode(pdfOut.bytes.slice(0, 8))).toContain('%PDF-');

    const docxOut = buildScannerExportPayload({
      format: 'docx',
      baseName: 'receipt.jpg',
      pngBytes: fakePng,
      outputWidth: 640,
      outputHeight: 480,
      clarityMode: 'diagram_contrast',
      perspectiveApplied: false,
      curvedBaselineMaxPx: 0
    });
    expect(docxOut.fileName).toBe('receipt_scanned.docx');
    expect(docxOut.bytes[0]).toBe(0x50);
    expect(docxOut.bytes[1]).toBe(0x4b);

    const zipBytes = packScannedBatchZip([
      { fileName: pngOut.fileName, bytes: pngOut.bytes },
      { fileName: pdfOut.fileName, bytes: pdfOut.bytes }
    ]);
    expect(zipBytes[0]).toBe(0x50);
    expect(zipBytes[1]).toBe(0x4b);

    const cmd = buildScannerCliCommand({
      fileName: 'receipt.pgm',
      clarityMode: 'diagram_contrast',
      rectifyCurves: false,
      upscale2x: true
    });
    expect(cmd).toContain('filefusion ai scan-rectify "receipt.pgm"');
    expect(cmd).toContain('--clarity diagram-contrast');
    expect(cmd).toContain('--no-curves');
    expect(cmd).toContain('--upscale');
  });
});
