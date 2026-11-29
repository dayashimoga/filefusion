/**
 * @file storage.test.ts
 * Vitest suite for OPFS and IndexedDB storage staging and quota estimation (`PLAT-WEB`).
 */

import { describe, it, expect, beforeEach } from 'vitest';
import { BrowserStagingStorage } from './opfs_storage';

describe('Browser Large File Staging Storage (OPFS / IndexedDB)', () => {
  let storage: BrowserStagingStorage;

  beforeEach(() => {
    storage = new BrowserStagingStorage();
  });

  it('reports storage quota within the 2 GB tab ceiling constraint', async () => {
    const quota = await storage.getQuota();
    expect(quota.quotaBytes).toBeGreaterThanOrEqual(2 * 1024 * 1024 * 1024);
    expect(quota.usageBytes).toBeGreaterThanOrEqual(0);
    expect(quota.usagePercent).toBeGreaterThanOrEqual(0);
    expect(quota.usagePercent).toBeLessThanOrEqual(100);
  });

  it('stages binary data and reads it back bit-for-bit', async () => {
    const payload = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]); // PNG header
    const filename = 'test_image.png';

    const savedName = await storage.stageFile(filename, payload);
    expect(savedName).toContain('test_image.png');

    const retrieved = await storage.readFile(savedName);
    expect(retrieved).not.toBeNull();
    expect(retrieved).toEqual(payload);
  });

  it('stages Blob data and reads back array buffer', async () => {
    const blob = new Blob(['FileFusion Test Blob Payload'], { type: 'text/plain' });
    const filename = 'sample.txt';

    const savedName = await storage.stageFile(filename, blob);
    const retrieved = await storage.readFile(savedName);
    expect(retrieved).not.toBeNull();

    const decoded = new TextDecoder().decode(retrieved!);
    expect(decoded).toBe('FileFusion Test Blob Payload');
  });

  it('lists and deletes staged files individually', async () => {
    await storage.stageFile('doc1.pdf', new Uint8Array([1, 2, 3]));
    await storage.stageFile('doc2.pdf', new Uint8Array([4, 5, 6]));

    const list = await storage.listFiles();
    expect(list.some((f) => f.includes('doc1.pdf'))).toBe(true);
    expect(list.some((f) => f.includes('doc2.pdf'))).toBe(true);

    const deleted = await storage.deleteFile('doc1.pdf');
    expect(deleted).toBe(true);

    const afterList = await storage.listFiles();
    expect(afterList.some((f) => f.includes('doc1.pdf'))).toBe(false);
    expect(afterList.some((f) => f.includes('doc2.pdf'))).toBe(true);
  });

  it('purges all temporary staged files with clearTempFiles()', async () => {
    await storage.stageFile('alpha.bin', new Uint8Array([1]));
    await storage.stageFile('beta.bin', new Uint8Array([2]));
    await storage.stageFile('gamma.bin', new Uint8Array([3]));

    const count = await storage.clearTempFiles();
    expect(count).toBeGreaterThanOrEqual(3);

    const remaining = await storage.listFiles();
    expect(remaining).toHaveLength(0);
  });
});
