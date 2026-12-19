export type PreviewKind = 'pdf' | 'epub' | 'word' | 'image' | 'markup' | 'audio' | 'video' | 'unknown';

export interface WordBlock {
  type: 'heading' | 'paragraph' | 'table';
  text?: string;
  rows?: string[][];
}

export interface PreviewClassification {
  kind: PreviewKind;
  label: string;
  extension: string;
}

export interface EpubChapter {
  id: string;
  title: string;
  text: string;
  html: string;
}

/**
 * Classifies a file into its universal Preview Studio reader mode using MIME + extension.
 */
export function classifyPreviewKind(fileName: string, mimeType = ''): PreviewClassification {
  const ext = fileName.includes('.') ? fileName.split('.').pop()?.toLowerCase() ?? '' : '';
  const mime = mimeType.toLowerCase();

  if (mime === 'application/pdf' || ext === 'pdf') {
    return { kind: 'pdf', label: 'PDF Document', extension: ext || 'pdf' };
  }
  if (mime === 'application/epub+zip' || ext === 'epub') {
    return { kind: 'epub', label: 'EPUB Ebook', extension: ext || 'epub' };
  }
  if (
    ext === 'docx' ||
    ext === 'odt' ||
    mime === 'application/vnd.openxmlformats-officedocument.wordprocessingml.document' ||
    mime === 'application/vnd.oasis.opendocument.text'
  ) {
    return { kind: 'word', label: ext === 'odt' ? 'OpenDocument Text' : 'Word Document', extension: ext || 'docx' };
  }
  if (mime.startsWith('image/') || ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'svg', 'avif', 'heic'].includes(ext)) {
    return { kind: 'image', label: 'Image', extension: ext || 'img' };
  }
  if (mime.startsWith('video/') || ['mp4', 'mov', 'mkv', 'webm', 'avi'].includes(ext)) {
    return { kind: 'video', label: 'Video', extension: ext || 'mp4' };
  }
  if (mime.startsWith('audio/') || ['mp3', 'wav', 'flac', 'ogg', 'm4a', 'opus'].includes(ext)) {
    return { kind: 'audio', label: 'Audio', extension: ext || 'audio' };
  }
  if (
    mime.startsWith('text/') ||
    mime === 'application/json' ||
    mime === 'application/xml' ||
    mime === 'application/rtf' ||
    ['md', 'markdown', 'txt', 'rtf', 'json', 'csv', 'yaml', 'yml', 'html', 'htm', 'xml', 'log', 'toml', 'rs', 'ts', 'js', 'css'].includes(ext)
  ) {
    return { kind: 'markup', label: ext === 'rtf' ? 'Rich Text Note' : 'Text & Markup', extension: ext || 'txt' };
  }

  return { kind: 'unknown', label: 'Binary File', extension: ext || 'bin' };
}

/**
 * Converts raw XHTML/HTML into safe readable plain text while preserving paragraph breaks.
 */
export function stripHtmlToText(html: string): string {
  return html
    .replace(/<script[\s\S]*?<\/script>/gi, ' ')
    .replace(/<style[\s\S]*?<\/style>/gi, ' ')
    .replace(/<\/(p|div|h[1-6]|li|tr|br|section|article)>/gi, '\n')
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&nbsp;/gi, ' ')
    .replace(/&amp;/gi, '&')
    .replace(/&lt;/gi, '<')
    .replace(/&gt;/gi, '>')
    .replace(/&quot;/gi, '"')
    .replace(/&#39;/g, "'")
    .replace(/[ \t]+\n/g, '\n')
    .replace(/\n[ \t]+/g, '\n')
    .replace(/\n{3,}/g, '\n\n')
    .replace(/[ \t]{2,}/g, ' ')
    .trim();
}

/**
 * Removes script tags and inline event handlers before rendering markup in a sandboxed iframe.
 */
export function sanitizePreviewHtml(rawHtml: string): string {
  return rawHtml
    .replace(/<script[\s\S]*?<\/script>/gi, '')
    .replace(/\son[a-z]+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/gi, '')
    .replace(/javascript:/gi, '#blocked:');
}

/**
 * Computes basic text metrics (lines, words, characters) for the Preview Studio footer.
 */
export function computeTextStats(text: string): { lines: number; words: number; chars: number } {
  if (!text) return { lines: 0, words: 0, chars: 0 };
  const lines = text.split('\n').length;
  const words = text.trim() ? text.trim().split(/\s+/).length : 0;
  return { lines, words, chars: text.length };
}

/**
 * Parses stored and deflate-compressed XHTML chapters directly from an EPUB ZIP container
 * using the standard Web Compression API (`DecompressionStream('deflate-raw')`) when available.
 */
