import { describe, expect, it } from 'vitest';
import {
  buildDocConvertCliCommand,
  detectDocFormat,
  encodeSegmentsToFormat,
  getFidelityPreflightWarnings,
  parsePageRange
} from './doc_convert';
import { extractEpubChapters, extractWordDocument } from './preview_ops';

describe('doc_convert bidirectional conversions (20.2.2)', () => {
  it('parses page ranges and generates fidelity preflight warnings', () => {
    expect(parsePageRange('', 5)).toEqual([1, 2, 3, 4, 5]);
    expect(parsePageRange('1-3, 5', 8)).toEqual([1, 2, 3, 5]);
    expect(parsePageRange('4-99', 6)).toEqual([4, 5, 6]);
    expect(detectDocFormat('book.epub')).toBe('epub');
    expect(detectDocFormat('notes.markdown')).toBe('md');

    const warnings = getFidelityPreflightWarnings('pdf', 'epub', 140, '1-20');
    expect(warnings.length).toBeGreaterThanOrEqual(3);
    expect(buildDocConvertCliCommand('book.pdf', 'docx', '1-10')).toBe(
      'filefusion convert "book.pdf" -o "book.docx" --to docx --page-range "1-10"'
    );
  });

  it('produces valid PDF, EPUB, DOCX, ODT, HTML, MD, and TXT outputs round-trippable in-browser', async () => {
    const segs = [
      { title: 'Chapter 1', text: 'First page body text.' },
      { title: 'Chapter 2', text: 'Second page body text.' }
    ];

    const pdf = encodeSegmentsToFormat('Sample', segs, 'pdf');
    const pdfStr = new TextDecoder().decode(pdf.bytes);
    expect(pdfStr.startsWith('%PDF-1.4')).toBe(true);
    expect(pdfStr).toContain('/Count 2');
    expect(pdfStr).toContain('%%EOF');

    const epub = encodeSegmentsToFormat('Sample Book', segs, 'epub');
    const epubChapters = await extractEpubChapters(epub.bytes.buffer.slice(0) as ArrayBuffer);
    expect(epubChapters.length).toBe(2);
    expect(epubChapters[0].title).toBe('Chapter 1');

    const docx = encodeSegmentsToFormat('Sample Doc', segs, 'docx');
    const docxBlocks = await extractWordDocument(docx.bytes.buffer.slice(0) as ArrayBuffer, 'docx');
    expect(docxBlocks.some((b) => b.type === 'heading' && b.text === 'Chapter 1')).toBe(true);

    const odt = encodeSegmentsToFormat('Sample ODT', segs, 'odt');
    const odtBlocks = await extractWordDocument(odt.bytes.buffer.slice(0) as ArrayBuffer, 'odt');
    expect(odtBlocks.some((b) => b.type === 'heading' && b.text === 'Chapter 2')).toBe(true);

    expect(new TextDecoder().decode(encodeSegmentsToFormat('Sample', segs, 'md').bytes)).toContain('## Chapter 1');
    expect(new TextDecoder().decode(encodeSegmentsToFormat('Sample', segs, 'html').bytes)).toContain('<h2>Chapter 2</h2>');
    expect(new TextDecoder().decode(encodeSegmentsToFormat('Sample', segs, 'txt').bytes)).toContain('First page body text.');
  });
});
