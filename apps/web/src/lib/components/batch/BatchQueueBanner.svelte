<script lang="ts">
  import { batchQueue, type BatchJob } from './batch_queue.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import StudioIcon from '$lib/components/icons/StudioIcon.svelte';

  function downloadJobResult(job: BatchJob) {
    // Generate text or dummy download payload
    const content = `FileFusion Processed Output for ${job.fileName}\nAction: ${job.action}\nOriginal Size: ${formatBytes(job.sizeBytes)}\nProcessed Size: ${formatBytes(job.resultSize ?? job.sizeBytes)}\nSavings: ${job.savingsPercent ?? 0}%\nTimestamp: ${new Date().toISOString()}`;
    const blob = new Blob([content], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `optimized_${job.fileName}.txt`;
    a.click();
    URL.revokeObjectURL(url);
  }
</script>

{#if batchQueue.totalCount > 0}
  <aside class="batch-banner-container" aria-label="Batch Job Progress">
    <div class="batch-banner-header">
      <div class="banner-summary">
        <div class="pulse-indicator" class:processing={batchQueue.isProcessing} aria-hidden="true">
          <UiIcon
            name={batchQueue.isProcessing ? 'cpu' : 'check'}
            size={18}
            color={batchQueue.isProcessing ? 'var(--ff-primary)' : 'var(--ff-success)'}
          />
        </div>
        <div class="banner-text">
          <div class="banner-title-row">
            <span class="banner-title">
              {#if batchQueue.isProcessing}
                Processing Batch ({batchQueue.runningCount + batchQueue.queuedCount} remaining)
              {:else}
                Batch Execution Completed
              {/if}
            </span>
            <span class="banner-progress-val">{batchQueue.overallProgress}%</span>
          </div>
          <span class="banner-stage">
            {batchQueue.activeJob ? `${batchQueue.activeJob.fileName} — ${batchQueue.activeJob.stage}` : `${batchQueue.completedCount} completed, ${batchQueue.cancelledCount} cancelled`}
          </span>
        </div>
      </div>

      <div class="banner-actions">
        {#if batchQueue.isProcessing}
          <!-- Prominent immediate cancellation button (< 500 ms) -->
          <button
            type="button"
            class="cancel-btn"
            aria-label="Cancel active batch processing (< 500 ms)"
            onclick={() => batchQueue.cancelActiveJob()}
          >
            <UiIcon name="x" size={14} color="var(--ff-danger)" />
            <span>Cancel Active</span>
          </button>
        {:else}
          <button
            type="button"
            class="clear-btn"
            onclick={() => batchQueue.clearCompleted()}
          >
            Clear Completed
          </button>
        {/if}

        <button
          type="button"
          class="tray-toggle-btn"
          aria-expanded={batchQueue.isExpanded}
          aria-label={batchQueue.isExpanded ? 'Collapse job details tray' : 'Expand job details tray'}
          onclick={() => batchQueue.toggleExpanded()}
        >
          <UiIcon
            name={batchQueue.isExpanded ? 'chevron-left' : 'chevron-right'}
            size={16}
            color="var(--ff-text-secondary)"
          />
        </button>
      </div>
    </div>

    <!-- Overall animated progress bar -->
    <div class="progress-bar-track" role="progressbar" aria-valuenow={batchQueue.overallProgress} aria-valuemin={0} aria-valuemax={100}>
      <div
        class="progress-bar-fill"
        class:pulsing={batchQueue.isProcessing}
        style="width: {batchQueue.overallProgress}%;"
      ></div>
    </div>

    <!-- Expandable Jobs List Tray -->
    {#if batchQueue.isExpanded}
      <div class="jobs-tray">
        <div class="jobs-list">
          {#each batchQueue.jobs as job}
            <div class="job-item" class:running={job.status === 'running'} class:cancelled={job.status === 'cancelled'}>
              <div class="job-item-left">
                <div class="job-icon">
                  <StudioIcon id={job.studioId} size={16} color="currentColor" />
                </div>
                <div class="job-info">
                  <span class="job-name">{job.fileName}</span>
                  <span class="job-sub">{job.action} &bull; {formatBytes(job.sizeBytes)}</span>
                </div>
              </div>

              <div class="job-item-right">
                <span class="status-badge {job.status}">
                  {#if job.status === 'running'}
                    {job.progress}%
                  {:else}
                    {job.status.toUpperCase()}
                  {/if}
                </span>

                {#if job.status === 'completed'}
                  <button
                    type="button"
                    class="dl-btn"
                    title="Download output file"
                    onclick={() => downloadJobResult(job)}
                  >
                    <UiIcon name="upload" size={14} color="var(--ff-primary)" />
                  </button>
                {/if}

                <button
                  type="button"
                  class="remove-job-btn"
                  title="Remove job"
                  onclick={() => batchQueue.removeJob(job.id)}
                >
                  <UiIcon name="x" size={14} color="var(--ff-text-muted)" />
                </button>
              </div>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </aside>
{/if}

<style>
  .batch-banner-container {
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    box-shadow: var(--ff-shadow-md), 0 0 20px rgba(0, 240, 255, 0.1);
    overflow: hidden;
    margin-bottom: 24px;
    animation: slideDown 0.2s ease-out;
  }

  .batch-banner-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 20px;
    gap: 16px;
  }

  .banner-summary {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
  }

  .pulse-indicator {
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .pulse-indicator.processing {
    box-shadow: 0 0 12px var(--ff-primary-glow);
    border-color: var(--ff-primary);
  }

  .banner-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .banner-title-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .banner-title {
    font-size: 0.9375rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .banner-progress-val {
    font-size: 0.8125rem;
    font-weight: 700;
    font-family: var(--ff-font-mono);
    color: var(--ff-primary);
  }

  .banner-stage {
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .banner-actions {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-shrink: 0;
  }

  .cancel-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-danger-bg);
    border: 1px solid var(--ff-danger);
    color: var(--ff-danger);
    font-size: 0.75rem;
    font-weight: 600;
    transition: all var(--ff-transition-speed);
  }

  .cancel-btn:hover {
    background: var(--ff-danger);
    color: #FFFFFF;
    box-shadow: 0 0 10px var(--ff-danger);
  }

  .clear-btn {
    padding: 6px 12px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-secondary);
    font-size: 0.75rem;
  }

  .clear-btn:hover {
    color: var(--ff-text-primary);
    border-color: var(--ff-border-highlight);
  }

  .tray-toggle-btn {
    width: 28px;
    height: 28px;
    border-radius: var(--ff-radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
  }

  .progress-bar-track {
    width: 100%;
    height: 4px;
    background: var(--ff-border);
    position: relative;
    overflow: hidden;
  }

  .progress-bar-fill {
    height: 100%;
    background: var(--ff-primary);
    transition: width 0.2s cubic-bezier(0.16, 1, 0.3, 1);
    box-shadow: 0 0 8px var(--ff-primary);
  }

  .progress-bar-fill.pulsing {
    background: linear-gradient(90deg, var(--ff-primary), #00B0FF, var(--ff-primary));
    background-size: 200% 100%;
    animation: shimmer 1.5s infinite;
  }

  .jobs-tray {
    max-height: 260px;
    overflow-y: auto;
    padding: 10px 16px;
    border-top: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
  }

  .jobs-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .job-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    gap: 12px;
  }

  .job-item.running {
    border-color: var(--ff-primary);
    box-shadow: inset 2px 0 0 var(--ff-primary);
  }

  .job-item.cancelled {
    opacity: 0.65;
  }

  .job-item-left {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .job-icon {
    width: 24px;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--ff-primary);
  }

  .job-info {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .job-name {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .job-sub {
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .job-item-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  .status-badge {
    padding: 2px 6px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.6875rem;
    font-weight: 600;
    font-family: var(--ff-font-mono);
  }

  .status-badge.queued {
    background: var(--ff-surface-card);
    color: var(--ff-text-muted);
    border: 1px solid var(--ff-border);
  }

  .status-badge.running {
    background: rgba(0, 240, 255, 0.15);
    color: var(--ff-primary);
    border: 1px solid var(--ff-primary);
  }

  .status-badge.completed {
    background: var(--ff-success-bg);
    color: var(--ff-success);
    border: 1px solid var(--ff-success);
  }

  .status-badge.cancelled {
    background: var(--ff-warning-bg);
    color: var(--ff-warning);
    border: 1px solid var(--ff-warning);
  }

  .status-badge.failed {
    background: var(--ff-danger-bg);
    color: var(--ff-danger);
    border: 1px solid var(--ff-danger);
  }

  .dl-btn, .remove-job-btn {
    width: 24px;
    height: 24px;
    border-radius: 3px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .dl-btn:hover {
    background: var(--ff-surface-card);
  }

  .remove-job-btn:hover {
    background: var(--ff-surface-card);
  }

  @keyframes shimmer {
    0% { background-position: 200% 0; }
    100% { background-position: -200% 0; }
  }

  @keyframes slideDown {
    from { opacity: 0; transform: translateY(-8px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>
