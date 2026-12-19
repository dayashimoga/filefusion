import { describe, it, expect, beforeEach } from 'vitest';
import { batchQueue } from '$lib/components/batch/batch_queue.svelte';

describe('Batch Queue Streaming & < 500 ms Cancellation', () => {
  beforeEach(() => {
    batchQueue.clearCompleted();
    for (const job of [...batchQueue.jobs]) {
      batchQueue.removeJob(job.id);
    }
  });

  it('enqueues multiple jobs and tracks status', () => {
    const ids = batchQueue.enqueue([
      { fileName: 'doc1.pdf', sizeBytes: 1024 * 500, studioId: 'pdf', action: 'Merge' },
      { fileName: 'photo.png', sizeBytes: 1024 * 1024, studioId: 'compress', action: 'Compress' }
    ]);

    expect(ids.length).toBe(2);
    expect(batchQueue.totalCount).toBeGreaterThanOrEqual(1);
  });

  it('executes cancellation within < 500 ms and tags job FF-ERR-JOB-CANCELLED', async () => {
    batchQueue.enqueue([
      { fileName: 'large_archive.zip', sizeBytes: 50 * 1024 * 1024, studioId: 'archive', action: 'Pack' }
    ]);

    expect(batchQueue.isProcessing).toBe(true);

    const startTime = Date.now();
    batchQueue.cancelActiveJob();
    const duration = Date.now() - startTime;

    expect(duration).toBeLessThan(500); // Strict NFR-PERF bound

    // Verify cancelled state
    const job = batchQueue.jobs[0];
    expect(job.status).toBe('cancelled');
    expect(job.error).toBe('FF-ERR-JOB-CANCELLED');
    expect(job.stage).toContain('Cancelled');
  });

  it('cancels all queued and active jobs on cancelAll', () => {
    batchQueue.enqueue([
      { fileName: 'fileA.txt', sizeBytes: 100, studioId: 'convert', action: 'Convert' },
      { fileName: 'fileB.txt', sizeBytes: 200, studioId: 'convert', action: 'Convert' },
      { fileName: 'fileC.txt', sizeBytes: 300, studioId: 'convert', action: 'Convert' }
    ]);

    batchQueue.cancelAll();

    for (const job of batchQueue.jobs) {
      expect(job.status).toBe('cancelled');
    }
  });

  it('removes jobs from queue correctly', () => {
    const [id] = batchQueue.enqueue([
      { fileName: 'to_remove.md', sizeBytes: 512, studioId: 'convert', action: 'HTML' }
    ]);

    expect(batchQueue.jobs.some((j) => j.id === id)).toBe(true);
    batchQueue.removeJob(id);
    expect(batchQueue.jobs.some((j) => j.id === id)).toBe(false);
  });

  it('supports pause, resume, retry failed, and priority reordering', () => {
    const [id1, id2, id3] = batchQueue.enqueue([
      { fileName: 'first.pdf', sizeBytes: 2048, studioId: 'pdf', action: 'Compress' },
      { fileName: 'second.png', sizeBytes: 4096, studioId: 'image', action: 'WebP' },
      { fileName: 'third.txt', sizeBytes: 512, studioId: 'convert', action: 'HTML' }
    ]);

    expect(batchQueue.pauseJob(id3)).toBe(true);
    expect(batchQueue.jobs.find((j) => j.id === id3)?.status).toBe('paused');
    expect(batchQueue.resumeJob(id3)).toBe(true);
    expect(batchQueue.jobs.find((j) => j.id === id3)?.status).toBe('queued');

    batchQueue.cancelActiveJob();
    expect(batchQueue.retryJob(id1)).toBe(true);
    expect(batchQueue.jobs.find((j) => j.id === id1)?.attempts).toBe(1);

    batchQueue.movePriority(0, 1);
    expect(batchQueue.jobs[1].id).toBe(id1);
    expect(id2).toBeTruthy();
  });

  it('runs multiple jobs concurrently with real executors and stores output metadata (20.5.1)', async () => {
    let inFlight = 0;
    let peakInFlight = 0;

    const makeExec = (name: string) => async () => {
      inFlight += 1;
      peakInFlight = Math.max(peakInFlight, inFlight);
      await new Promise((r) => setTimeout(r, 30));
      inFlight -= 1;
      const bytes = new TextEncoder().encode(`converted:${name}`);
      return {
        outputBuffer: new Uint8Array(bytes).buffer,
        outputMime: 'text/plain',
        outputFileName: `${name}.out.txt`,
        resultSize: bytes.byteLength
      };
    };

    const ids = batchQueue.enqueue([
      { fileName: 'a.md', sizeBytes: 100, studioId: 'convert', action: 'To HTML', executor: makeExec('a') },
      { fileName: 'b.md', sizeBytes: 120, studioId: 'convert', action: 'To HTML', executor: makeExec('b') }
    ]);

    await new Promise((r) => setTimeout(r, 120));
    expect(peakInFlight).toBeGreaterThanOrEqual(2);
    for (const id of ids) {
      const job = batchQueue.jobs.find((j) => j.id === id);
      expect(job?.status).toBe('completed');
      expect(job?.outputBuffer?.byteLength).toBeGreaterThan(0);
      expect(job?.outputMime).toBe('text/plain');
      expect(job?.outputFileName).toMatch(/\.out\.txt$/);
    }
  });
});
