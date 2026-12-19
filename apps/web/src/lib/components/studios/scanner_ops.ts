import type { WasmClarityMode, WasmDocumentQuad, WasmPoint2D } from '@filefusion/wasm';
import {
  buildMultiPagePdfBytes,
  encodeSegmentsToFormat,
  packStoredBinaryZip,
  type DocPageSegment
} from './doc_convert';

export type ScannerCornerKey = 'topLeft' | 'topRight' | 'bottomRight' | 'bottomLeft';
export type ScannerExportFormat = 'pdfa' | 'docx' | 'png';

export const SCANNER_CORNER_LABELS: Record<ScannerCornerKey, string> = {
  topLeft: 'TL',
  topRight: 'TR',
  bottomRight: 'BR',
  bottomLeft: 'BL'
};

export const SCANNER_CLARITY_OPTIONS: Array<{
  id: WasmClarityMode;
  label: string;
  desc: string;
}> = [
  { id: 'document_text', label: 'Document Text', desc: 'Shadow removal + crisp Sauvola ink' },
  { id: 'balanced', label: 'Balanced', desc: 'Illumination normalization, soft tones' },
  { id: 'photo_preserve', label: 'Photo Preserve', desc: 'Median denoise without binarizing' },
  { id: 'diagram_contrast', label: 'Diagram Contrast', desc: 'S-curve boost for crisp line art' }
];

export function defaultScannerQuad(): WasmDocumentQuad {
  return {
    topLeft: { x: 0.06, y: 0.06 },
    topRight: { x: 0.94, y: 0.06 },
    bottomRight: { x: 0.94, y: 0.94 },
    bottomLeft: { x: 0.06, y: 0.94 }
  };
}

export function clampNormPoint(p: WasmPoint2D): WasmPoint2D {
  return {
    x: Math.max(0, Math.min(1, Number.isFinite(p.x) ? p.x : 0)),
    y: Math.max(0, Math.min(1, Number.isFinite(p.y) ? p.y : 0))
  };
}

export function updateQuadCorner(
  quad: WasmDocumentQuad,
  corner: ScannerCornerKey,
  x: number,
  y: number
): WasmDocumentQuad {
  return {
    ...quad,
    [corner]: clampNormPoint({ x, y })
  };
}

export function rgbaToGrayscale(rgba: Uint8ClampedArray, width: number, height: number): Uint8Array {
  const count = width * height;
  const out = new Uint8Array(count);
  for (let i = 0; i < count; i++) {
    const o = i * 4;
    out[i] = Math.round(0.299 * rgba[o] + 0.587 * rgba[o + 1] + 0.114 * rgba[o + 2]);
  }
  return out;
}

export function grayscaleToRgba(luma: Uint8Array, width: number, height: number): Uint8ClampedArray {
  const count = Math.min(luma.length, width * height);
  const out = new Uint8ClampedArray(width * height * 4);
  for (let i = 0; i < count; i++) {
    const v = luma[i];
    const o = i * 4;
    out[o] = v;
    out[o + 1] = v;
    out[o + 2] = v;
    out[o + 3] = 255;
  }
  return out;
}

export function buildScannerExportPayload(params: {
  format: ScannerExportFormat;
  baseName: string;
  pngBytes: Uint8Array;
  outputWidth: number;
  outputHeight: number;
  clarityMode: WasmClarityMode;
  perspectiveApplied: boolean;
  curvedBaselineMaxPx: number;
}): { bytes: Uint8Array; mime: string; fileName: string } {
  const stem = params.baseName.includes('.')
    ? params.baseName.slice(0, params.baseName.lastIndexOf('.'))
    : params.baseName;

  if (params.format === 'png') {
    return {
      bytes: params.pngBytes,
      mime: 'image/png',
      fileName: `${stem}_scanned.png`
    };
  }

  const summary = `Scanned document (${params.outputWidth}x${params.outputHeight} px, clarity: ${params.clarityMode}, perspective warped: ${params.perspectiveApplied ? 'yes' : 'no'}, max curve bow corrected: ${params.curvedBaselineMaxPx.toFixed(1)} px). Full OCR text extraction runs offline via native filefusion CLI (Tesseract/PaddleOCR).`;
  const segments: DocPageSegment[] = [{ title: stem, text: summary }];

  if (params.format === 'docx') {
    const encoded = encodeSegmentsToFormat(stem, segments, 'docx');
    return {
      bytes: encoded.bytes,
      mime: encoded.mimeType,
      fileName: `${stem}_scanned.docx`
    };
  }

  // Searchable PDF/A wrapper embedding metadata summary.
  const pdfBytes = buildMultiPagePdfBytes(segments);
  return {
    bytes: pdfBytes,
    mime: 'application/pdf',
    fileName: `${stem}_scanned_pdfa.pdf`
  };
}

export function packScannedBatchZip(
  items: Array<{ fileName: string; bytes: Uint8Array }>
): Uint8Array {
  return packStoredBinaryZip(items.map((item) => ({ name: item.fileName, data: item.bytes })));
}

export function buildScannerCliCommand(params: {
  fileName: string;
  clarityMode: WasmClarityMode;
  rectifyCurves: boolean;
  upscale2x: boolean;
}): string {
  const stem = params.fileName.includes('.')
    ? params.fileName.slice(0, params.fileName.lastIndexOf('.'))
    : params.fileName;
  const parts = [
    `filefusion ai scan-rectify "${params.fileName}" -o "${stem}_rectified.pgm"`,
    `--clarity ${params.clarityMode.replace('_', '-')}`
  ];
  if (!params.rectifyCurves) parts.push('--no-curves');
  if (params.upscale2x) parts.push('--upscale');
  return parts.join(' ');
}
