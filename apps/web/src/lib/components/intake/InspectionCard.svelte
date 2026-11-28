<script lang="ts">
  import type { WasmInspectionReport } from '@filefusion/wasm';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import StudioIcon from '$lib/components/icons/StudioIcon.svelte';

  interface Props {
    fileName: string;
    report: WasmInspectionReport;
    onDismiss?: () => void;
  }

  let { fileName, report, onDismiss }: Props = $props();

  let entropyPercent = $derived(Math.min(100, Math.round((report.entropy / 8.0) * 100)));

  let entropyInterpretation = $derived(() => {
    if (report.entropy >= 7.2) {
      return 'High density (Encrypted, highly compressed, or random)';
    } else if (report.entropy >= 5.0) {
      return 'Typical density (Standard media or structured binary)';
    } else {
      return 'Low density (Plain text, sparse data, or uncompressed)';
    }
  });

  let entropyColor = $derived(() => {
    if (report.entropy >= 7.2) return 'var(--ff-secondary)';
    if (report.entropy >= 5.0) return 'var(--ff-primary)';
    return 'var(--ff-success)';
  });
</script>

<div class="inspection-card" class:spoofed={report.isSpoofed}>
  <!-- Card Header -->
  <div class="card-header">
    <div class="file-summary">
      <div class="file-icon" aria-hidden="true">
        <UiIcon name="file" size={20} color="var(--ff-primary)" />
      </div>
      <div class="file-names">
        <div class="file-name" title={fileName}>{fileName}</div>
        <div class="file-meta">
          <span class="file-size">{formatBytes(report.sizeBytes)}</span>
          <span class="meta-dot">&bull;</span>
          <span class="file-mime">{report.mimeType}</span>
          <span class="meta-dot">&bull;</span>
          <span class="format-badge">{report.format.toUpperCase()}</span>
        </div>
      </div>
    </div>
    {#if onDismiss}
      <button
        type="button"
        class="dismiss-btn"
        aria-label="Dismiss file inspection"
        onclick={onDismiss}
      >
        <UiIcon name="x" size={16} color="var(--ff-text-muted)" />
      </button>
    {/if}
  </div>

  <!-- Security Alert Banner if Spoofed -->
  {#if report.isSpoofed}
    <div class="spoof-banner" role="alert">
      <UiIcon name="alert" size={18} color="var(--ff-danger)" />
      <div class="spoof-text">
        <strong class="spoof-title">Extension Mismatch Alert</strong>
        <p class="spoof-detail">{report.spoofReason ?? 'Header bytes do not match declared file extension.'}</p>
      </div>
    </div>
  {/if}

  <!-- Inspection Metrics Grid -->
  <div class="metrics-grid">
    <!-- Magic Bytes -->
    <div class="metric-block">
      <span class="metric-label">Detected Magic Bytes</span>
      <div class="hex-box">
        <code>{report.magicBytesHex || 'None (Plain text or empty)'}</code>
      </div>
    </div>

    <!-- Shannon Entropy Meter -->
    <div class="metric-block">
      <div class="metric-header-row">
        <span class="metric-label">Shannon Entropy</span>
        <span class="metric-value" style="color: {entropyColor()}">
          {report.entropy.toFixed(3)} / 8.000
        </span>
      </div>
      <div class="entropy-track" role="progressbar" aria-valuenow={report.entropy} aria-valuemin={0} aria-valuemax={8}>
        <div
          class="entropy-bar"
          style="width: {entropyPercent}%; background-color: {entropyColor()};"
        ></div>
      </div>
      <span class="metric-hint">{entropyInterpretation()}</span>
    </div>
  </div>

  <!-- Contextual Action Buttons -->
  <div class="actions-section">
    <span class="actions-label">Recommended Next Action:</span>
    <div class="actions-row">
      {#if report.format === 'pdf'}
        <button
          type="button"
          class="action-btn primary"
          onclick={() => navigation.selectStudio('pdf')}
        >
          <StudioIcon id="pdf" size={16} />
          <span>Open PDF Studio</span>
        </button>
      {:else if ['png', 'jpeg', 'riff'].includes(report.format)}
        <button
          type="button"
          class="action-btn primary"
          onclick={() => navigation.selectStudio('image')}
        >
          <StudioIcon id="image" size={16} />
          <span>Optimize in Image Studio</span>
        </button>
      {:else if report.format === 'zip'}
        <button
          type="button"
          class="action-btn primary"
          onclick={() => navigation.selectStudio('archive')}
        >
          <StudioIcon id="archive" size={16} />
          <span>Inspect Archive</span>
        </button>
      {/if}

      <!-- Universal Quick Studio Actions -->
      <button
        type="button"
        class="action-btn"
        onclick={() => navigation.selectStudio('compress')}
      >
        <StudioIcon id="compress" size={16} />
        <span>Compress</span>
      </button>

      <button
        type="button"
        class="action-btn"
        onclick={() => navigation.selectStudio('convert')}
      >
        <StudioIcon id="convert" size={16} />
        <span>Convert</span>
      </button>

      <button
        type="button"
        class="action-btn"
        onclick={() => navigation.selectStudio('intelligence')}
      >
        <StudioIcon id="intelligence" size={16} />
        <span>Deep Hex View</span>
      </button>
    </div>
  </div>
</div>

<style>
  .inspection-card {
    background-color: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    box-shadow: var(--ff-shadow-md);
    transition: border-color var(--ff-transition-speed);
  }

  .inspection-card.spoofed {
    border-color: var(--ff-danger);
    box-shadow: 0 0 15px var(--ff-danger-bg);
  }

  .card-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .file-summary {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .file-icon {
    width: 40px;
    height: 40px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .file-names {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .file-name {
    font-size: 1rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .file-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
  }

  .meta-dot {
    color: var(--ff-text-muted);
  }

  .format-badge {
    padding: 1px 6px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-family: var(--ff-font-mono);
    color: var(--ff-primary);
    font-weight: 600;
  }

  .dismiss-btn {
    width: 32px;
    height: 32px;
    border-radius: var(--ff-radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background-color var(--ff-transition-speed);
  }

  .dismiss-btn:hover {
    background: var(--ff-surface-card);
  }

  .spoof-banner {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 12px 14px;
    background: var(--ff-danger-bg);
    border: 1px solid var(--ff-danger);
    border-radius: var(--ff-radius-md);
  }

  .spoof-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .spoof-title {
    font-size: 0.8125rem;
    color: var(--ff-danger);
    font-weight: 600;
  }

  .spoof-detail {
    font-size: 0.75rem;
    color: var(--ff-text-primary);
    margin: 0;
  }

  .metrics-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
    padding: 14px;
    background: var(--ff-surface-card);
    border-radius: var(--ff-radius-md);
    border: 1px solid var(--ff-border);
  }

  .metric-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .metric-label {
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--ff-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .hex-box {
    padding: 6px 10px;
    background: var(--ff-bg);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-sm);
    font-family: var(--ff-font-mono);
    font-size: 0.75rem;
    color: var(--ff-primary);
    overflow-x: auto;
    white-space: nowrap;
  }

  .metric-header-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .metric-value {
    font-size: 0.8125rem;
    font-weight: 600;
    font-family: var(--ff-font-mono);
  }

  .entropy-track {
    width: 100%;
    height: 8px;
    background: var(--ff-bg);
    border-radius: var(--ff-radius-full);
    overflow: hidden;
    border: 1px solid var(--ff-border);
  }

  .entropy-bar {
    height: 100%;
    transition: width var(--ff-transition-speed) var(--ff-ease);
  }

  .metric-hint {
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .actions-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .actions-label {
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--ff-text-muted);
  }

  .actions-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .action-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 14px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-primary);
    font-size: 0.8125rem;
    font-weight: 500;
    transition: all var(--ff-transition-speed) var(--ff-ease);
  }

  .action-btn:hover {
    background: var(--ff-surface-hover);
    border-color: var(--ff-primary);
    box-shadow: 0 0 10px var(--ff-primary-glow);
  }

  .action-btn.primary {
    background: var(--ff-primary);
    color: #0B0F19;
    border-color: var(--ff-primary);
    font-weight: 600;
  }

  .action-btn.primary:hover {
    box-shadow: 0 0 15px var(--ff-primary);
  }

  @media (max-width: 640px) {
    .metrics-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
