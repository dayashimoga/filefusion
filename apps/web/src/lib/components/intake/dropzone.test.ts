import { describe, it, expect } from 'vitest';
import { inspectFileBytes } from '$lib/wasm/inspection';
import { MAX_SINGLE_FILE_BYTES, MAX_TAB_HEAP_BYTES } from '@filefusion/wasm';

describe('Drop Zone and Memory Limits Validation', () => {
  it('enforces 1.5 GB single file budget limit constant', () => {
    expect(MAX_SINGLE_FILE_BYTES).toBe(1.5 * 1024 * 1024 * 1024);
  });

  it('enforces 2.0 GB tab heap budget limit constant', () => {
    expect(MAX_TAB_HEAP_BYTES).toBe(2 * 1024 * 1024 * 1024);
  });

  it('inspects multiple file types with correct MIME mapping and recommendations', () => {
    // Matroska Video
    const mkvBytes = new Uint8Array([0x1a, 0x45, 0xdf, 0xa3, 0x01, 0x00]);
    const mkvReport = inspectFileBytes('sample.mkv', mkvBytes);
    expect(mkvReport.format).toBe('mkv');
    expect(mkvReport.mimeType).toBe('video/x-matroska');
    expect(mkvReport.suggestedActions).toContain('video_transcode_av1');

    // Ogg Audio
    const oggBytes = new Uint8Array([0x4f, 0x67, 0x67, 0x53, 0x00, 0x02]);
    const oggReport = inspectFileBytes('music.ogg', oggBytes);
    expect(oggReport.format).toBe('ogg');
    expect(oggReport.mimeType).toBe('audio/ogg');
    expect(oggReport.suggestedActions).toContain('audio_transcode_opus');

    // Plain Text
    const textBytes = new TextEncoder().encode('# FileFusion Notes\nThis is plain markdown text.');
    const textReport = inspectFileBytes('notes.md', textBytes);
    expect(textReport.format).toBe('txt');
    expect(textReport.mimeType).toBe('text/plain');
    expect(textReport.suggestedActions).toContain('doc_convert_pdf');
  });
});
