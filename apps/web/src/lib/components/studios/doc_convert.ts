import { extractEpubChapters, extractWordDocument, stripHtmlToText, stripRtfToText } from './preview_ops';

export type DocFormat = 'pdf' | 'epub' | 'docx' | 'odt' | 'md' | 'html' | 'txt';

export interface DocPageSegment {
  title: string;
  text: string;
}

export interface DocConvertResult {
  bytes: Uint8Array;
  mimeType: string;
  fileName: string;
  sourceFormat: DocFormat;
  targetFormat: DocFormat;
  totalPages: number;
  pagesConverted: number;
  warnings: string[];
  recommendOffload: boolean;
}

export const DOC_FORMAT_LIST: Array<{ id: DocFormat; label: string; mime: string }> = [
  { id: 'pdf', label: 'PDF', mime: 'application/pdf' },
  { id: 'epub', label: 'EPUB', mime: 'application/epub+zip' },
  { id: 'docx', label: 'DOCX', mime: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document' },
  { id: 'odt', label: 'ODT', mime: 'application/vnd.oasis.opendocument.text' },
  { id: 'md', label: 'Markdown', mime: 'text/markdown;charset=utf-8' },
  { id: 'html', label: 'HTML', mime: 'text/html;charset=utf-8' },
  { id: 'txt', label: 'TXT', mime: 'text/plain;charset=utf-8' }
];

export function detectDocFormat(fileName: string): DocFormat {
  const ext = fileName.includes('.') ? (fileName.split('.').pop()?.toLowerCase() ?? '') : '';
  if (ext === 'pdf') return 'pdf';
  if (ext === 'epub') return 'epub';
  if (ext === 'docx') return 'docx';
  if (ext === 'odt') return 'odt';
  if (ext === 'md' || ext === 'markdown') return 'md';
  if (ext === 'html' || ext === 'htm') return 'html';
  return 'txt';
}

/**
 * Parses a page/chapter range spec like `"1-3, 5"` into 1-indexed sorted numbers.
 * Empty or `"all"` returns all pages `1..=total`.
 */
export function parsePageRange(spec: string, total: number): number[] {
  const safeTotal = Math.max(0, Math.floor(total));
  if (safeTotal === 0) return [];
  const trimmed = spec.trim().toLowerCase();
  if (!trimmed || trimmed === 'all') {
    return Array.from({ length: safeTotal }, (_, i) => i + 1);
  }
  const selected = new Set<number>();
  for (const part of trimmed.split(',')) {
    const token = part.trim();
    if (!token) continue;
    if (token.includes('-')) {
      const [aRaw, bRaw] = token.split('-', 2);
      const a = Number(aRaw.trim());
      const b = Number(bRaw.trim());
      if (Number.isFinite(a) && Number.isFinite(b) && a >= 1 && b >= a) {
        const end = Math.min(safeTotal, Math.floor(b));
        for (let p = Math.floor(a); p <= end; p++) selected.add(p);
      }
    } else {
      const p = Number(token);
      if (Number.isFinite(p) && p >= 1 && p <= safeTotal) selected.add(Math.floor(p));
    }
  }
  return [...selected].sort((x, y) => x - y);
}

/**
 * Computes honest fidelity pre-flight warnings mirroring `crates/conversion-core`.
 */
export function getFidelityPreflightWarnings(
  from: DocFormat,
  to: DocFormat,
  totalPages: number,
  pageRange: string
): string[] {
  const warnings: string[] = [];
  if (from === 'pdf' && (to === 'epub' || to === 'docx' || to === 'odt')) {
    warnings.push('Complex multi-column PDF layouts and custom fonts reflow into sequential reading blocks in-browser.');
  }
  if (from === 'epub' && to === 'pdf') {
    warnings.push('Browser conversion preserves chapters and text; use native desktop CLI (headless Chromium) for full CSS print fidelity.');
  }
  if ((from === 'docx' || from === 'odt') && to === 'txt') {
    warnings.push('Plain text output discards headings, tables, and embedded styling.');
  }
  if (pageRange.trim() && pageRange.trim().toLowerCase() !== 'all') {
    warnings.push(`Partial extraction enabled (--page-range "${pageRange.trim()}").`);
  }
  if (totalPages > 100) {
    warnings.push(`Large document (${totalPages} pages): optional local REST API / CLI offload is recommended for faster rendering.`);
  }
  return warnings;
}

export function buildDocConvertCliCommand(fileName: string, to: DocFormat, pageRange: string): string {
  const base = fileName.includes('.') ? fileName.slice(0, fileName.lastIndexOf('.')) : fileName;
  const parts = [`filefusion convert "${fileName}" -o "${base}.${to}"`, `--to ${to}`];
  if (pageRange.trim() && pageRange.trim().toLowerCase() !== 'all') {
    parts.push(`--page-range "${pageRange.trim()}"`);
  }
  return parts.join(' ');
}

function escapeXml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function escapePdfLiteral(s: string): string {
  return s.replace(/\\/g, '\\\\').replace(/\(/g, '\\(').replace(/\)/g, '\\)').replace(/[^\x20-\x7e]/g, ' ');
}

function crc32(data: Uint8Array): number {
  let c = 0xffffffff;
  for (let i = 0; i < data.length; i++) {
    c ^= data[i];
    for (let j = 0; j < 8; j++) {
      c = (c & 1) !== 0 ? (c >>> 1) ^ 0xedb88320 : c >>> 1;
    }
  }
  return (~c) >>> 0;
}

/**
 * Packs named binary entries into a valid stored ZIP container.
 */
export function packStoredBinaryZip(entries: Array<{ name: string; data: Uint8Array }>): Uint8Array {
  const enc = new TextEncoder();
  const bodyChunks: Uint8Array[] = [];
  const cdChunks: Uint8Array[] = [];
  let offset = 0;
  let cdSize = 0;

  for (const entry of entries) {
    const nameBytes = enc.encode(entry.name);
    const data = entry.data;
    const sum = crc32(data);

    const lfh = new Uint8Array(30 + nameBytes.length);
    const lv = new DataView(lfh.buffer);
    lv.setUint32(0, 0x04034b50, true);
    lv.setUint16(4, 20, true);
    lv.setUint32(14, sum, true);
    lv.setUint32(18, data.length, true);
    lv.setUint32(22, data.length, true);
    lv.setUint16(26, nameBytes.length, true);
    lfh.set(nameBytes, 30);
    bodyChunks.push(lfh, data);

    const cd = new Uint8Array(46 + nameBytes.length);
    const cv = new DataView(cd.buffer);
    cv.setUint32(0, 0x02014b50, true);
    cv.setUint16(4, 20, true);
    cv.setUint16(6, 20, true);
    cv.setUint32(16, sum, true);
    cv.setUint32(20, data.length, true);
    cv.setUint32(24, data.length, true);
    cv.setUint16(28, nameBytes.length, true);
    cv.setUint32(42, offset, true);
    cd.set(nameBytes, 46);
    cdChunks.push(cd);
    cdSize += cd.length;

    offset += lfh.length + data.length;
  }

  const eocd = new Uint8Array(22);
  const ev = new DataView(eocd.buffer);
  ev.setUint32(0, 0x06054b50, true);
  ev.setUint16(8, entries.length, true);
  ev.setUint16(10, entries.length, true);
  ev.setUint32(12, cdSize, true);
  ev.setUint32(16, offset, true);

  const out = new Uint8Array(offset + cdSize + eocd.length);
  let pos = 0;
  for (const part of [...bodyChunks, ...cdChunks, eocd]) {
    out.set(part, pos);
    pos += part.length;
  }
  return out;
}

/**
 * Packs named UTF-8 text entries into a valid stored ZIP container (used for EPUB, DOCX, and ODT exports).
 */
export function packStoredZipEntries(entries: Array<{ name: string; content: string }>): Uint8Array {
  const enc = new TextEncoder();
  return packStoredBinaryZip(entries.map((e) => ({ name: e.name, data: enc.encode(e.content) })));
}

/**
 * Generates a valid multi-page `%PDF-1.4` document with exact byte xref offsets.
 */
export function buildMultiPagePdfBytes(pages: DocPageSegment[]): Uint8Array {
  const safePages = pages.length > 0 ? pages : [{ title: 'Document', text: '' }];
  const objects: string[] = [];

  // Obj 1: Catalog, Obj 2: Pages, Obj 3: Helvetica font
  const pageIds: number[] = [];
  for (let i = 0; i < safePages.length; i++) {
    pageIds.push(4 + i * 2);
  }
  objects.push('<< /Type /Catalog /Pages 2 0 R >>');
  objects.push(`<< /Type /Pages /Kids [${pageIds.map((id) => `${id} 0 R`).join(' ')}] /Count ${pageIds.length} >>`);
  objects.push('<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>');

  for (let i = 0; i < safePages.length; i++) {
    const pg = safePages[i];
    const contentId = 5 + i * 2;
    const rawLines = [pg.title, '', ...pg.text.split('\n')].slice(0, 48);
    let stream = 'BT\n/F1 11 Tf\n54 740 Td\n14 TL\n';
    for (let li = 0; li < rawLines.length; li++) {
      if (li > 0) stream += 'T*\n';
      stream += `(${escapePdfLiteral(rawLines[li].slice(0, 96))}) Tj\n`;
    }
    stream += 'ET\n';

    objects.push(
      `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents ${contentId} 0 R >>`
    );
    objects.push(`<< /Length ${stream.length} >>\nstream\n${stream}endstream`);
  }

  const enc = new TextEncoder();
  const chunks: Uint8Array[] = [];
  const offsets: number[] = [];
  let cursor = 0;
  const push = (str: string) => {
    const b = enc.encode(str);
    chunks.push(b);
    cursor += b.length;
  };

  push('%PDF-1.4\n');
  for (let i = 0; i < objects.length; i++) {
    offsets.push(cursor);
    push(`${i + 1} 0 obj\n${objects[i]}\nendobj\n`);
  }

  const xrefStart = cursor;
  push(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n`);
  for (const off of offsets) {
    push(`${String(off).padStart(10, '0')} 00000 n \n`);
  }
  push(`trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xrefStart}\n%%EOF\n`);

  const out = new Uint8Array(cursor);
  let pos = 0;
  for (const c of chunks) {
    out.set(c, pos);
    pos += c.length;
  }
  return out;
}

export function encodeSegmentsToFormat(
  baseTitle: string,
  segments: DocPageSegment[],
  toFormat: DocFormat
): { bytes: Uint8Array; mimeType: string } {
  const enc = new TextEncoder();
  const meta = DOC_FORMAT_LIST.find((f) => f.id === toFormat) ?? DOC_FORMAT_LIST[6];

  switch (toFormat) {
    case 'txt': {
      const body = segments.map((s) => `${s.title}\n\n${s.text}`).join('\n\n---\n\n');
      return { bytes: enc.encode(body), mimeType: meta.mime };
    }
    case 'md': {
      const body = segments.map((s) => `## ${s.title}\n\n${s.text}`).join('\n\n---\n\n');
      return { bytes: enc.encode(`# ${baseTitle}\n\n${body}\n`), mimeType: meta.mime };
    }
    case 'html': {
      const sections = segments
        .map((s) => `<section><h2>${escapeXml(s.title)}</h2><p>${escapeXml(s.text).replace(/\n/g, '<br/>')}</p></section>`)
        .join('\n');
      const html = `<!doctype html><html><head><meta charset="utf-8"/><title>${escapeXml(baseTitle)}</title></head><body><h1>${escapeXml(baseTitle)}</h1>${sections}</body></html>`;
      return { bytes: enc.encode(html), mimeType: meta.mime };
    }
    case 'pdf': {
      return { bytes: buildMultiPagePdfBytes(segments), mimeType: meta.mime };
    }
    case 'epub': {
      const chapterFiles = segments.map((s, i) => ({
        id: `ch${i + 1}`,
        name: `OEBPS/ch${i + 1}.xhtml`,
        content: `<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>${escapeXml(s.title)}</title></head><body><h1>${escapeXml(s.title)}</h1><p>${escapeXml(s.text).replace(/\n/g, '</p><p>')}</p></body></html>`
      }));
      const manifest = chapterFiles
        .map((c) => `<item id="${c.id}" href="ch${c.id.slice(2)}.xhtml" media-type="application/xhtml+xml"/>`)
        .join('');
      const spine = chapterFiles.map((c) => `<itemref idref="${c.id}"/>`).join('');
      const opf = `<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>${escapeXml(baseTitle)}</dc:title><dc:language>en</dc:language></metadata><manifest>${manifest}</manifest><spine>${spine}</spine></package>`;
      const container = `<?xml version="1.0" encoding="utf-8"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>`;
      return {
        bytes: packStoredZipEntries([
          { name: 'mimetype', content: 'application/epub+zip' },
          { name: 'META-INF/container.xml', content: container },
          { name: 'OEBPS/content.opf', content: opf },
          ...chapterFiles.map((c) => ({ name: c.name, content: c.content }))
        ]),
        mimeType: meta.mime
      };
    }
    case 'docx': {
      const paras = segments
        .map(
          (s) =>
            `<w:p><w:pStyle w:val="Heading1"/><w:r><w:t>${escapeXml(s.title)}</w:t></w:r></w:p>` +
            s.text
              .split('\n')
              .filter(Boolean)
              .map((line) => `<w:p><w:r><w:t>${escapeXml(line)}</w:t></w:r></w:p>`)
              .join('')
        )
        .join('');
      const docXml = `<?xml version="1.0" encoding="utf-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>${paras}</w:body></w:document>`;
      const contentTypes = `<?xml version="1.0" encoding="utf-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>`;
      const rels = `<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>`;
      return {
        bytes: packStoredZipEntries([
          { name: '[Content_Types].xml', content: contentTypes },
          { name: '_rels/.rels', content: rels },
          { name: 'word/document.xml', content: docXml }
        ]),
        mimeType: meta.mime
      };
    }
    case 'odt': {
      const body = segments
        .map(
          (s) =>
            `<text:h text:outline-level="1">${escapeXml(s.title)}</text:h>` +
            s.text
              .split('\n')
              .filter(Boolean)
              .map((line) => `<text:p>${escapeXml(line)}</text:p>`)
              .join('')
        )
        .join('');
      const contentXml = `<?xml version="1.0" encoding="utf-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"><office:body><office:text>${body}</office:text></office:body></office:document-content>`;
      const manifestXml = `<?xml version="1.0" encoding="utf-8"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>`;
      return {
        bytes: packStoredZipEntries([
          { name: 'mimetype', content: 'application/vnd.oasis.opendocument.text' },
          { name: 'META-INF/manifest.xml', content: manifestXml },
          { name: 'content.xml', content: contentXml }
        ]),
        mimeType: meta.mime
      };
    }
  }
}

