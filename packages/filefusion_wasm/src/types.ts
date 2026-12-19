/**
 * FileFusion WebAssembly Typed RPC Contracts
 * Reference: docs/CONTRACTS.md §5.2 and ADR-005
 */

export interface WasmInspectionReport {
  fileName: string;
  sizeBytes: number;
  format: string;
  mimeType: string;
  isSpoofed: boolean;
  entropy: number;
  blake3Hash: string;
  suggestedActions: string[];
  magicBytesHex?: string;
  spoofReason?: string;
}

export interface WasmCompressionOptions {
  quality?: number;
  profile?: 'lossless_fast' | 'balanced' | 'max_compression';
  stripMetadata?: boolean;
  maxDimension?: number;
  targetFormat?: string;
}

export interface WasmCompressionOutcome {
  bytesIn: number;
  bytesOut: number;
  compressionRatio: number;
  format: string;
  isNoop: boolean;
  durationMs: number;
}

export interface WasmConversionOptions {
  indent?: number;
  minify?: boolean;
  delimiter?: string;
}

export interface WasmConversionOutcome {
  bytesIn: number;
  bytesOut: number;
  sourceFormat: string;
  targetFormat: string;
  durationMs: number;
}

export interface WasmArchiveEntry {
  name: string;
  sizeBytes: number;
}

export interface WasmArchiveInspectReport {
  format: string;
  entries: WasmArchiveEntry[];
  totalUncompressedBytes: number;
}

export interface WasmDiffReport {
  leftName: string;
  rightName: string;
  isIdentical: boolean;
  sizeDelta: number;
  similarityRatio: number;
  summary: string;
}

export interface WasmDoctorReport {
  tier1Codecs: string[];
  memoryBudgetMb: number;
  wasmTarget: string;
  status: string;
}

export interface WasmPdfPreviewPage {
  pageNumber: number;
  text: string;
}

export interface WasmPdfPreviewPayload {
  pdfVersion: string;
  totalPages: number;
  isLinearized: boolean;
  isEncrypted: boolean;
  imageCount: number;
  pages: WasmPdfPreviewPage[];
}

export interface WasmImageCropRect {
  /** Normalized 0..1 coordinates relative to rotated/flipped canvas. */
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface WasmImageRedactionRegion {
  /** Normalized 0..1 coordinates relative to post-crop output canvas. */
  x: number;
  y: number;
  width: number;
  height: number;
  mode: 'blur' | 'pixelate';
  /** Blur radius px or pixelate block size px (default: 12). */
  strength?: number;
}

export interface WasmImageTransformOptions {
  targetFormat: 'webp' | 'jpeg' | 'png' | 'avif';
  quality: number;
  maxDimension?: number;
  stripMetadata?: boolean;
  rotateDeg?: 0 | 90 | 180 | 270;
  flipH?: boolean;
  flipV?: boolean;
  crop?: WasmImageCropRect;
  redactions?: WasmImageRedactionRegion[];
}

export interface WasmImageTransformOutcome {
  bytesIn: number;
  bytesOut: number;
  format: string;
  actualMime?: string;
  width: number;
  height: number;
  ssim: number;
  psnrDb?: number;
  isNoop: boolean;
  encoderFallbackNote?: string;
  durationMs: number;
}

export interface WasmArchivePackEntry {
  name: string;
  buffer: ArrayBuffer;
}

export interface WasmArchivePackOutcome {
  format: 'zip' | 'tar';
  entryCount: number;
  bytesIn: number;
  bytesOut: number;
}

export interface WasmPoint2D {
  x: number;
  y: number;
}

export interface WasmDocumentQuad {
  topLeft: WasmPoint2D;
  topRight: WasmPoint2D;
  bottomRight: WasmPoint2D;
  bottomLeft: WasmPoint2D;
}

export type WasmClarityMode = 'balanced' | 'document_text' | 'photo_preserve' | 'diagram_contrast';

export interface WasmScanRectifyOptions {
  autoDetectQuad?: boolean;
  manualQuad?: WasmDocumentQuad;
  rectifyCurvesAndRegions?: boolean;
  autoDeskew?: boolean;
  clarityMode?: WasmClarityMode;
  upscaleLowDpi?: boolean;
}

export interface WasmRegionRectification {
  index: number;
  x: number;
  y: number;
  width: number;
  height: number;
  detectedAngleDeg: number;
  corrected: boolean;
}

export interface WasmScanRectifyReport {
  detectedQuad: WasmDocumentQuad;
  quadAutoDetected: boolean;
  perspectiveApplied: boolean;
  curvedBaselineMaxPx: number;
  regionsRectified: WasmRegionRectification[];
  activePerspectiveBackend: string;
  activeSrBackend: string;
  outputWidth: number;
  outputHeight: number;
  warnings: string[];
}

export interface MemoryBudgetStatus {
  totalBudgetBytes: number;
  reservedBytes: number;
  availableBytes: number;
  activeAllocations: number;
}

export type WorkerCommand =
  | { type: 'PING'; id: string }
  | { type: 'INSPECT'; id: string; buffer: ArrayBuffer; fileName: string }
  | { type: 'COMPRESS'; id: string; buffer: ArrayBuffer; fileName: string; options: WasmCompressionOptions }
  | {
      type: 'CONVERT';
      id: string;
      buffer: ArrayBuffer;
      fileName: string;
      fromFormat: string;
      toFormat: string;
      options?: WasmConversionOptions;
    }
  | { type: 'INSPECT_ARCHIVE'; id: string; buffer: ArrayBuffer; fileName: string }
  | { type: 'EXTRACT_PDF_PREVIEW'; id: string; buffer: ArrayBuffer; fileName: string }
  | {
      type: 'IMAGE_TRANSFORM';
      id: string;
      buffer: ArrayBuffer;
      fileName: string;
      options: WasmImageTransformOptions;
    }
  | {
      type: 'PACK_ARCHIVE';
      id: string;
      entries: WasmArchivePackEntry[];
      format: 'zip' | 'tar';
    }
  | {
      type: 'SCAN_RECTIFY_DOCUMENT';
      id: string;
      lumaBuffer: ArrayBuffer;
      width: number;
      height: number;
      options?: WasmScanRectifyOptions;
    }
  | {
      type: 'DIFF';
      id: string;
      left: { name: string; buffer: ArrayBuffer };
      right: { name: string; buffer: ArrayBuffer };
    }
  | { type: 'DOCTOR'; id: string }
  | { type: 'CANCEL'; id: string };

export type WorkerEvent =
  | { type: 'PONG'; id: string; timestamp: number }
  | {
      type: 'PROGRESS';
      id: string;
      percent: number;
      stage: string;
      bytesProcessed: number;
      totalBytes: number;
      phase?: 'inspect' | 'process' | 'verify' | 'done';
      jobId?: string;
      etaMs?: number;
      currentItem?: string;
    }
  | {
      type: 'COMPLETED';
      id: string;
      result:
        | WasmInspectionReport
        | WasmDiffReport
        | WasmConversionOutcome
        | WasmDoctorReport
        | WasmArchiveInspectReport
        | WasmPdfPreviewPayload
        | WasmImageTransformOutcome
        | WasmArchivePackOutcome
        | WasmScanRectifyReport;
      outputBuffer?: ArrayBuffer;
    }
  | { type: 'CANCELLED'; id: string; message: string }
  | { type: 'ERROR'; id: string; code: string; message: string; retryable?: boolean };
