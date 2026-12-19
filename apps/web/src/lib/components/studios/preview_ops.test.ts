import { describe, expect, it } from 'vitest';
import {
  classifyPreviewKind,
  computeTextStats,
  extractEpubChapters,
  filterJobs,
  sanitizePreviewHtml,
  stripHtmlToText
} from './preview_ops';

function buildStoredZip(name: string, content: string): ArrayBuffer {
  const enc = new TextEncoder();
  const nameBytes = enc.encode(name);
  const bodyBytes = enc.encode(content);
  const out = new Uint8Array(30 + nameBytes.length + bodyBytes.length);
  const view = new DataView(out.buffer);
  view.setUint32(0, 0x04034b50, true);
  view.setUint16(8, 0, true); // stored
  view.setUint32(18, bodyBytes.length, true);
  view.setUint32(22, bodyBytes.length, true);
  view.setUint16(26, nameBytes.length, true);
  out.set(nameBytes, 30);
  out.set(bodyBytes, 30 + nameBytes.length);
  return out.buffer;
}

describe('preview_ops', () => {
  it('classifies preview modes accurately across supported file types', () => {
    expect(classifyPreviewKind('book.epub').kind).toBe('epub');
    expect(classifyPreviewKind('report.pdf').kind).toBe('pdf');
    expect(classifyPreviewKind('photo.webp').kind).toBe('image');
    expect(classifyPreviewKind('notes.md').kind).toBe('markup');
    expect(classifyPreviewKind('clip.mp4').kind).toBe('video');
    expect(classifyPreviewKind('song.flac').kind).toBe('audio');
    expect(classifyPreviewKind('blob.bin').kind).toBe('unknown');
  });

  it('strips/sanitizes HTML and extracts stored EPUB chapters', async () => {
    expect(stripHtmlToText('<h1>Title</h1><p>Hello&nbsp;<b>World</b></p><script>alert(1)</script>')).toBe(
      'Title\nHello World'
    );
    const clean = sanitizePreviewHtml('<p onclick="evil()">Safe</p><script>bad()</script>');
    expect(clean).not.toContain('<script');
    expect(clean).not.toContain('onclick');

    const epub = buildStoredZip(
      'OEBPS/ch1.xhtml',
      '<html><head><title>Chapter One</title></head><body><h1>Chapter One</h1><p>Continuous reader text.</p></body></html>'
    );
    const chapters = await extractEpubChapters(epub);
    expect(chapters.length).toBe(1);
    expect(chapters[0].title).toBe('Chapter One');
    expect(chapters[0].text).toContain('Continuous reader text.');
    expect(computeTextStats(chapters[0].text).words).toBeGreaterThanOrEqual(4);
  });

  it('filters jobs by query and status bucket', () => {
    const jobs = [
      { fileName: 'report.pdf', action: 'Compress', studioId: 'pdf', status: 'completed' },
      { fileName: 'clip.mp4', action: 'Transcode', studioId: 'video', status: 'running' },
      { fileName: 'broken.zip', action: 'Repair', studioId: 'repair', status: 'failed' }
    ];
    expect(filterJobs(jobs, '', 'active').length).toBe(1);
    expect(filterJobs(jobs, 'report', 'completed').length).toBe(1);
    expect(filterJobs(jobs, '', 'failed')[0].fileName).toBe('broken.zip');
  });
});
