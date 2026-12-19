<!--
  @file CompletionActionCard.svelte
  1-click Completion Card (`18.2.2`) offering "Open in Preview", optional Download,
  and byte-reduction telemetry with Precision Command-Deck specular border depth.
-->
<script lang="ts">
  import { formatBytes } from '$lib/wasm/inspection';
  import { navigation } from '$lib/navigation/navigation.svelte';

  interface Props {
    title: string;
    fileName: string;
    bytesIn?: number;
    bytesOut?: number;
    detail?: string;
    onPreview?: () => void;
    onDownload?: () => void;
  }

  let { title, fileName, bytesIn, bytesOut, detail, onPreview, onDownload }: Props = $props();

  const savingsPct = $derived.by(() => {
    if (!bytesIn || bytesOut === undefined || bytesIn <= 0) return null;
    return Math.round(((bytesIn - bytesOut) / bytesIn) * 100);
  });
</script>

<div class="completion-card" role="status">
  <div class="comp-head">
    <span class="comp-dot" aria-hidden="true"></span>
    <strong>{title}</strong>
    {#if savingsPct !== null}
      <span class={`delta-pill ${savingsPct >= 0 ? 'good' : 'warn'}`}>
        {savingsPct >= 0 ? `-${savingsPct}%` : `+${Math.abs(savingsPct)}%`}
      </span>
    {/if}
  </div>
  <p class="comp-file">
    {fileName}
    {#if bytesOut !== undefined}
      &bull; {formatBytes(bytesOut)}
    {/if}
  </p>
  {#if detail}
    <p class="comp-detail">{detail}</p>
  {/if}
  <div class="comp-actions">
    <button
      type="button"
      class="btn-primary"
      onclick={() => (onPreview ? onPreview() : navigation.openPreview())}
    >
      Open in Preview
    </button>
    {#if onDownload}
      <button type="button" class="btn-secondary" onclick={onDownload}>
        Download Output
      </button>
    {/if}
    <button type="button" class="btn-secondary" onclick={() => navigation.selectStudio('history')}>
      View in Activity
    </button>
  </div>
</div>

<style>
  .completion-card {
    background: var(--ff-surface-card);
    border: 1px solid color-mix(in srgb, var(--ff-success) 55%, var(--ff-border));
    border-radius: var(--ff-radius-md);
    box-shadow: var(--ff-specular-top), var(--ff-shadow-sm);
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .comp-head {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.86rem;
    color: var(--ff-text-primary);
  }

  .comp-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--ff-success);
  }

  .delta-pill {
    margin-left: auto;
    padding: 1px 8px;
    border-radius: var(--ff-radius-full);
    font-size: 0.7rem;
    font-weight: 700;
  }

  .delta-pill.good {
    color: var(--ff-success);
    background: var(--ff-success-bg);
  }

  .delta-pill.warn {
    color: var(--ff-warning);
    background: var(--ff-warning-bg);
  }

  .comp-file,
  .comp-detail {
    margin: 0;
    font-size: 0.76rem;
    color: var(--ff-text-secondary);
  }

  .comp-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
  }

  .btn-primary,
  .btn-secondary {
    padding: 6px 12px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.76rem;
    font-weight: 600;
    cursor: pointer;
  }

  .btn-primary {
    border: none;
    background: var(--ff-primary);
    color: #020617;
  }

  .btn-secondary {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
  }
</style>