export async function extractEpubChapters(buffer: ArrayBuffer): Promise<EpubChapter[]> {
  const bytes = new Uint8Array(buffer);
  const view = new DataView(buffer);
  const decoder = new TextDecoder('utf-8', { fatal: false });
  const chapters: EpubChapter[] = [];

  let offset = 0;
  while (offset + 30 <= bytes.length) {
    const sig = view.getUint32(offset, true);
    if (sig !== 0x04034b50) break; // Local file header

    const method = view.getUint16(offset + 8, true);
    const compSize = view.getUint32(offset + 18, true);
    const nameLen = view.getUint16(offset + 26, true);
    const extraLen = view.getUint16(offset + 28, true);
    const dataStart = offset + 30 + nameLen + extraLen;
    if (dataStart + compSize > bytes.length) break;

    const name = decoder.decode(bytes.subarray(offset + 30, offset + 30 + nameLen));
    const lower = name.toLowerCase();
    const isChapter = (lower.endsWith('.xhtml') || lower.endsWith('.html') || lower.endsWith('.htm')) && !lower.includes('nav.');

    if (isChapter && compSize > 0) {
      const payload = bytes.subarray(dataStart, dataStart + compSize);
      let decoded = '';
      if (method === 0) {
        decoded = decoder.decode(payload);
      } else if (method === 8 && typeof DecompressionStream !== 'undefined') {
        try {
          const stream = new Blob([payload]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
          decoded = await new Response(stream).text();
        } catch {
          decoded = '';
        }
      }
      if (decoded.trim().length > 0) {
        const titleMatch = decoded.match(/<title[^>]*>([\s\S]*?)<\/title>/i) || decoded.match(/<h[1-2][^>]*>([\s\S]*?)<\/h[1-2]>/i);
        const rawTitle = titleMatch ? stripHtmlToText(titleMatch[1]) : '';
        const cleanText = stripHtmlToText(decoded);
        if (cleanText.length > 0) {
          chapters.push({
            id: `ch-${chapters.length + 1}`,
            title: rawTitle || name.split('/').pop() || `Chapter ${chapters.length + 1}`,
            text: cleanText,
            html: sanitizePreviewHtml(decoded)
          });
        }
      }
    }

    offset = dataStart + compSize;
  }

  return chapters;
}

/**
 * Strips basic RTF control words into clean readable text for Notes preview.
 */
export function stripRtfToText(rtf: string): string {
  return rtf
    .replace(/\\par[d]?/gi, '\n')
    .replace(/\\line/gi, '\n')
    .replace(/\\tab/gi, '\t')
    .replace(/\\'([0-9a-f]{2})/gi, (_, hex) => String.fromCharCode(parseInt(hex, 16)))
    .replace(/\\[a-z]+-?\d*\s?/gi, '')
    .replace(/[{}]/g, '')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

/**
 * Safe minimal Markdown-to-HTML renderer (escapes raw HTML first) for Notes split preview.
 */
export function renderMarkdownSafeHtml(markdown: string): string {
  const esc = (s: string) =>
    s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

  const lines = markdown.replace(/\r\n/g, '\n').split('\n');
  const html: string[] = [];
  let inCode = false;

  for (const raw of lines) {
    if (raw.trim().startsWith('```')) {
      html.push(inCode ? '</code></pre>' : '<pre><code>');
      inCode = !inCode;
      continue;
    }
    if (inCode) {
      html.push(esc(raw) + '\n');
      continue;
    }
    const line = esc(raw);
    const fmt = (s: string) =>
      s
        .replace(/`([^`]+)`/g, '<code>$1</code>')
        .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
        .replace(/\*([^*]+)\*/g, '<em>$1</em>');

    if (line.startsWith('### ')) html.push(`<h3>${fmt(line.slice(4))}</h3>`);
    else if (line.startsWith('## ')) html.push(`<h2>${fmt(line.slice(3))}</h2>`);
    else if (line.startsWith('# ')) html.push(`<h1>${fmt(line.slice(2))}</h1>`);
    else if (line.startsWith('&gt; ')) html.push(`<blockquote>${fmt(line.slice(5))}</blockquote>`);
    else if (/^[-*]\s+/.test(line)) html.push(`<li>${fmt(line.replace(/^[-*]\s+/, ''))}</li>`);
    else if (line.trim() === '') html.push('<br/>');
    else html.push(`<p>${fmt(line)}</p>`);
  }
  if (inCode) html.push('</code></pre>');
  return html.join('\n');
}

/**
 * Extracts structured paragraphs, headings, and tables from a DOCX (`word/document.xml`)
 * or ODT (`content.xml`) ZIP archive purely in-browser.
 */
export async function extractWordDocument(buffer: ArrayBuffer, ext: string): Promise<WordBlock[]> {
  const bytes = new Uint8Array(buffer);
  const view = new DataView(buffer);
  const decoder = new TextDecoder('utf-8', { fatal: false });
  const target = ext.toLowerCase() === 'odt' ? 'content.xml' : 'word/document.xml';

  let xmlText = '';
  let offset = 0;
  while (offset + 30 <= bytes.length) {
    if (view.getUint32(offset, true) !== 0x04034b50) break;
    const method = view.getUint16(offset + 8, true);
    const compSize = view.getUint32(offset + 18, true);
    const nameLen = view.getUint16(offset + 26, true);
    const extraLen = view.getUint16(offset + 28, true);
    const dataStart = offset + 30 + nameLen + extraLen;
    if (dataStart + compSize > bytes.length) break;

    const name = decoder.decode(bytes.subarray(offset + 30, offset + 30 + nameLen));
    if (name === target && compSize > 0) {
      const payload = bytes.subarray(dataStart, dataStart + compSize);
      if (method === 0) {
        xmlText = decoder.decode(payload);
      } else if (method === 8 && typeof DecompressionStream !== 'undefined') {
        try {
          const stream = new Blob([payload]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
          xmlText = await new Response(stream).text();
        } catch {
          xmlText = '';
        }
      }
      break;
    }
    offset = dataStart + compSize;
  }

  if (!xmlText) return [];
  const blocks: WordBlock[] = [];

  if (ext.toLowerCase() === 'odt') {
    for (const match of xmlText.matchAll(/<text:(h|p)[^>]*>([\s\S]*?)<\/text:\1>/g)) {
      const clean = stripHtmlToText(match[2]);
      if (clean) blocks.push({ type: match[1] === 'h' ? 'heading' : 'paragraph', text: clean });
    }
    return blocks;
  }

  // DOCX tables & paragraphs
  const tableMatches = [...xmlText.matchAll(/<w:tbl>([\s\S]*?)<\/w:tbl>/g)];
  const strippedXml = xmlText.replace(/<w:tbl>[\s\S]*?<\/w:tbl>/g, '<w:p><w:r><w:t>[TABLE_SLOT]</w:t></w:r></w:p>');
  let tableIdx = 0;

  for (const pMatch of strippedXml.matchAll(/<w:p(?:\s[^>]*)?>([\s\S]*?)<\/w:p>/g)) {
    const inner = pMatch[1];
    if (inner.includes('[TABLE_SLOT]') && tableIdx < tableMatches.length) {
      const tblXml = tableMatches[tableIdx++][1];
      const rows: string[][] = [];
      for (const rMatch of tblXml.matchAll(/<w:tr(?:\s[^>]*)?>([\s\S]*?)<\/w:tr>/g)) {
        const cells: string[] = [];
        for (const cMatch of rMatch[1].matchAll(/<w:tc(?:\s[^>]*)?>([\s\S]*?)<\/w:tc>/g)) {
          cells.push(stripHtmlToText(cMatch[1]).replace(/\n/g, ' ').trim());
        }
        if (cells.length > 0) rows.push(cells);
      }
      if (rows.length > 0) blocks.push({ type: 'table', rows });
      continue;
    }
    const isHeading = /<w:pStyle[^>]*w:val="Heading/i.test(inner);
    const text = [...inner.matchAll(/<w:t[^>]*>([\s\S]*?)<\/w:t>/g)].map((m) => m[1]).join('').trim();
    if (text) {
      blocks.push({ type: isHeading ? 'heading' : 'paragraph', text: stripHtmlToText(text) });
    }
  }
  return blocks;
}

/**
 * Filters jobs by free-text search query and status category.
 */
export function filterJobs<T extends { fileName: string; action: string; studioId: string; status: string }>(
  jobs: T[],
  query: string,
  statusFilter: 'all' | 'active' | 'paused' | 'completed' | 'failed' | 'cancelled'
): T[] {
  const q = query.trim().toLowerCase();
  return jobs.filter((job) => {
    if (statusFilter === 'active' && job.status !== 'running' && job.status !== 'queued') return false;
    if (statusFilter !== 'all' && statusFilter !== 'active' && job.status !== statusFilter) return false;
    if (!q) return true;
    return (
      job.fileName.toLowerCase().includes(q) ||
      job.action.toLowerCase().includes(q) ||
      job.studioId.toLowerCase().includes(q) ||
      job.status.toLowerCase().includes(q)
    );
  });
}
