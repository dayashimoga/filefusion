<!--
  @file JobsActivityStudio.svelte
  Unified Jobs & Activity Studio (`15.2.3`) for `history` route:
  - Real-time reactive batch job monitor with status KPIs, search, filter pills, color-coded progress bars
  - Cancellation (< 500 ms), Clear Completed, and direct artifact downloads
  - Real OPFS (`browserStorage`) staged artifacts panel with quota meter, download, preview, and purge
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { batchQueue, type BatchJob } from '$lib/components/batch/batch_queue.svelte';
  import { browserStorage, type StorageQuotaInfo } from '$lib/storage/opfs_storage';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import { packStoredBinaryZip } from './doc_convert';
  import { filterJobs } from './preview_ops';

  interface Props {
    onOpenPreview?: (file: File) => void;
  }

  let { onOpenPreview }: Props = $props();

  type StatusFilter = 'all' | 'active' | 'paused' | 'completed' | 'failed' | 'cancelled';

  let searchQuery = $state<string>('');
  let statusFilter = $state<StatusFilter>('all');
  let dragSourceIndex = $state<number | null>(null);

  let opfsFiles = $state<string[]>([]);
  let quota = $state<StorageQuotaInfo | null>(null);
  let opfsStatus = $state<string>('');

  onMount(() => {
    void refreshOpfs();
  });

  async function refreshOpfs() {
    quota = await browserStorage.getQuota();
    opfsFiles = await browserStorage.listFiles();
  }

  const filteredJobs = $derived(filterJobs(batchQueue.jobs, searchQuery, statusFilter));
  const failedCount = $derived(batchQueue.failedCount);
  const downloadableJobs = $derived(batchQueue.jobs.filter((j) => j.status === 'completed' && Boolean(j.outputBuffer)));
  const efficiency = $derived(batchQueue.avgEfficiency);

  function statusTone(status: BatchJob['status']): string {
    if (status === 'completed') return 'success';
    if (status === 'running' || status === 'queued' || status === 'paused') return 'warning';
    return 'danger';
  }

  function handleDropReorder(targetJobId: string) {
    if (dragSourceIndex === null) return;
    const toIndex = batchQueue.jobs.findIndex((j) => j.id === targetJobId);
    if (toIndex >= 0 && dragSourceIndex !== toIndex) {
      batchQueue.movePriority(dragSourceIndex, toIndex);
    }
    dragSourceIndex = null;
  }

  function moveJobById(jobId: string, delta: -1 | 1) {
    const idx = batchQueue.jobs.findIndex((j) => j.id === jobId);
    if (idx < 0) return;
    batchQueue.movePriority(idx, idx + delta);
  }

  function downloadJobOutput(job: BatchJob) {
    if (!job.outputBuffer) return;
    const blob = new Blob([job.outputBuffer], { type: job.outputMime ?? 'application/octet-stream' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = job.outputFileName ?? `output_${job.fileName}`;
    a.click();
    URL.revokeObjectURL(url);
  }

  function previewJobOutput(job: BatchJob) {
    if (!onOpenPreview || !job.outputBuffer) return;
    const file = new File([job.outputBuffer], job.outputFileName ?? job.fileName, {
      type: job.outputMime ?? 'application/octet-stream'
    });
    onOpenPreview(file);
  }

  function retryAllFailed() {
    for (const job of batchQueue.jobs) {
      if (job.status === 'failed' || job.status === 'cancelled') {
        batchQueue.retryJob(job.id);
      }
    }
  }

  function downloadAllAsZip() {
    if (downloadableJobs.length === 0) return;
    const entries = downloadableJobs.map((job, idx) => ({
      name: job.outputFileName ?? `${idx + 1}_${job.fileName}`,
      data: new Uint8Array(job.outputBuffer!)
    }));
    const zipBytes = packStoredBinaryZip(entries);
    const blob = new Blob([new Uint8Array(zipBytes)], { type: 'application/zip' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'filefusion_batch_outputs.zip';
    a.click();
    URL.revokeObjectURL(url);
    opfsStatus = `Downloaded ${entries.length} completed output(s) as filefusion_batch_outputs.zip.`;
  }

  function formatEta(etaMs?: number): string {
    if (etaMs === undefined || etaMs <= 0) return '';
    if (etaMs < 1000) return `${etaMs} ms`;
    return `${(etaMs / 1000).toFixed(1)}s`;
  }

  async function downloadOpfsFile(name: string) {
    const data = await browserStorage.readFile(name);
    if (!data) {
      opfsStatus = `Unable to read staged artifact '${name}'.`;
      return;
    }
    const cleanName = name.replace(/^ff_temp_/, '');
    const blob = new Blob([data as BlobPart], { type: 'application/octet-stream' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = cleanName;
    a.click();
    URL.revokeObjectURL(url);
    opfsStatus = `Downloaded '${cleanName}' (${formatBytes(data.byteLength)}).`;
  }

  async function previewOpfsFile(name: string) {
    if (!onOpenPreview) return;
    const data = await browserStorage.readFile(name);
    if (!data) return;
    const cleanName = name.replace(/^ff_temp_/, '');
    const file = new File([data as BlobPart], cleanName);
    onOpenPreview(file);
  }

  async function deleteOpfsFile(name: string) {
    await browserStorage.deleteFile(name);
    opfsStatus = `Removed '${name}'.`;
    await refreshOpfs();
  }

  async function purgeOpfs() {
    const count = await browserStorage.clearTempFiles();
    opfsStatus = `Purged ${count} staged artifact(s).`;
    await refreshOpfs();
  }

  function formatTime(ts: number): string {
    return new Date(ts).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
  }
</script>

<div class="jobs-studio">
  <!-- Summary KPIs -->
  <section class="kpi-grid" aria-label="Job Summary Metrics">
    <div class="kpi-card">
      <span class="kpi-label">Active / Queued</span>
      <strong class="kpi-val">{batchQueue.runningCount + batchQueue.queuedCount}</strong>
    </div>
    <div class="kpi-card amber">
      <span class="kpi-label">Paused</span>
      <strong class="kpi-val">{batchQueue.pausedCount}</strong>
    </div>
    <div class="kpi-card green">
      <span class="kpi-label">Completed</span>
      <strong class="kpi-val">{batchQueue.completedCount}</strong>
    </div>
    <div class="kpi-card red">
      <span class="kpi-label">Failed / Cancelled</span>
      <strong class="kpi-val">{failedCount + batchQueue.cancelledCount}</strong>
    </div>
  </section>

  <!-- Live Resource-Efficiency Telemetry Meters -->
  <section class="panel efficiency-strip" aria-label="Resource-Efficiency Telemetry">
    <div class="eff-metric">
      <span class="kpi-label">Throughput / Core</span>
      <strong class="eff-val">{efficiency.mbPerSecPerCore.toFixed(2)} MB/s</strong>
    </div>
    <div class="eff-metric">
      <span class="kpi-label">Peak RSS / Input</span>
      <strong class="eff-val">{efficiency.rssToInputRatio.toFixed(2)}&times;</strong>
    </div>
    <div class="eff-metric">
      <span class="kpi-label">% Saved / CPU-s</span>
      <strong class="eff-val">{efficiency.savingsPctPerCpuSec.toFixed(2)}%</strong>
    </div>
    <span class="eff-hint">Drag queued rows (or use &uarr;/&darr;) to reprioritize execution order.</span>
  </section>

  <!-- Filter & Controls Bar -->
  <section class="panel controls-bar">
    <input
      type="search"
      class="search-input"
      placeholder="Search by file name, studio, or action..."
      bind:value={searchQuery}
    />

    <div class="filter-pills" role="tablist" aria-label="Filter jobs by status">
      {#each (['all', 'active', 'paused', 'completed', 'failed', 'cancelled'] as StatusFilter[]) as tab}
        <button
          type="button"
          class="pill"
          class:active={statusFilter === tab}
          onclick={() => (statusFilter = tab)}
        >
          {tab[0].toUpperCase() + tab.slice(1)}
        </button>
      {/each}
    </div>

    <div class="bulk-actions">
      {#if downloadableJobs.length > 0}
        <button type="button" class="secondary-btn" onclick={downloadAllAsZip}>
          Download All as ZIP ({downloadableJobs.length})
        </button>
      {/if}
      {#if failedCount > 0 || batchQueue.cancelledCount > 0}
        <button type="button" class="secondary-btn" onclick={retryAllFailed}>
          Retry Failed
        </button>
      {/if}
      {#if batchQueue.isProcessing}
        <button type="button" class="danger-btn" onclick={() => batchQueue.cancelAll()}>Cancel All</button>
      {/if}
      <button type="button" class="secondary-btn" onclick={() => batchQueue.clearCompleted()}>Clear Finished</button>
    </div>
  </section>

  <!-- Live Job List -->
  <section class="panel">
    <div class="panel-head">
      <h2 class="panel-title">Conversion &amp; Processing Jobs ({filteredJobs.length})</h2>
      <span class="live-dot">Auto-updating</span>
    </div>

    {#if filteredJobs.length === 0}
      <p class="empty-note">
        No matching jobs yet. Run an action from Image, Convert, Compress, PDF, or Archive Studio to track progress here.
      </p>
    {:else}
      <ul class="job-list">
        {#each filteredJobs as job (job.id)}
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
          <li
            class={`job-card ${statusTone(job.status)}`}
            draggable="true"
            ondragstart={() => (dragSourceIndex = batchQueue.jobs.findIndex((j) => j.id === job.id))}
            ondragover={(e) => e.preventDefault()}
            ondrop={() => handleDropReorder(job.id)}
          >
            <div class="job-top">
              <div class="job-meta">
                <span class="drag-handle" title="Drag to reorder priority">&#9776;</span>
                <span class={`status-badge ${statusTone(job.status)}`}>{job.status.toUpperCase()}</span>
                <strong class="job-name">{job.fileName}</strong>
                <span class="job-sub">
                  {job.studioId.toUpperCase()} &bull; {job.action} &bull; P{job.priority}
                  {#if job.attempts > 0}
                    &bull; Retry #{job.attempts}
                  {/if}
                </span>
              </div>
              <span class="job-time">
                {formatTime(job.startedAt)}
                {#if job.durationMs !== undefined}
                  &bull; {job.durationMs} ms
                {/if}
              </span>
            </div>

            <div class="progress-track">
              <div
                class={`progress-fill ${statusTone(job.status)}`}
                style:width={`${Math.max(0, Math.min(100, job.progress))}%`}
              ></div>
            </div>

            <div class="job-bottom">
              <span class="job-stage">
                {job.stage} ({job.progress}%)
                {#if job.resultSize !== undefined}
                  &bull; {formatBytes(job.sizeBytes)} &rarr; {formatBytes(job.resultSize)}
                  {#if job.savingsPercent !== undefined}
                    (-{job.savingsPercent}%)
                  {/if}
                {/if}
                {#if job.throughputMbPerSec !== undefined && job.throughputMbPerSec > 0}
                  &bull; {job.throughputMbPerSec.toFixed(2)} MB/s
                {/if}
                {#if job.status === 'running' && job.etaMs}
                  &bull; ETA {formatEta(job.etaMs)}
                {/if}
                {#if job.mbPerSecPerCore !== undefined}
                  &bull; {job.mbPerSecPerCore.toFixed(2)} MB/s/core
                {/if}
                {#if job.error && job.status === 'failed'}
                  &bull; Error: {job.error}
                {/if}
              </span>
              <div class="job-actions">
                <button type="button" class="link-btn muted" title="Move up" onclick={() => moveJobById(job.id, -1)}>
                  &uarr;
                </button>
                <button type="button" class="link-btn muted" title="Move down" onclick={() => moveJobById(job.id, 1)}>
                  &darr;
                </button>
                {#if job.status === 'running' || job.status === 'queued'}
                  <button type="button" class="link-btn" onclick={() => batchQueue.pauseJob(job.id)}>Pause</button>
                  <button type="button" class="link-btn danger" onclick={() => batchQueue.cancelJob(job.id)}>
                    Cancel
                  </button>
                {/if}
                {#if job.status === 'paused'}
                  <button type="button" class="link-btn" onclick={() => batchQueue.resumeJob(job.id)}>Resume</button>
                  <button type="button" class="link-btn danger" onclick={() => batchQueue.cancelJob(job.id)}>
                    Cancel
                  </button>
                {/if}
                {#if job.status === 'failed' || job.status === 'cancelled'}
                  <button type="button" class="link-btn" onclick={() => batchQueue.retryJob(job.id)}>Retry</button>
                {/if}
                {#if job.outputBuffer && onOpenPreview}
                  <button type="button" class="link-btn" onclick={() => previewJobOutput(job)}>Open in Preview</button>
                {/if}
                {#if job.outputBuffer}
                  <button type="button" class="link-btn" onclick={() => downloadJobOutput(job)}>Download</button>
                {/if}
                <button type="button" class="link-btn muted" onclick={() => batchQueue.removeJob(job.id)}>
                  Remove
                </button>
              </div>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <!-- OPFS Staged Artifacts -->
  <section class="panel">
    <div class="panel-head">
      <div>
        <h2 class="panel-title">OPFS Staged Artifacts ({opfsFiles.length})</h2>
        {#if quota}
          <span class="job-sub">
            {quota.isOpfsSupported ? 'OPFS Active' : 'In-Memory Fallback'} &bull;
            {formatBytes(quota.usageBytes)} / {formatBytes(quota.quotaBytes)} ({quota.usagePercent}%)
          </span>
        {/if}
      </div>
      <div class="bulk-actions">
        <button type="button" class="secondary-btn" onclick={refreshOpfs}>Refresh</button>
        {#if opfsFiles.length > 0}
          <button type="button" class="danger-btn" onclick={purgeOpfs}>Purge Cache</button>
        {/if}
      </div>
    </div>

    {#if opfsStatus}
      <p class="opfs-note">{opfsStatus}</p>
    {/if}

    {#if opfsFiles.length === 0}
      <p class="empty-note">No staged OPFS artifacts present. Processed outputs saved to browser storage appear here for download or preview.</p>
    {:else}
      <ul class="artifact-list">
        {#each opfsFiles as name (name)}
          <li class="artifact-row">
            <UiIcon name="file" size={15} color="var(--ff-primary)" />
            <code class="artifact-name">{name}</code>
            <div class="job-actions">
              {#if onOpenPreview}
                <button type="button" class="link-btn" onclick={() => previewOpfsFile(name)}>Preview</button>
              {/if}
              <button type="button" class="link-btn" onclick={() => downloadOpfsFile(name)}>Download</button>
              <button type="button" class="link-btn danger" onclick={() => deleteOpfsFile(name)}>Delete</button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .jobs-studio {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .kpi-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 12px;
  }

  @media (max-width: 720px) {
    .kpi-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  .kpi-card {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .kpi-card.green {
    border-left: 3px solid var(--ff-success);
  }
  .kpi-card.amber {
    border-left: 3px solid var(--ff-warning);
  }
  .kpi-card.red {
    border-left: 3px solid var(--ff-danger);
  }

  .kpi-label {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
  }

  .kpi-val {
    font-size: 1.45rem;
    color: var(--ff-text-primary);
  }

  .panel {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    padding: 15px 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .controls-bar {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 10px;
  }

  .search-input {
    flex: 1;
    min-width: 200px;
    padding: 7px 10px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
    font-size: 0.82rem;
  }

  .filter-pills,
  .bulk-actions,
  .job-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .pill,
  .secondary-btn,
  .danger-btn {
    border-radius: var(--ff-radius-sm);
    padding: 6px 11px;
    font-size: 0.76rem;
    font-weight: 600;
    cursor: pointer;
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
  }

  .pill.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
  }

  .danger-btn {
    border-color: var(--ff-danger);
    color: var(--ff-danger);
  }

  .panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .panel-title {
    margin: 0;
    font-size: 0.94rem;
    color: var(--ff-text-primary);
  }

  .live-dot {
    font-size: 0.72rem;
    font-weight: 600;
    color: var(--ff-success);
  }

  .job-list,
  .artifact-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .job-card {
    padding: 12px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    border: 1px solid var(--ff-border);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .job-top,
  .job-bottom {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .job-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .job-name {
    font-size: 0.86rem;
    color: var(--ff-text-primary);
  }

  .job-sub,
  .job-time,
  .job-stage,
  .empty-note,
  .opfs-note {
    margin: 0;
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .opfs-note {
    color: var(--ff-primary);
  }

  .status-badge {
    font-size: 0.68rem;
    font-weight: 700;
    padding: 2px 7px;
    border-radius: 4px;
    border: 1px solid currentColor;
  }

  .status-badge.success {
    color: var(--ff-success);
  }
  .status-badge.warning {
    color: var(--ff-warning);
  }
  .status-badge.danger {
    color: var(--ff-danger);
  }

  .progress-track {
    height: 6px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    transition: width 160ms ease;
  }

  .progress-fill.success {
    background: var(--ff-success);
  }
  .progress-fill.warning {
    background: var(--ff-warning);
  }
  .progress-fill.danger {
    background: var(--ff-danger);
  }

  .artifact-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
  }

  .artifact-name {
    flex: 1;
    font-size: 0.78rem;
    color: var(--ff-text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .link-btn {
    border: none;
    background: transparent;
    color: var(--ff-primary);
    font-size: 0.76rem;
    font-weight: 600;
    cursor: pointer;
    padding: 2px 4px;
  }

  .link-btn.danger {
    color: var(--ff-danger);
  }

  .link-btn.muted {
    color: var(--ff-text-muted);
  }

  .efficiency-strip {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 14px;
    padding: 10px 16px;
  }

  .eff-metric {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .eff-val {
    font-size: 0.96rem;
    color: var(--ff-primary);
  }

  .eff-hint {
    font-size: 0.74rem;
    color: var(--ff-text-muted);
  }

  .drag-handle {
    cursor: grab;
    color: var(--ff-text-muted);
    font-size: 0.85rem;
    user-select: none;
  }
</style>