/**
 * Extracts structured page/chapter segments from any supported local document file.
 */
export async function extractSourceSegments(
  file: File,
  extractPdf: (buf: ArrayBuffer, name: string) => Promise<{ pages: Array<{ pageNumber: number; text: string }> }>
): Promise<DocPageSegment[]> {
  const fmt = detectDocFormat(file.name);
  if (fmt === 'pdf') {
    const buf = await file.arrayBuffer();
    const payload = await extractPdf(buf, file.name);
    return payload.pages.map((p) => ({ title: `Page ${p.pageNumber}`, text: p.text }));
  }
  if (fmt === 'epub') {
    const buf = await file.arrayBuffer();
    const chs = await extractEpubChapters(buf);
    return chs.map((c) => ({ title: c.title, text: c.text }));
  }
  if (fmt === 'docx' || fmt === 'odt') {
    const buf = await file.arrayBuffer();
    const blocks = await extractWordDocument(buf, fmt);
    const text = blocks.map((b) => (b.type === 'table' && b.rows ? b.rows.map((r) => r.join(' | ')).join('\n') : b.text ?? '')).join('\n\n');
    return [{ title: file.name, text }];
  }
  const raw = await file.text();
  const clean = fmt === 'html' ? stripHtmlToText(raw) : file.name.toLowerCase().endsWith('.rtf') ? stripRtfToText(raw) : raw;
  return [{ title: file.name.replace(/\.[^.]+$/, ''), text: clean }];
}
