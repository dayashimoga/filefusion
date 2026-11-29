<!--
  @file SettingsStudio.svelte
  Platform settings, theme customizer, OPFS storage manager, and Stage 10 REST API offload (`FR-CLD-001`, `PLAT-WEB`).
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { theme } from '../../theme/theme.svelte';
  import { browserStorage, type StorageQuotaInfo } from '../../storage/opfs_storage';
  import { offloadClient } from '../../api/offload_client.svelte';

  let quotaInfo = $state<StorageQuotaInfo>({
    usageBytes: 0,
    quotaBytes: 2 * 1024 * 1024 * 1024,
    usagePercent: 0,
    isOpfsSupported: false
  });

  let purgedCount = $state<number | null>(null);
  let isClearing = $state(false);

  async function refreshQuota() {
    quotaInfo = await browserStorage.getQuota();
  }

  async function handleClearStorage() {
    isClearing = true;
    try {
      purgedCount = await browserStorage.clearTempFiles();
      await refreshQuota();
      setTimeout(() => {
        purgedCount = null;
      }, 3500);
    } finally {
      isClearing = false;
    }
  }

  function formatBytes(bytes: number): string {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return `${(bytes / Math.pow(k, i)).toFixed(1)} ${sizes[i]}`;
  }

  onMount(() => {
    refreshQuota();
  });
</script>

