export const PDF_PAGE_BATCH_SIZE = 20;

export type PdfStudioTab =
  | 'compress'
  | 'convert'
  | 'scanner'
  | 'restore'
  | 'reorder'
  | 'merge'
  | 'split'
  | 'rotate'
  | 'redact'
  | 'annotate'
  | 'protect';

export type PdfAnnotationSubtype = 'Highlight' | 'Note' | 'Square' | 'Stamp';

export interface PdfPageItem {
  pageNumber: number;
  included: boolean;
  previewText: string;
}

export interface PdfAnnotationItem {
  id: string;
  page: number;
  kind: PdfAnnotationSubtype;
  label: string;
}

export interface PdfPageBatch {
  index: number;
  startPage: number;
  endPage: number;
  rangeSpec: string;
}

/**
 * Generates lazy 20-page `--page-range` batches for 1,000+ page documents.
 */
export function computePageBatches(totalPages: number, batchSize = PDF_PAGE_BATCH_SIZE): PdfPageBatch[] {
  const safeTotal = Math.max(0, Math.floor(totalPages));
  const safeSize = Math.max(1, Math.floor(batchSize));
  const batches: PdfPageBatch[] = [];
  for (let start = 1, idx = 0; start <= safeTotal; start += safeSize, idx++) {
    const end = Math.min(safeTotal, start + safeSize - 1);
    batches.push({
      index: idx,
      startPage: start,
      endPage: end,
      rangeSpec: start === end ? `${start}` : `${start}-${end}`
    });
  }
  return batches;
}

/**
 * Returns a new page array with `fromIndex` moved to `toIndex`.
 */
export function reorderItems<T>(items: T[], fromIndex: number, toIndex: number): T[] {
  if (fromIndex === toIndex || fromIndex < 0 || toIndex < 0 || fromIndex >= items.length || toIndex >= items.length) {
    return items;
  }
  const copy = [...items];
  const [moved] = copy.splice(fromIndex, 1);
  copy.splice(toIndex, 0, moved);
  return copy;
}

/**
 * Compacts an ordered list of 1-indexed page numbers into a concise range spec
 * (e.g. `[1, 2, 3, 5, 4]` -> `"1-3, 5, 4"`).
 */
export function buildCompactPageRangeSpec(pages: number[]): string {
  if (pages.length === 0) return '';
  const groups: string[] = [];
  let start = pages[0];
  let prev = pages[0];

  for (let i = 1; i < pages.length; i++) {
    const cur = pages[i];
    if (cur === prev + 1) {
      prev = cur;
      continue;
    }
    groups.push(start === prev ? `${start}` : `${start}-${prev}`);
    start = cur;
    prev = cur;
  }
  groups.push(start === prev ? `${start}` : `${start}-${prev}`);
  return groups.join(', ');
}

/**
 * Builds deterministic native `filefusion` CLI commands for every PDF Studio action.
 */
export function buildPdfCliCommand(params: {
  tab: PdfStudioTab;
  fileName: string;
  targetMb: number;
  dpi: number;
  quality: number;
  grayscale: boolean;
  stripMetadata: boolean;
  pageRange: string;
  rotationDegrees: number;
  redactTerms: string;
  annotations: PdfAnnotationItem[];
  watermarkText: string;
}): string {
  const base = params.fileName.includes('.') ? params.fileName.slice(0, params.fileName.lastIndexOf('.')) : params.fileName;
  const quotedIn = `"${params.fileName}"`;

  switch (params.tab) {
    case 'compress': {
      const parts = [`filefusion compress ${quotedIn} -o "${base}_optimized.pdf"`];
      if (params.targetMb > 0) parts.push(`--target-mb ${params.targetMb}`);
      if (params.dpi > 0) parts.push(`--dpi ${params.dpi}`);
      parts.push(`--quality ${Math.round(params.quality)}`);
      if (params.grayscale) parts.push('--grayscale');
      if (params.stripMetadata) parts.push('--strip-metadata');
      return parts.join(' ');
    }
    case 'reorder':
    case 'split': {
      const range = params.pageRange.trim() || '1';
      return `filefusion pdf-extract ${quotedIn} -o "${base}_${params.tab}.pdf" --page-range "${range}"`;
    }
    case 'merge':
      return `filefusion pdf-merge ${quotedIn} -o "${base}_merged.pdf"`;
    case 'rotate':
      return `filefusion pdf-rotate ${quotedIn} -o "${base}_rotated.pdf" --degrees ${params.rotationDegrees}`;
    case 'redact': {
      const terms = params.redactTerms
        .split(/[\n,]/)
        .map((t) => t.trim())
        .filter(Boolean);
      const arg = terms.length > 0 ? terms.join(',') : 'SECRET';
      return `filefusion pdf-redact ${quotedIn} -o "${base}_redacted.pdf" --terms "${arg}"`;
    }
    case 'annotate':
      return `filefusion pdf-annotate ${quotedIn} -o "${base}_annotated.pdf" --count ${params.annotations.length}`;
    case 'restore':
      return `filefusion restore ${quotedIn} -o "${base}_restored.pdf" --format pdfa-1b --sauvola`;
    case 'scanner':
      return `filefusion ai scan-rectify ${quotedIn} -o "${base}_rectified.pgm" --clarity document-text`;
    case 'convert': {
      const range = params.pageRange.trim();
      const rangeFlag = range && range.toLowerCase() !== 'all' ? ` --page-range "${range}"` : '';
      return `filefusion convert ${quotedIn} -o "${base}.epub"${rangeFlag}`;
    }
    case 'protect':
      return `filefusion pdf-protect ${quotedIn} -o "${base}_protected.pdf" --aes-256 --watermark "${params.watermarkText.trim()}"`;
  }
}
