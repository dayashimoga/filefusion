<script lang="ts">
  import { WORKSPACES, type WorkspaceGroup } from '$lib/navigation/studios';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';
  import StudioIcon from '$lib/components/icons/StudioIcon.svelte';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  const activeJobsBadge = $derived(batchQueue.runningCount + batchQueue.queuedCount);

  function isWorkspaceActive(ws: WorkspaceGroup): boolean {
    if (ws.id === 'preview') return navigation.isPreviewActive;
    if (navigation.isPreviewActive) return false;
    return ws.members.includes(navigation.activeStudioId);
  }

  function selectWorkspace(ws: WorkspaceGroup) {
    if (ws.id === 'preview') {
      navigation.openPreview();
    } else {
      navigation.selectStudio(ws.defaultStudio);
    }
  }
</script>

<!-- Backdrop overlay for mobile drawer -->
{#if navigation.isMobileDrawerOpen}
  <button
    type="button"
    class="mobile-backdrop"
    aria-label="Close navigation menu"
    onclick={() => navigation.toggleMobileDrawer()}
  ></button>
{/if}

<aside
  class="studio-rail"
  class:collapsed={navigation.isRailCollapsed}
  class:mobile-open={navigation.isMobileDrawerOpen}
  aria-label="Workspace navigation"
>
  <!-- Header / Brand -->
  <div class="rail-header">
    <div class="brand-container">
      <div class="brand-logo" aria-hidden="true">
        <UiIcon name="sparkles" size={20} color="var(--ff-primary)" />
      </div>
      {#if !navigation.isRailCollapsed}
        <div class="brand-text">
          <span class="brand-title">FileFusion</span>
          <span class="brand-tag">v1.2.0</span>
        </div>
      {/if}
    </div>
    <button
      type="button"
      class="collapse-btn"
      aria-label={navigation.isRailCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
      onclick={() => navigation.toggleRailCollapsed()}
    >
      <UiIcon
        name={navigation.isRailCollapsed ? 'chevron-right' : 'chevron-left'}
        size={16}
        color="var(--ff-text-muted)"
      />
    </button>
  </div>

  <!-- 7 Core Workspaces -->
  <nav class="rail-nav">
    {#if !navigation.isRailCollapsed}
      <div class="group-label">Workspaces</div>
    {/if}
    {#each WORKSPACES as ws (ws.id)}
      {@const active = isWorkspaceActive(ws)}
      <button
        type="button"
        class="nav-item"
        class:active
        aria-current={active ? 'page' : undefined}
        title={ws.description}
        onclick={() => selectWorkspace(ws)}
      >
        <div class="item-icon">
          {#if ws.id === 'preview'}
            <UiIcon name="file" size={18} color={active ? 'var(--ff-primary)' : 'currentColor'} />
          {:else}
            <StudioIcon
              id={ws.defaultStudio}
              size={18}
              color={active ? 'var(--ff-primary)' : 'currentColor'}
            />
          {/if}
        </div>
        {#if !navigation.isRailCollapsed}
          <span class="item-title">{ws.label}</span>
          {#if ws.id === 'activity' && activeJobsBadge > 0}
            <span class="rail-badge" aria-label={`${activeJobsBadge} active jobs`}>{activeJobsBadge}</span>
          {/if}
        {:else if ws.id === 'activity' && activeJobsBadge > 0}
          <span class="rail-badge dot" aria-label={`${activeJobsBadge} active jobs`}>{activeJobsBadge}</span>
        {/if}
      </button>
    {/each}
  </nav>

  <!-- Footer: Offline Core Status + Pinned Settings Gear -->
  <div class="rail-footer">
    <div class="offline-pill" title="Tier 1 Rust engine executing locally in browser">
      <span class="status-dot" aria-hidden="true"></span>
      {#if !navigation.isRailCollapsed}
        <span class="offline-text">100% Offline Core</span>
      {/if}
      <button
        type="button"
        class="settings-gear"
        class:active={!navigation.isPreviewActive && navigation.activeStudioId === 'settings'}
        aria-label="Settings"
        title="Settings"
        onclick={() => navigation.selectStudio('settings')}
      >
        <StudioIcon
          id="settings"
          size={16}
          color={navigation.activeStudioId === 'settings' ? 'var(--ff-primary)' : 'var(--ff-text-muted)'}
        />
      </button>
    </div>
  </div>
</aside>

<style>
  .mobile-backdrop {
    display: none;
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(4px);
    z-index: 40;
  }

  .studio-rail {
    position: fixed;
    top: 0;
    bottom: 0;
    left: 0;
    width: 240px;
    background-color: var(--ff-surface);
    border-right: 1px solid var(--ff-border);
    display: flex;
    flex-direction: column;
    z-index: 50;
    transition: width var(--ff-transition-speed) var(--ff-ease),
                transform var(--ff-transition-speed) var(--ff-ease);
  }

  .studio-rail.collapsed {
    width: 72px;
  }

  .rail-header {
    height: 64px;
    padding: 0 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--ff-border);
  }

  .brand-container {
    display: flex;
    align-items: center;
    gap: 12px;
    overflow: hidden;
  }

  .brand-logo {
    width: 34px;
    height: 34px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .brand-text {
    display: flex;
    flex-direction: column;
    white-space: nowrap;
  }

  .brand-title {
    font-weight: 700;
    font-size: 0.96rem;
    color: var(--ff-text-primary);
    letter-spacing: -0.02em;
  }

  .brand-tag {
    font-size: 0.65rem;
    color: var(--ff-primary);
    font-family: var(--ff-font-mono);
  }

  .collapse-btn {
    width: 28px;
    height: 28px;
    border-radius: var(--ff-radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    cursor: pointer;
  }

  .collapse-btn:hover {
    background-color: var(--ff-surface-card);
  }

  .rail-nav {
    flex: 1;
    overflow-y: auto;
    padding: 12px 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .group-label {
    font-size: 0.66rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--ff-text-muted);
    padding: 4px 10px 6px;
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border-radius: var(--ff-radius-md);
    color: var(--ff-text-secondary);
    font-size: 0.875rem;
    font-weight: 500;
    text-align: left;
    background: transparent;
    border: 1px solid transparent;
    cursor: pointer;
    transition: all var(--ff-transition-speed) var(--ff-ease);
    width: 100%;
  }

  .rail-badge {
    margin-left: auto;
    min-width: 20px;
    height: 18px;
    padding: 0 6px;
    border-radius: 999px;
    background: var(--ff-primary);
    color: #020617;
    font-size: 0.6875rem;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .rail-badge.dot {
    position: absolute;
    top: 4px;
    right: 6px;
    margin-left: 0;
    min-width: 16px;
    height: 16px;
    padding: 0 4px;
    font-size: 0.625rem;
  }

  .nav-item:hover {
    background-color: var(--ff-surface-card);
    color: var(--ff-text-primary);
  }

  .nav-item.active {
    background-color: var(--ff-surface-card);
    color: var(--ff-primary);
    border-color: color-mix(in srgb, var(--ff-primary) 40%, transparent);
    box-shadow: inset 3px 0 0 var(--ff-primary), 0 0 12px var(--ff-primary-glow);
  }

  .item-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    flex-shrink: 0;
  }

  .item-title {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .rail-footer {
    padding: 10px 12px;
    border-top: 1px solid var(--ff-border);
  }

  .offline-pill {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.72rem;
    color: var(--ff-text-secondary);
    white-space: nowrap;
  }

  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ff-success);
    flex-shrink: 0;
  }

  .offline-text {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .settings-gear {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: var(--ff-radius-sm);
    background: transparent;
    border: none;
    cursor: pointer;
    flex-shrink: 0;
  }

  .settings-gear:hover,
  .settings-gear.active {
    background: var(--ff-surface-elevated);
  }

  @media (max-width: 768px) {
    .studio-rail {
      transform: translateX(-100%);
      width: 260px !important;
    }

    .studio-rail.mobile-open {
      transform: translateX(0);
    }

    .mobile-backdrop {
      display: block;
    }
  }
</style>