<div class="settings-studio" role="region" aria-label="Application Settings and Configuration">
  <header class="settings-header">
    <div class="title-col">
      <span class="settings-badge">PLAT-WEB PREFERENCES</span>
      <h2>System & Storage Settings</h2>
      <p>Configure theme appearance, browser storage budgets, and optional cloud offloading</p>
    </div>
  </header>

  <div class="settings-grid">
    <!-- Theme Appearance Card -->
    <section class="settings-card" aria-labelledby="theme-heading">
      <div class="card-title-row">
        <h3 id="theme-heading">Theme & Visual Experience</h3>
        <span class="badge-info">WCAG 2.1 AA</span>
      </div>
      <p class="card-desc">Select between futuristic cyber dark and high-contrast daylight styling.</p>

      <div class="theme-button-group" role="group" aria-label="Theme mode selector">
        <button
          type="button"
          class="theme-btn"
          class:active={theme.mode === 'dark'}
          onclick={() => theme.setTheme('dark')}
          aria-pressed={theme.mode === 'dark'}
        >
          🌙 Futuristic Dark (Default)
        </button>
        <button
          type="button"
          class="theme-btn"
          class:active={theme.mode === 'light'}
          onclick={() => theme.setTheme('light')}
          aria-pressed={theme.mode === 'light'}
        >
          ☀️ Crisp Light
        </button>
      </div>
    </section>

    <!-- Browser Tab Storage & Memory Card -->
    <section class="settings-card" aria-labelledby="storage-heading">
      <div class="card-title-row">
        <h3 id="storage-heading">Browser Storage & Memory Budget</h3>
        <span class="badge-tech">{quotaInfo.isOpfsSupported ? 'OPFS Native' : 'IndexedDB Fallback'}</span>
      </div>
      <p class="card-desc">
        Under <code>PLAT-WEB</code>, FileFusion enforces a strict <strong>2 GB tab memory ceiling</strong>.
        Large multi-gigabyte files are staged in the Origin Private File System without filling RAM.
      </p>

      <div class="quota-meter-block">
        <div class="meter-labels">
          <span>Staged Usage: <strong>{formatBytes(quotaInfo.usageBytes)}</strong></span>
          <span>Max Available: <strong>{formatBytes(quotaInfo.quotaBytes)}</strong> ({quotaInfo.usagePercent}%)</span>
        </div>
        <div class="quota-track" role="progressbar" aria-valuenow={quotaInfo.usagePercent} aria-valuemin={0} aria-valuemax={100}>
          <div class="quota-fill" style="width: {quotaInfo.usagePercent}%"></div>
        </div>
      </div>

      <div class="card-actions-row">
        <button type="button" class="btn-subtle" onclick={refreshQuota}>
          ↻ Refresh Storage Status
        </button>
        <button
          type="button"
          class="btn-secondary"
          onclick={handleClearStorage}
          disabled={isClearing}
        >
          {isClearing ? 'Purging...' : 'Purge Staged Temp Files'}
        </button>
      </div>

      {#if purgedCount !== null}
        <div class="alert-success" role="status">
          ✓ Successfully evicted {purgedCount} temporary staged buffer(s).
        </div>
      {/if}
    </section>

    <!-- Cloud Offload & Sync Card (FR-CLD-001) -->
    <section class="settings-card full-width" aria-labelledby="offload-heading">
      <div class="card-title-row">
        <h3 id="offload-heading">Optional Stage 10 Cloud Offload & Sync (FR-CLD-001)</h3>
        <span class="badge-privacy">Offline-First Default</span>
      </div>
      <p class="card-desc">
        FileFusion executes 100% locally and offline by default. You can optionally connect a self-hosted
        FileFusion REST API or Cloudflare Worker instance for multi-threaded server transcoding.
      </p>

      <div class="offload-controls">
        <label class="toggle-row">
          <input
            type="checkbox"
            checked={offloadClient.config.enabled}
            onchange={(e) => offloadClient.updateConfig({ enabled: (e.target as HTMLInputElement).checked })}
          />
          <span class="toggle-label">
            <strong>Enable Remote API Offload</strong> (Leave disabled for 100% in-browser WASM processing)
          </span>
        </label>

        {#if offloadClient.config.enabled}
          <div class="offload-fields">
            <div class="field-group">
              <label for="offload-endpoint">API Server Endpoint URL:</label>
              <input
                id="offload-endpoint"
                type="url"
                class="text-input"
                value={offloadClient.config.endpointUrl}
                onchange={(e) => offloadClient.updateConfig({ endpointUrl: (e.target as HTMLInputElement).value })}
                placeholder="http://localhost:8080/api/v1"
              />
            </div>

            <div class="field-group">
              <label for="offload-key">Bearer API Key (Optional):</label>
              <input
                id="offload-key"
                type="password"
                class="text-input"
                value={offloadClient.config.apiKey}
                onchange={(e) => offloadClient.updateConfig({ apiKey: (e.target as HTMLInputElement).value })}
                placeholder="ff_sk_live_..."
              />
            </div>

            <div class="connectivity-row">
              <button
                type="button"
                class="btn-primary"
                onclick={() => offloadClient.checkHealth()}
                disabled={offloadClient.isProbing}
              >
                {offloadClient.isProbing ? 'Testing Connection...' : 'Test Server Connectivity'}
              </button>

              {#if offloadClient.lastHealth}
                {#if offloadClient.lastHealth.reachable}
                  <div class="status-indicator-box success">
                    <span>✓ Connected to FileFusion API ({offloadClient.lastHealth.version || 'v1.0'})</span>
                    <span class="subtext">Round-trip latency: {offloadClient.lastHealth.latencyMs} ms</span>
                  </div>
                {:else}
                  <div class="status-indicator-box error">
                    <span>⚠️ Unreachable: {offloadClient.lastHealth.error}</span>
                    <span class="subtext">Transparently falling back to browser-local WASM execution.</span>
                  </div>
                {/if}
              {/if}
            </div>
          </div>
        {/if}
      </div>
    </section>
  </div>
</div>

<style>
  .settings-studio {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
    padding: 1.5rem;
    max-width: 1000px;
    margin: 0 auto;
    width: 100%;
    box-sizing: border-box;
    color: var(--ff-text, #E0E6ED);
  }

  .settings-header {
    padding: 1.25rem;
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 12px;
  }

  .settings-badge {
    background: rgba(0, 229, 255, 0.12);
    color: var(--ff-primary, #00E5FF);
    font-size: 0.75rem;
    font-weight: 700;
    padding: 0.2rem 0.5rem;
    border-radius: 6px;
    letter-spacing: 0.05em;
  }

  .title-col h2 {
    margin: 0.4rem 0 0.2rem 0;
    font-size: 1.35rem;
    color: var(--ff-text-bright, #FFFFFF);
  }

  .title-col p {
    margin: 0;
    font-size: 0.875rem;
    color: var(--ff-text-muted, #94A3B8);
  }

  .settings-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1.25rem;
  }

  .settings-card {
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 12px;
    padding: 1.25rem;
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
  }

  .settings-card.full-width {
    grid-column: 1 / -1;
  }

  .card-title-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .card-title-row h3 {
    margin: 0;
    font-size: 1.05rem;
    color: var(--ff-text-bright, #FFFFFF);
  }

  .card-desc {
    margin: 0;
    font-size: 0.85rem;
    color: var(--ff-text-muted, #94A3B8);
    line-height: 1.4;
  }

  .badge-info,
  .badge-tech,
  .badge-privacy {
    font-size: 0.7rem;
    font-weight: 700;
    padding: 0.2rem 0.5rem;
    border-radius: 12px;
  }

  .badge-info {
    background: rgba(0, 229, 255, 0.1);
    color: var(--ff-primary, #00E5FF);
    border: 1px solid rgba(0, 229, 255, 0.3);
  }
  .badge-tech {
    background: rgba(124, 77, 255, 0.1);
    color: var(--ff-accent, #7C4DFF);
    border: 1px solid rgba(124, 77, 255, 0.3);
  }
  .badge-privacy {
    background: rgba(0, 230, 118, 0.1);
    color: var(--ff-success, #00E676);
    border: 1px solid rgba(0, 230, 118, 0.3);
  }

  .theme-button-group {
    display: flex;
    gap: 0.75rem;
  }

  .theme-btn {
    flex: 1;
    padding: 0.75rem 1rem;
    background: var(--ff-surface-bg, #0A0E17);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 8px;
    color: var(--ff-text, #E0E6ED);
    cursor: pointer;
    font-size: 0.85rem;
    font-weight: 600;
    transition: all 0.15s ease;
  }

  .theme-btn:hover {
    border-color: var(--ff-primary, #00E5FF);
  }

  .theme-btn.active {
    border-color: var(--ff-primary, #00E5FF);
    background: rgba(0, 229, 255, 0.1);
    color: var(--ff-primary, #00E5FF);
  }

  .quota-meter-block {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .meter-labels {
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
    color: var(--ff-text-muted, #94A3B8);
  }

  .quota-track {
    width: 100%;
    height: 8px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 4px;
    overflow: hidden;
  }

  .quota-fill {
    height: 100%;
    background: var(--ff-accent, #7C4DFF);
    transition: width 0.3s ease;
  }

  .card-actions-row {
    display: flex;
    gap: 0.75rem;
  }

  .btn-subtle,
  .btn-secondary,
  .btn-primary {
    padding: 0.55rem 1rem;
    font-size: 0.85rem;
    font-weight: 600;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .btn-subtle {
    background: transparent;
    color: var(--ff-text-muted, #94A3B8);
    border: 1px solid var(--ff-border, #1E293B);
  }
  .btn-subtle:hover {
    background: var(--ff-surface-hover, #1E293B);
    color: #FFFFFF;
  }

  .btn-secondary {
    background: var(--ff-surface-hover, #1E293B);
    color: var(--ff-text, #E0E6ED);
    border: 1px solid var(--ff-border, #2A3B50);
  }
  .btn-secondary:hover:not(:disabled) {
    border-color: var(--ff-danger, #FF5252);
    color: var(--ff-danger, #FF5252);
  }

  .btn-primary {
    background: var(--ff-primary, #00E5FF);
    color: #0A0E17;
    border: none;
    font-weight: 700;
  }

  .alert-success {
    background: rgba(0, 230, 118, 0.12);
    border: 1px solid var(--ff-success, #00E676);
    color: #80FFB0;
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
    font-size: 0.8rem;
  }

  /* Offload controls */
  .offload-controls {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    cursor: pointer;
  }

  .toggle-label {
    font-size: 0.85rem;
    color: var(--ff-text, #E0E6ED);
  }

  .offload-fields {
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    padding: 1rem;
    background: var(--ff-surface-bg, #0A0E17);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 8px;
  }

  .field-group {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .field-group label {
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--ff-text-muted, #94A3B8);
  }

  .text-input {
    background: var(--ff-surface, #111927);
    border: 1px solid var(--ff-border, #1E293B);
    border-radius: 6px;
    padding: 0.55rem 0.75rem;
    color: var(--ff-text-bright, #FFFFFF);
    font-size: 0.85rem;
  }
  .text-input:focus {
    outline: none;
    border-color: var(--ff-primary, #00E5FF);
  }

  .connectivity-row {
    display: flex;
    align-items: center;
    gap: 1rem;
    flex-wrap: wrap;
    margin-top: 0.5rem;
  }

  .status-indicator-box {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
    font-size: 0.8rem;
  }
  .status-indicator-box.success {
    background: rgba(0, 230, 118, 0.12);
    border: 1px solid var(--ff-success, #00E676);
    color: #80FFB0;
  }
  .status-indicator-box.error {
    background: rgba(255, 214, 0, 0.12);
    border: 1px solid var(--ff-warning, #FFD600);
    color: #FFE680;
  }

  .subtext {
    font-size: 0.75rem;
    opacity: 0.85;
  }
</style>
