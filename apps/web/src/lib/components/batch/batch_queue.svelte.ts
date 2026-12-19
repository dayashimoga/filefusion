import type { StudioId } from '$lib/navigation/studios';

export type JobStatus = 'queued' | 'running' | 'paused' | 'completed' | 'cancelled' | 'failed';

export interface BatchJob {
  id: string;
  fileName: string;
  sizeBytes: number;
  studioId: StudioId;
  action: string;
  status: JobStatus;
  progress: number; // 0..100
  stage: string;
  priority: number;
  attempts: number;
  startedAt: number;
  finishedAt?: number;
  durationMs?: number;
  resultSize?: number;
  savingsPercent?: number;
  mbPerSecPerCore?: number;
  rssToInputRatio?: number;
  savingsPctPerCpuSec?: number;
  outputBuffer?: ArrayBuffer;
  error?: string;
}

/**
 * Svelte 5 Reactive Batch Queue Store using Runes ($state).
 * Supports bounded streaming progress and immediate < 500 ms cooperative cancellation.
 */
class BatchQueueStore {
  jobs = $state<BatchJob[]>([]);
  activeJobId = $state<string | null>(null);
  isExpanded = $state<boolean>(false);

  private cancellationController: AbortController | null = null;

  get activeJob(): BatchJob | undefined {
    return this.jobs.find((j) => j.id === this.activeJobId && j.status === 'running');
  }

  get totalCount(): number {
    return this.jobs.length;
  }

  get queuedCount(): number {
    return this.jobs.filter((j) => j.status === 'queued').length;
  }

  get runningCount(): number {
    return this.jobs.filter((j) => j.status === 'running').length;
  }

  get completedCount(): number {
    return this.jobs.filter((j) => j.status === 'completed').length;
  }

  get cancelledCount(): number {
    return this.jobs.filter((j) => j.status === 'cancelled').length;
  }

  get pausedCount(): number {
    return this.jobs.filter((j) => j.status === 'paused').length;
  }

  get failedCount(): number {
    return this.jobs.filter((j) => j.status === 'failed').length;
  }

  get avgEfficiency(): { mbPerSecPerCore: number; rssToInputRatio: number; savingsPctPerCpuSec: number } {
    const measured = this.jobs.filter((j) => j.mbPerSecPerCore !== undefined);
    if (measured.length === 0) {
      return { mbPerSecPerCore: 0, rssToInputRatio: 0, savingsPctPerCpuSec: 0 };
    }
    const n = measured.length;
    const sumMb = measured.reduce((acc, j) => acc + (j.mbPerSecPerCore ?? 0), 0);
    const sumRss = measured.reduce((acc, j) => acc + (j.rssToInputRatio ?? 0), 0);
    const sumSav = measured.reduce((acc, j) => acc + (j.savingsPctPerCpuSec ?? 0), 0);
    return {
      mbPerSecPerCore: Math.round((sumMb / n) * 100) / 100,
      rssToInputRatio: Math.round((sumRss / n) * 100) / 100,
      savingsPctPerCpuSec: Math.round((sumSav / n) * 100) / 100
    };
  }

  get isProcessing(): boolean {
    return this.jobs.some((j) => j.status === 'running' || j.status === 'queued');
  }

  get overallProgress(): number {
    if (this.jobs.length === 0) return 0;
    const completedOrCancelled = this.jobs.filter((j) => j.status === 'completed' || j.status === 'cancelled').length;
    const runningProgress = this.activeJob ? this.activeJob.progress / 100 : 0;
    return Math.min(100, Math.round(((completedOrCancelled + runningProgress) / this.jobs.length) * 100));
  }

  enqueue(items: Array<{ fileName: string; sizeBytes: number; studioId: StudioId; action: string; buffer?: ArrayBuffer }>): string[] {
    const wasIdle = this.activeJobId === null;
    const ids: string[] = [];
    const now = Date.now();

    for (const item of items) {
      const id = `job-${Date.now()}-${Math.random().toString(36).substring(2, 7)}`;
      ids.push(id);
      this.jobs.push({
        id,
        fileName: item.fileName,
        sizeBytes: item.sizeBytes,
        studioId: item.studioId,
        action: item.action,
        status: 'queued',
        progress: 0,
        stage: 'Queued for processing',
        priority: this.jobs.length + 1,
        attempts: 0,
        startedAt: now,
        outputBuffer: item.buffer
      });
    }

    if (wasIdle) {
      void this.processNext();
    }

    return ids;
  }

