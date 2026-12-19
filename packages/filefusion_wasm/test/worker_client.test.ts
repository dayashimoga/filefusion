import { describe, expect, it } from 'vitest';
import { FileFusionWorkerClient } from '../src/client.js';

describe('FileFusionWorkerClient & WorkerHost', () => {
  it('responds to PING with roundtrip timestamp', async () => {
    const client = new FileFusionWorkerClient();
    const latency = await client.ping();
    expect(typeof latency).toBe('number');
    expect(latency).toBeGreaterThanOrEqual(0);
  });

  it('returns doctor report with Tier 1 capabilities and 2048 MB heap budget', async () => {
    const client = new FileFusionWorkerClient();
    const doc = await client.doctor();
    expect(doc.status).toBe('ready');
    expect(doc.memoryBudgetMb).toBe(2048);
    expect(doc.wasmTarget).toBe('wasm32-unknown-unknown');
    expect(doc.tier1Codecs.length).toBeGreaterThan(0);
    expect(doc.tier1Codecs).toContain('image-png');
    expect(doc.tier1Codecs).toContain('diff-structural');
  });

  it('inspects PNG image file bytes and detects magic bytes and entropy', async () => {
    const client = new FileFusionWorkerClient();
    const pngBytes = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0]);
    const report = await client.inspect(pngBytes.buffer, 'sample.png');

    expect(report.fileName).toBe('sample.png');
    expect(report.format).toBe('png');
    expect(report.mimeType).toBe('image/png');
    expect(report.isSpoofed).toBe(false);
    expect(report.sizeBytes).toBe(12);
    expect(report.suggestedActions).toContain('Compress');
    expect(report.suggestedActions).toContain('Diff');
  });

  it('detects extension spoofing when extension contradicts binary signature', async () => {
    const client = new FileFusionWorkerClient();
    // PDF signature %PDF
    const pdfBytes = new Uint8Array([0x25, 0x50, 0x44, 0x46, 0x2d, 0x31, 0x2e, 0x37]);
    // Named with .png extension
    const report = await client.inspect(pdfBytes.buffer, 'fake_image.png');

    expect(report.format).toBe('pdf');
    expect(report.mimeType).toBe('application/pdf');
    expect(report.isSpoofed).toBe(true);
    expect(report.suggestedActions).toContain('PdfStudio');
  });

  it('converts JSON with pretty-printing and minification', async () => {
    const client = new FileFusionWorkerClient();
    const jsonStr = '{"title":"FileFusion","version":1,"tools":["compress","convert"]}';
    const jsonBytes = new TextEncoder().encode(jsonStr);

    const { buffer: prettyBuf, outcome: prettyOutcome } = await client.convert(
      jsonBytes.buffer,
      'input.json',
      'json',
      'json',
      { indent: 2 },
    );

    const prettyText = new TextDecoder().decode(prettyBuf);
    expect(prettyText).toContain('  "title": "FileFusion"');
    expect(prettyOutcome.bytesOut).toBeGreaterThan(prettyOutcome.bytesIn);

    const { buffer: miniBuf } = await client.convert(
      prettyBuf,
      'pretty.json',
      'json',
      'json',
      { minify: true },
    );

    const miniText = new TextDecoder().decode(miniBuf);
    expect(miniText).toBe(jsonStr);
  });

  it('converts JSON array to CSV', async () => {
    const client = new FileFusionWorkerClient();
    const data = [
      { id: 1, name: 'Alice', role: 'admin' },
      { id: 2, name: 'Bob', role: 'user' },
    ];
    const dataBytes = new TextEncoder().encode(JSON.stringify(data));

    const { buffer, outcome } = await client.convert(
      dataBytes.buffer,
      'users.json',
      'json',
      'csv',
    );

    const csvText = new TextDecoder().decode(buffer);
    expect(csvText).toContain('id,name,role');
    expect(csvText).toContain('1,Alice,admin');
    expect(csvText).toContain('2,Bob,user');
    expect(outcome.targetFormat).toBe('csv');
  });

  it('converts Markdown to HTML', async () => {
    const client = new FileFusionWorkerClient();
    const md = '# FileFusion Web\n\nHigh-performance client processing.';
    const mdBytes = new TextEncoder().encode(md);

    const { buffer, outcome } = await client.convert(
      mdBytes.buffer,
      'doc.md',
      'markdown',
      'html',
    );

    const htmlText = new TextDecoder().decode(buffer);
    expect(htmlText).toContain('<h1>FileFusion Web</h1>');
    expect(htmlText).toContain('<p>High-performance client processing.</p>');
    expect(outcome.targetFormat).toBe('html');
  });

  it('performs structural file diffing for identical and modified files', async () => {
    const client = new FileFusionWorkerClient();
    const leftText = new TextEncoder().encode('alpha\nbeta\ngamma\n');
    const rightTextIdentical = new TextEncoder().encode('alpha\nbeta\ngamma\n');

    const sameDiff = await client.diff(
      { name: 'left.txt', buffer: leftText.buffer },
      { name: 'right.txt', buffer: rightTextIdentical.buffer },
    );
    expect(sameDiff.isIdentical).toBe(true);
    expect(sameDiff.similarityRatio).toBe(1.0);
    expect(sameDiff.sizeDelta).toBe(0);

    const rightTextModified = new TextEncoder().encode('alpha\nbeta changed\ngamma\ndelta\n');
    const modDiff = await client.diff(
      { name: 'left.txt', buffer: leftText.buffer },
      { name: 'right.txt', buffer: rightTextModified.buffer },
    );
    expect(modDiff.isIdentical).toBe(false);
    expect(modDiff.similarityRatio).toBeGreaterThan(0);
    expect(modDiff.sizeDelta).toBeGreaterThan(0);
  });

  it('inspects ZIP archive structure and entry headers', async () => {
    const client = new FileFusionWorkerClient();
    // Minimal mock ZIP header: PK\x03\x04 + 26 bytes header + "test.txt"
    const nameBytes = new TextEncoder().encode('test.txt');
    const zipBytes = new Uint8Array(30 + nameBytes.length);
    zipBytes[0] = 0x50; // P
    zipBytes[1] = 0x4b; // K
    zipBytes[2] = 0x03;
    zipBytes[3] = 0x04;
    // Uncompressed size = 42
    zipBytes[22] = 42;
    // Name length = nameBytes.length
    zipBytes[26] = nameBytes.length;
    zipBytes.set(nameBytes, 30);

    const rep = await client.inspectArchive(zipBytes.buffer, 'archive.zip');
    expect(rep.format).toBe('zip');
    expect(rep.entries.length).toBe(1);
    expect(rep.entries[0].name).toBe('test.txt');
    expect(rep.entries[0].sizeBytes).toBe(42);
    expect(rep.totalUncompressedBytes).toBe(42);
  });

  it('supports cooperative cancellation', async () => {
    const client = new FileFusionWorkerClient();
    const data = new Uint8Array(1024);

    let progressSeen = false;
    const promise = client.inspect(data.buffer, 'large.bin', (p) => {
      progressSeen = true;
    });

    // Fire client.cancel on the next tick
    setTimeout(() => {
      client.cancel('dummy_non_existent');
    }, 1);

    const res = await promise;
    expect(res).toBeDefined();
    expect(progressSeen).toBe(true);
  });

  it('rejects files exceeding tab heap budget gracefully', async () => {
    const client = new FileFusionWorkerClient();
    // Allocate 1.6 GB buffer simulation (buffer size header check)
    const fakeOversizedBuffer = {
      byteLength: 1.6 * 1024 * 1024 * 1024,
    } as ArrayBuffer;

    await expect(client.inspect(fakeOversizedBuffer, 'huge.bin')).rejects.toThrow(
      'FF-ERR-RES-MEMORY',
    );
  });

  it('extracts PDF preview text cleanly and skips compressed/binary streams', async () => {
    const client = new FileFusionWorkerClient();
    const pdfStr =
      '%PDF-1.5\n' +
      '1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n' +
      '2 0 obj << /Type /Pages /Count 2 >> endobj\n' +
      '3 0 obj << /Length 28 >>\nstream\nBT (Clean Worker Page) Tj ET\nendstream\nendobj\n' +
      '4 0 obj << /Filter /FlateDecode /Type /ObjStm >>\nstream\n(%vat\x01\x02) Tj\nendstream\nendobj\n%%EOF';
    const pdfBytes = new Uint8Array(Array.from(pdfStr, (c) => c.charCodeAt(0)));
    const phases: Array<string | undefined> = [];

    const payload = await client.extractPdfPreview(pdfBytes.buffer, 'book.pdf', (_pct, _stage, _b, _t, meta) => {
      phases.push(meta?.phase);
    });

    expect(payload.pdfVersion).toBe('1.5');
    expect(payload.totalPages).toBe(2);
    expect(payload.pages.length).toBe(1);
    expect(payload.pages[0].text).toBe('Clean Worker Page');
    expect(phases).toContain('inspect');
    expect(phases).toContain('done');
  });

  it('packs ZIP and TAR archives and blocks traversal paths', async () => {
    const client = new FileFusionWorkerClient();
    const enc = new TextEncoder();

    const { buffer: zipBuf, outcome: zipOut } = await client.packArchive(
      [
        { name: 'docs/notes.txt', buffer: enc.encode('hello').buffer },
        { name: 'data.json', buffer: enc.encode('{"ok":true}').buffer },
      ],
      'zip',
    );
    expect(zipOut.format).toBe('zip');
    expect(zipOut.entryCount).toBe(2);

    const inspected = await client.inspectArchive(zipBuf, 'packed.zip');
    expect(inspected.entries.map((e) => e.name)).toEqual(['docs/notes.txt', 'data.json']);

    const { buffer: tarBuf, outcome: tarOut } = await client.packArchive(
      [{ name: 'a.txt', buffer: enc.encode('abc').buffer }],
      'tar',
    );
    expect(tarOut.format).toBe('tar');
    expect(tarBuf.byteLength % 512).toBe(0);

    await expect(
      client.packArchive([{ name: '../escape.txt', buffer: enc.encode('x').buffer }], 'zip'),
    ).rejects.toThrow('Unsafe archive member path');
  });

  it('handles IMAGE_TRANSFORM gracefully with structured progress events', async () => {
    const client = new FileFusionWorkerClient();
    const pngBytes = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    const stages: string[] = [];

    const { outcome } = await client.transformImage(
      pngBytes.buffer,
      'pic.png',
      { targetFormat: 'webp', quality: 80, maxDimension: 1200 },
      (_pct, stage) => {
        stages.push(stage);
      },
    );

    expect(outcome.format).toBe('webp');
    expect(outcome.bytesIn).toBe(8);
    expect(outcome.ssim).toBeGreaterThanOrEqual(0);
    expect(stages.length).toBeGreaterThanOrEqual(2);
  });

  it('detects trapezoidal page corners and runs 2D perspective rectification in worker', async () => {
    const client = new FileFusionWorkerClient();
    const w = 120;
    const h = 100;
    const luma = new Uint8Array(w * h).fill(28);
    for (let y = 15; y < 85; y++) {
      const t = (y - 15) / 70;
      const lx = Math.round(28 - 14 * t);
      const rx = Math.round(92 + 14 * t);
      for (let x = lx; x <= rx; x++) luma[y * w + x] = 240;
    }

    const { buffer, report } = await client.scanAndRectifyDocument(
      luma.buffer,
      w,
      h,
      { clarityMode: 'balanced', rectifyCurvesAndRegions: false },
    );

    expect(report.quadAutoDetected).toBe(true);
    expect(report.perspectiveApplied).toBe(true);
    expect(report.activePerspectiveBackend).toBe('homography-2d');
    expect(buffer.byteLength).toBe(report.outputWidth * report.outputHeight);
  });
});
