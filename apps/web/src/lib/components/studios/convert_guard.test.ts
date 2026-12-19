import { describe, it, expect } from 'vitest';
import { evaluateConvertSource } from './convert_guard';

describe('Web Convert Studio Binary Preview Guard', () => {
  it('blocks binary image, video, audio, pdf, and archive inputs with smart studio routing', () => {
    const jpg = evaluateConvertSource({ fileName: 'IMG-20261201-WA0004(1).jpg', format: 'jpeg', mimeType: 'image/jpeg' });
    expect(jpg.isTextConvertible).toBe(false);
    expect(jpg.recommendedStudioId).toBe('image');
    expect(jpg.recommendedStudioLabel).toBe('Image Studio');

    const mp4 = evaluateConvertSource({ fileName: 'sample-5s.mp4', format: 'mp4', mimeType: 'video/mp4' });
    expect(mp4.isTextConvertible).toBe(false);
    expect(mp4.recommendedStudioId).toBe('video');

    const m4a = evaluateConvertSource({ fileName: 'voice.m4a', format: 'm4a', mimeType: 'audio/mp4' });
    expect(m4a.isTextConvertible).toBe(false);
    expect(m4a.recommendedStudioId).toBe('audio');

    const pdf = evaluateConvertSource({ fileName: 'report.pdf', format: 'pdf', mimeType: 'application/pdf' });
    expect(pdf.isTextConvertible).toBe(false);
    expect(pdf.recommendedStudioId).toBe('pdf');

    const zip = evaluateConvertSource({ fileName: 'backup.zip', format: 'zip', mimeType: 'application/zip' });
    expect(zip.isTextConvertible).toBe(false);
    expect(zip.recommendedStudioId).toBe('archive');
  });

  it('blocks unknown/executable binary payloads safely', () => {
    const exe = evaluateConvertSource({ fileName: 'fake.txt', format: 'exe', mimeType: 'application/x-dosexec' });
    expect(exe.isTextConvertible).toBe(false);
    expect(exe.recommendedStudioId).toBe('intelligence');
  });

  it('allows text, markup, and structured data sources', () => {
    expect(evaluateConvertSource({ fileName: 'README.md', format: 'txt', mimeType: 'text/plain' }).isTextConvertible).toBe(true);
    expect(evaluateConvertSource({ fileName: 'data.json', format: 'json', mimeType: 'application/json' }).isTextConvertible).toBe(true);
    expect(evaluateConvertSource({ fileName: 'index.html', format: 'html', mimeType: 'text/html' }).isTextConvertible).toBe(true);
    expect(evaluateConvertSource({ fileName: 'logo.svg', format: 'svg', mimeType: 'image/svg+xml' }).isTextConvertible).toBe(true);
  });
});
