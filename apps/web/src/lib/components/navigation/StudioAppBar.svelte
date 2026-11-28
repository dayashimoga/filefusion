<script lang="ts">
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { theme } from '$lib/theme/theme.svelte';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  let isMac = $state(false);

  $effect(() => {
    if (typeof navigator !== 'undefined') {
      isMac = /macintosh|mac os x/i.test(navigator.userAgent);
    }
  });
</script>

<header class="app-bar" class:rail-collapsed={navigation.isRailCollapsed}>
  <!-- Left: Mobile Menu Toggle & Studio Title -->
  <div class="left-section">
    <button
      type="button"
      class="mobile-menu-btn"
      aria-label="Toggle navigation drawer"
      onclick={() => navigation.toggleMobileDrawer()}
    >
      <UiIcon name="menu" size={20} color="var(--ff-text-primary)" />
    </button>

    <div class="studio-info">
      <h1 class="studio-title">{navigation.activeStudio.title}</h1>
      <p class="studio-desc">{navigation.activeStudio.description}</p>
    </div>
  </div>

  <!-- Right: Search Pill, Offline Badge, Theme Toggle -->
  <div class="right-section">
    <!-- Global Command Palette Search Pill -->
    <button
      type="button"
      class="search-trigger"
      aria-label="Open Command Palette (Ctrl+K or ⌘K)"
      onclick={() => navigation.openCommandPalette()}
    >
      <UiIcon name="search" size={16} color="var(--ff-text-muted)" />
      <span class="search-text">Search commands, studios...</span>
      <kbd class="shortcut-chip">{isMac ? '⌘K' : 'Ctrl+K'}</kbd>
    </button>

    <!-- WASM / Offline Status Pill -->
    <div class="status-indicator" title="Pure-Rust Tier 1 WASM engine initialized and offline">
      <span class="status-dot"></span>
      <span class="status-label">Local Core</span>
    </div>

    <!-- Theme Mode Toggle Button -->
    <button
      type="button"
      class="icon-action-btn"
      aria-label={theme.mode === 'dark' ? 'Switch to Light mode' : 'Switch to Dark mode'}
      title={theme.mode === 'dark' ? 'Switch to Light mode' : 'Switch to Dark mode'}
      onclick={() => theme.toggleTheme()}
    >
      <UiIcon
        name={theme.mode === 'dark' ? 'sun' : 'moon'}
        size={18}
        color={theme.mode === 'dark' ? '#F59E0B' : 'var(--ff-primary)'}
      />
    </button>
  </div>
</header>

<style>
  .app-bar {
    position: fixed;
    top: 0;
    right: 0;
    left: 240px;
    height: 64px;
    background-color: var(--ff-surface);
    border-bottom: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 24px;
    z-index: 30;
    transition: left var(--ff-transition-speed) var(--ff-ease);
  }

  .app-bar.rail-collapsed {
    left: 72px;
  }

  .left-section {
    display: flex;
    align-items: center;
    gap: 16px;
    min-width: 0;
  }

  .mobile-menu-btn {
    display: none;
    width: 36px;
    height: 36px;
    border-radius: var(--ff-radius-sm);
    align-items: center;
    justify-content: center;
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
  }

  .studio-info {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .studio-title {
    font-size: 1.125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    letter-spacing: -0.01em;
    margin: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .studio-desc {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
    margin: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .right-section {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-shrink: 0;
  }

  .search-trigger {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 12px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-muted);
    font-size: 0.8125rem;
    transition: border-color var(--ff-transition-speed),
                box-shadow var(--ff-transition-speed);
  }

  .search-trigger:hover {
    border-color: var(--ff-primary);
    box-shadow: 0 0 10px var(--ff-primary-glow);
    color: var(--ff-text-secondary);
  }

  .search-text {
    display: inline;
  }

  .shortcut-chip {
    padding: 2px 6px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    font-size: 0.6875rem;
    font-family: var(--ff-font-mono);
    color: var(--ff-text-secondary);
    font-weight: 600;
  }

  .status-indicator {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--ff-success);
    box-shadow: 0 0 8px var(--ff-success);
  }

  .icon-action-btn {
    width: 36px;
    height: 36px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background-color var(--ff-transition-speed),
                border-color var(--ff-transition-speed);
  }

  .icon-action-btn:hover {
    background-color: var(--ff-surface-hover);
    border-color: var(--ff-border-highlight);
  }

  @media (max-width: 768px) {
    .app-bar {
      left: 0 !important;
      padding: 0 16px;
    }

    .mobile-menu-btn {
      display: flex;
    }

    .studio-desc {
      display: none;
    }

    .search-text {
      display: none;
    }
  }
</style>
