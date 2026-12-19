<!--
  @file GlobalIntakeDock.svelte
  Persistent 36px Global Workspace Intake Dock (`18.1.1`) providing instant access
  to active workspace context, quick Preview, Command Palette, and Activity queue.
-->
<script lang="ts">
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { getWorkspaceForStudio } from '$lib/navigation/studios';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';

  const activeWs = $derived(getWorkspaceForStudio(navigation.activeStudioId));
</script>

<div class="intake-dock" role="region" aria-label="Global workspace intake dock">
  <div class="dock-left">
    <span class="dock-dot" aria-hidden="true"></span>
    <span class="dock-ws">{navigation.isPreviewActive ? 'Preview' : activeWs.label}</span>
    <span class="dock-sep">/</span>
    <span class="dock-studio">{navigation.isPreviewActive ? 'Offline Reader' : navigation.activeStudio.shortName}</span>
  </div>
  <div class="dock-right">
    <button type="button" class="dock-pill" onclick={() => navigation.openPreview()}>
      Preview
    </button>
    <button type="button" class="dock-pill" onclick={() => navigation.selectStudio('history')}>
      Queue ({batchQueue.queuedCount + batchQueue.runningCount})
    </button>
    <button type="button" class="dock-pill" onclick={() => navigation.openCommandPalette()}>
      Ctrl+K
    </button>
  </div>
</div>

<style>
  .intake-dock {
    position: fixed;
    top: 64px;
    left: 240px;
    right: 0;
    height: 36px;
    padding: 0 20px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    background: color-mix(in srgb, var(--ff-surface) 88%, transparent);
    backdrop-filter: blur(10px);
    border-bottom: 1px solid var(--ff-border);
    z-index: 30;
    transition: left var(--ff-transition-speed) var(--ff-ease);
  }

  :global(.app-viewport.rail-collapsed) .intake-dock {
    left: 72px;
  }

  .dock-left,
  .dock-right {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .dock-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--ff-primary);
  }

  .dock-ws {
    font-size: 0.74rem;
    font-weight: 700;
    color: var(--ff-text-primary);
    white-space: nowrap;
  }

  .dock-sep {
    font-size: 0.72rem;
    color: var(--ff-text-muted);
  }

  .dock-studio {
    font-size: 0.72rem;
    color: var(--ff-text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .dock-pill {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-secondary);
    border-radius: var(--ff-radius-full);
    padding: 2px 10px;
    font-size: 0.7rem;
    font-weight: 600;
    cursor: pointer;
    white-space: nowrap;
  }

  .dock-pill:hover {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
  }

  @media (max-width: 768px) {
    .intake-dock {
      left: 0 !important;
      padding: 0 12px;
    }
  }
</style>
