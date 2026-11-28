<script lang="ts">
  import { STUDIOS, type StudioId } from '$lib/navigation/studios';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import StudioIcon from '$lib/components/icons/StudioIcon.svelte';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  const coreStudios = STUDIOS.filter((s) => s.category === 'core');
  const transformStudios = STUDIOS.filter((s) => s.category === 'transform');
  const mediaStudios = STUDIOS.filter((s) => s.category === 'media');
  const systemStudios = STUDIOS.filter((s) => s.category === 'system');

  function handleSelect(id: StudioId) {
    navigation.selectStudio(id);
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
  aria-label="Studio navigation"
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
          <span class="brand-tag">v0.1.0 WASM</span>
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

  <!-- Studios Navigation Groups -->
  <nav class="rail-nav">
    <!-- Group: Core -->
    <div class="studio-group">
      {#if !navigation.isRailCollapsed}
        <div class="group-label">Core &amp; Workspace</div>
      {/if}
      {#each coreStudios as studio}
        <button
          type="button"
          class="nav-item"
          class:active={navigation.activeStudioId === studio.id}
          aria-current={navigation.activeStudioId === studio.id ? 'page' : undefined}
          title={navigation.isRailCollapsed ? studio.title : undefined}
          onclick={() => handleSelect(studio.id)}
        >
          <div class="item-icon">
            <StudioIcon
              id={studio.id}
              size={18}
              color={navigation.activeStudioId === studio.id ? 'var(--ff-primary)' : 'currentColor'}
            />
          </div>
          {#if !navigation.isRailCollapsed}
            <span class="item-title">{studio.shortName}</span>
          {/if}
        </button>
      {/each}
    </div>

    <!-- Group: Transformation -->
    <div class="studio-group">
      {#if !navigation.isRailCollapsed}
        <div class="group-label">Transform &amp; Optimize</div>
      {/if}
      {#each transformStudios as studio}
        <button
          type="button"
          class="nav-item"
          class:active={navigation.activeStudioId === studio.id}
          aria-current={navigation.activeStudioId === studio.id ? 'page' : undefined}
          title={navigation.isRailCollapsed ? studio.title : undefined}
          onclick={() => handleSelect(studio.id)}
        >
          <div class="item-icon">
            <StudioIcon
              id={studio.id}
              size={18}
              color={navigation.activeStudioId === studio.id ? 'var(--ff-primary)' : 'currentColor'}
            />
          </div>
          {#if !navigation.isRailCollapsed}
            <span class="item-title">{studio.shortName}</span>
          {/if}
        </button>
      {/each}
    </div>

    <!-- Group: Media -->
    <div class="studio-group">
      {#if !navigation.isRailCollapsed}
        <div class="group-label">Media &amp; Streaming</div>
      {/if}
      {#each mediaStudios as studio}
        <button
          type="button"
          class="nav-item"
          class:active={navigation.activeStudioId === studio.id}
          aria-current={navigation.activeStudioId === studio.id ? 'page' : undefined}
          title={navigation.isRailCollapsed ? studio.title : undefined}
          onclick={() => handleSelect(studio.id)}
        >
          <div class="item-icon">
            <StudioIcon
              id={studio.id}
              size={18}
              color={navigation.activeStudioId === studio.id ? 'var(--ff-primary)' : 'currentColor'}
            />
          </div>
          {#if !navigation.isRailCollapsed}
            <span class="item-title">{studio.shortName}</span>
          {/if}
        </button>
      {/each}
    </div>

    <!-- Group: System -->
    <div class="studio-group">
      {#if !navigation.isRailCollapsed}
        <div class="group-label">System</div>
      {/if}
      {#each systemStudios as studio}
        <button
          type="button"
          class="nav-item"
          class:active={navigation.activeStudioId === studio.id}
          aria-current={navigation.activeStudioId === studio.id ? 'page' : undefined}
          title={navigation.isRailCollapsed ? studio.title : undefined}
          onclick={() => handleSelect(studio.id)}
        >
          <div class="item-icon">
            <StudioIcon
              id={studio.id}
              size={18}
              color={navigation.activeStudioId === studio.id ? 'var(--ff-primary)' : 'currentColor'}
            />
          </div>
          {#if !navigation.isRailCollapsed}
            <span class="item-title">{studio.shortName}</span>
          {/if}
        </button>
      {/each}
    </div>
  </nav>

  <!-- Footer / Local WASM engine status -->
  <div class="rail-footer">
    <div class="offline-pill" title="Tier 1 Rust engine executing in WebAssembly inside browser">
      <UiIcon name="shield" size={14} color="var(--ff-success)" />
      {#if !navigation.isRailCollapsed}
        <span class="offline-text">100% Offline WASM</span>
      {/if}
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
    width: 36px;
    height: 36px;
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
    font-size: 1rem;
    color: var(--ff-text-primary);
    letter-spacing: -0.02em;
  }

  .brand-tag {
    font-size: 0.6875rem;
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
    transition: background-color var(--ff-transition-speed);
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
    gap: 16px;
  }

  .studio-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .group-label {
    font-size: 0.6875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--ff-text-muted);
    padding: 4px 10px;
    margin-bottom: 2px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    border-radius: var(--ff-radius-md);
    color: var(--ff-text-secondary);
    font-size: 0.875rem;
    font-weight: 500;
    text-align: left;
    transition: all var(--ff-transition-speed) var(--ff-ease);
    width: 100%;
  }

  .nav-item:hover {
    background-color: var(--ff-surface-card);
    color: var(--ff-text-primary);
  }

  .nav-item.active {
    background-color: var(--ff-surface-card);
    color: var(--ff-primary);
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
    padding: 12px 16px;
    border-top: 1px solid var(--ff-border);
  }

  .offline-pill {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
    white-space: nowrap;
    overflow: hidden;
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
