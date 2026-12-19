import { describe, expect, it } from 'vitest';
import {
  buildCompactPageRangeSpec,
  buildPdfCliCommand,
  computePageBatches,
  reorderItems
} from './pdf_ops';

describe('pdf_ops', () => {
  it('computes lazy 20-page batches for large documents', () => {
    const batches = computePageBatches(1005, 20);
    expect(batches).toHaveLength(51);
    expect(batches[0]).toEqual({ index: 0, startPage: 1, endPage: 20, rangeSpec: '1-20' });
    expect(batches[50]).toEqual({ index: 50, startPage: 1001, endPage: 1005, rangeSpec: '1001-1005' });
  });

  it('reorders page thumbnails and compacts page-range expressions', () => {
    expect(reorderItems([1, 2, 3, 4], 3, 1)).toEqual([1, 4, 2, 3]);
    expect(buildCompactPageRangeSpec([1, 2, 3, 5, 4, 8, 9])).toBe('1-3, 5, 4, 8-9');
    expect(buildCompactPageRangeSpec([])).toBe('');
  });

  it('builds deterministic CLI commands with target-MB, DPI, redaction, and annotations', () => {
    const compress = buildPdfCliCommand({
      tab: 'compress',
      fileName: 'manual.pdf',
      targetMb: 2,
      dpi: 150,
      quality: 75,
      grayscale: true,
      stripMetadata: true,
      pageRange: '1-5',
      rotationDegrees: 90,
      redactTerms: '',
      annotations: [],
      watermarkText: ''
    });
    expect(compress).toContain('--target-mb 2');
    expect(compress).toContain('--dpi 150');
    expect(compress).toContain('--quality 75');
    expect(compress).toContain('--grayscale');
    expect(compress).toContain('--strip-metadata');

    const redact = buildPdfCliCommand({
      tab: 'redact',
      fileName: 'ssn.pdf',
      targetMb: 0,
      dpi: 150,
      quality: 75,
      grayscale: false,
      stripMetadata: true,
      pageRange: '1',
      rotationDegrees: 90,
      redactTerms: '123-45-6789\nAlice Smith',
      annotations: [],
      watermarkText: ''
    });
    expect(redact).toContain('--terms "123-45-6789,Alice Smith"');
  });
});