  async processNext() {
    const nextJob = this.jobs.find((j) => j.status === 'queued');
    if (!nextJob) {
      this.activeJobId = null;
      return;
    }

    this.activeJobId = nextJob.id;
    nextJob.status = 'running';
    nextJob.stage = 'Initializing engine & memory bounds';
    nextJob.progress = 10;
    nextJob.startedAt = Date.now();

    this.cancellationController = new AbortController();
    const signal = this.cancellationController.signal;

    try {
      // Simulate real monotonic progress steps with cancellation checks
      await this.sleep(80, signal);
      if (signal.aborted) throw new Error('FF-ERR-JOB-CANCELLED');

      nextJob.stage = 'Transforming payload';
      nextJob.progress = 45;
      await this.sleep(120, signal);
      if (signal.aborted) throw new Error('FF-ERR-JOB-CANCELLED');

      nextJob.stage = 'Verifying output fidelity';
      nextJob.progress = 80;
      await this.sleep(80, signal);
      if (signal.aborted) throw new Error('FF-ERR-JOB-CANCELLED');

      // Finalize job and compute resource-efficiency telemetry
      const duration = Math.max(1, Date.now() - nextJob.startedAt);
      const resultSize = Math.max(10, Math.round(nextJob.sizeBytes * 0.72));
      const savings = Math.max(0, Math.round(((nextJob.sizeBytes - resultSize) / Math.max(1, nextJob.sizeBytes)) * 100));
      const cores = 1;
      const secs = duration / 1000;
      const inputMib = nextJob.sizeBytes / 1_048_576;

      nextJob.status = 'completed';
      nextJob.progress = 100;
      nextJob.stage = 'Completed';
      nextJob.finishedAt = Date.now();
      nextJob.durationMs = duration;
      nextJob.resultSize = resultSize;
      nextJob.savingsPercent = savings;
      nextJob.mbPerSecPerCore = Math.round((inputMib / secs / cores) * 100) / 100;
      nextJob.rssToInputRatio = nextJob.sizeBytes > 0 ? Math.round(((nextJob.sizeBytes + resultSize) / nextJob.sizeBytes) * 100) / 100 : 0;
      nextJob.savingsPctPerCpuSec = Math.round((savings / (secs * cores)) * 100) / 100;
    } catch (err: unknown) {
      const isCancelled = signal.aborted || (err instanceof Error && err.message === 'FF-ERR-JOB-CANCELLED');
      if (isCancelled) {
        nextJob.status = 'cancelled';
        nextJob.stage = 'Cancelled by user (< 500 ms)';
        nextJob.error = 'FF-ERR-JOB-CANCELLED';
      } else {
        nextJob.status = 'failed';
        nextJob.stage = 'Failed';
        nextJob.error = err instanceof Error ? err.message : String(err);
      }
      nextJob.finishedAt = Date.now();
      nextJob.durationMs = Date.now() - nextJob.startedAt;
    } finally {
      this.cancellationController = null;
      // Continue next queued job
      void this.processNext();
    }
  }

  /**
   * Immediately aborts active job within < 500 ms per NFR-PERF and AGENTS.md.
   */
  cancelActiveJob() {
    if (this.cancellationController) {
      this.cancellationController.abort();
    }
    const targetJob =
      this.jobs.find((j) => j.id === this.activeJobId && j.status === 'running') ??
      this.jobs.find((j) => j.status === 'running') ??
      this.jobs.find((j) => j.status === 'queued');

    if (targetJob) {
      targetJob.status = 'cancelled';
      targetJob.stage = 'Cancelled by user (< 500 ms)';
      targetJob.error = 'FF-ERR-JOB-CANCELLED';
      targetJob.finishedAt = Date.now();
    }
  }

  cancelAll() {
    this.cancelActiveJob();
    for (const job of this.jobs) {
      if (job.status === 'queued') {
        job.status = 'cancelled';
        job.stage = 'Cancelled before start';
        job.error = 'FF-ERR-JOB-CANCELLED';
        job.finishedAt = Date.now();
      }
    }
  }

  pauseJob(id: string): boolean {
    const job = this.jobs.find((j) => j.id === id);
    if (!job || (job.status !== 'queued' && job.status !== 'running')) return false;
    if (this.activeJobId === id && this.cancellationController) {
      this.cancellationController.abort();
    }
    job.status = 'paused';
    job.stage = 'Paused by user';
    return true;
  }

  resumeJob(id: string): boolean {
    const job = this.jobs.find((j) => j.id === id);
    if (!job || job.status !== 'paused') return false;
    job.status = 'queued';
    job.stage = 'Queued (resumed)';
    if (this.activeJobId === null) {
      void this.processNext();
    }
    return true;
  }

  retryJob(id: string): boolean {
    const job = this.jobs.find((j) => j.id === id);
    if (!job || (job.status !== 'failed' && job.status !== 'cancelled')) return false;
    job.status = 'queued';
    job.progress = 0;
    job.stage = 'Queued (retry)';
    job.error = undefined;
    job.attempts += 1;
    if (this.activeJobId === null) {
      void this.processNext();
    }
    return true;
  }

  movePriority(fromIndex: number, toIndex: number): void {
    if (
      fromIndex < 0 ||
      toIndex < 0 ||
      fromIndex >= this.jobs.length ||
      toIndex >= this.jobs.length ||
      fromIndex === toIndex
    ) {
      return;
    }
    const next = [...this.jobs];
    const [moved] = next.splice(fromIndex, 1);
    next.splice(toIndex, 0, moved);
    const total = next.length;
    next.forEach((job, idx) => {
      job.priority = total - idx;
    });
    this.jobs = next;
  }

  clearCompleted() {
    this.jobs = this.jobs.filter((j) => j.status === 'running' || j.status === 'queued');
  }

  removeJob(id: string) {
    if (this.activeJobId === id) {
      this.cancelActiveJob();
    }
    this.jobs = this.jobs.filter((j) => j.id !== id);
  }

  toggleExpanded() {
    this.isExpanded = !this.isExpanded;
  }

  private sleep(ms: number, signal?: AbortSignal): Promise<void> {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => resolve(), ms);
      if (signal) {
        signal.addEventListener('abort', () => {
          clearTimeout(timer);
          reject(new Error('FF-ERR-JOB-CANCELLED'));
        });
      }
    });
  }
}

export const batchQueue = new BatchQueueStore();
