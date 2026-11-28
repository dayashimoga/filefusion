<script lang="ts">
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  export type CompressionProfile = 'lossless_fast' | 'balanced' | 'max_compression' | 'lossless';

  export interface ProgressiveOptions {
    profile: CompressionProfile;
    quality: number;
    workerThreads: number;
    stripMetadata: boolean;
    dryRun: boolean;
    targetFormat?: string;
  }

  interface Props {
    options?: Partial<ProgressiveOptions>;
    formatOptions?: string[];
    onOptionsChange?: (opts: ProgressiveOptions) => void;
  }

  let {
    options = {},
    formatOptions = ['Original', 'WebP', 'AVIF', 'PNG', 'JPEG'],
    onOptionsChange
  }: Props = $props();

  let profile = $state<CompressionProfile>('balanced');
  let quality = $state<number>(80);
  let workerThreads = $state<number>(4);
  let stripMetadata = $state<boolean>(true);
  let dryRun = $state<boolean>(false);
  let targetFormat = $state<string>('Original');
  let isAdvancedOpen = $state<boolean>(false);

  $effect(() => {
    if (options.profile) profile = options.profile;
    if (options.quality !== undefined) quality = options.quality;
    if (options.workerThreads !== undefined) workerThreads = options.workerThreads;
    if (options.stripMetadata !== undefined) stripMetadata = options.stripMetadata;
    if (options.dryRun !== undefined) dryRun = options.dryRun;
    if (options.targetFormat) targetFormat = options.targetFormat;
  });

  const presets: { id: CompressionProfile; label: string; desc: string }[] = [
    { id: 'lossless_fast', label: 'Fast', desc: 'Quickest encoding, lossless priority' },
    { id: 'balanced', label: 'Balanced', desc: 'Recommended ratio and high speed' },
    { id: 'max_compression', label: 'Maximum', desc: 'Deepest byte compression' },
    { id: 'lossless', label: 'Lossless', desc: 'Bit-for-bit fidelity preservation' }
  ];

  function selectProfile(p: CompressionProfile) {
    profile = p;
    if (p === 'lossless' || p === 'lossless_fast') {
      quality = 100;
    } else if (p === 'balanced') {
      quality = 80;
    } else if (p === 'max_compression') {
      quality = 65;
    }
    notify();
  }

  function notify() {
    onOptionsChange?.({
      profile,
      quality,
      workerThreads,
      stripMetadata,
      dryRun,
      targetFormat: targetFormat === 'Original' ? undefined : targetFormat.toLowerCase()
    });
  }

  function toggleAdvanced() {
    isAdvancedOpen = !isAdvancedOpen;
  }
</script>

<div class="progressive-disclosure-card">
  <!-- Section 1: Quick Action Presets -->
  <div class="quick-presets-section">
    <div class="presets-header">
      <span class="section-label">Optimization Profile</span>
      <span class="active-profile-desc">{presets.find((p) => p.id === profile)?.desc}</span>
    </div>

    <div class="preset-chips" role="radiogroup" aria-label="Compression Preset Selection">
      {#each presets as p}
        <button
          type="button"
          class="preset-chip"
          class:active={profile === p.id}
          role="radio"
          aria-checked={profile === p.id}
          onclick={() => selectProfile(p.id)}
        >
          <span class="preset-name">{p.label}</span>
        </button>
      {/each}
    </div>
  </div>

  <!-- Section 2: Advanced Fine-Tuning Drawer Toggle -->
  <div class="advanced-toggle-bar">
    <button
      type="button"
      class="advanced-toggle-btn"
      aria-expanded={isAdvancedOpen}
      onclick={toggleAdvanced}
    >
      <div class="toggle-btn-content">
        <UiIcon
          name={isAdvancedOpen ? 'chevron-left' : 'chevron-right'}
          size={16}
          color="var(--ff-primary)"
        />
        <span class="toggle-text">Advanced Fine-Tuning &amp; Resource Bounds</span>
      </div>
      <span class="toggle-hint">{isAdvancedOpen ? 'Hide advanced controls' : 'Show sliders, threads, metadata'}</span>
    </button>
  </div>

  <!-- Section 3: Collapsible Advanced Controls -->
  {#if isAdvancedOpen}
    <div class="advanced-drawer" role="region" aria-label="Advanced Controls">
      <!-- Quality Slider -->
      <div class="control-row">
        <div class="control-header">
          <label for="quality-slider" class="control-label">Target Visual Quality</label>
          <span class="control-val">{quality}%</span>
        </div>
        <input
          id="quality-slider"
          type="range"
          min="1"
          max="100"
          bind:value={quality}
          oninput={notify}
          class="ff-slider"
          aria-valuemin={1}
          aria-valuemax={100}
          aria-valuenow={quality}
        />
        <span class="control-subtext">Higher quality preserves fine texture; lower values increase byte savings.</span>
      </div>

      <!-- Concurrency / Thread Stepper -->
      <div class="control-row">
        <div class="control-header">
          <label for="threads-slider" class="control-label">Worker Concurrency Limit</label>
          <span class="control-val">{workerThreads} Threads</span>
        </div>
        <input
          id="threads-slider"
          type="range"
          min="1"
          max="16"
          bind:value={workerThreads}
          oninput={notify}
          class="ff-slider"
        />
        <span class="control-subtext">Bounded Rayon/WebWorker concurrency preventing browser tab lockups.</span>
      </div>

      <!-- Toggles Grid: Metadata Scrub & Dry Run -->
      <div class="toggles-grid">
        <label class="switch-label">
          <input
            type="checkbox"
            bind:checked={stripMetadata}
            onchange={notify}
            class="ff-checkbox"
          />
          <div class="switch-text">
            <span class="switch-title">Strip Metadata &amp; EXIF</span>
            <span class="switch-desc">Removes GPS, device info, and private tags</span>
          </div>
        </label>

        <label class="switch-label">
          <input
            type="checkbox"
            bind:checked={dryRun}
            onchange={notify}
            class="ff-checkbox"
          />
          <div class="switch-text">
            <span class="switch-title">Non-Destructive Dry Run</span>
            <span class="switch-desc">Calculate compression ratio without modifying files</span>
          </div>
        </label>
      </div>

      <!-- Target Format Selector -->
      <div class="control-row format-row">
        <label for="format-select" class="control-label">Target Format Override</label>
        <select
          id="format-select"
          bind:value={targetFormat}
          onchange={notify}
          class="ff-select"
        >
          {#each formatOptions as fmt}
            <option value={fmt}>{fmt}</option>
          {/each}
        </select>
      </div>
    </div>
  {/if}
</div>

<style>
  .progressive-disclosure-card {
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    box-shadow: var(--ff-shadow-sm);
  }

  .quick-presets-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .presets-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .section-label {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .active-profile-desc {
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
  }

  .preset-chips {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }

  .preset-chip {
    padding: 10px 14px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-secondary);
    font-size: 0.875rem;
    font-weight: 500;
    transition: all var(--ff-transition-speed) var(--ff-ease);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .preset-chip:hover {
    background: var(--ff-surface-hover);
    color: var(--ff-text-primary);
    border-color: var(--ff-border-highlight);
  }

  .preset-chip.active {
    background: var(--ff-surface-card);
    border-color: var(--ff-primary);
    color: var(--ff-primary);
    box-shadow: 0 0 12px var(--ff-primary-glow);
    font-weight: 600;
  }

  .advanced-toggle-bar {
    border-top: 1px solid var(--ff-border);
    padding-top: 12px;
  }

  .advanced-toggle-btn {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    transition: background-color var(--ff-transition-speed);
  }

  .advanced-toggle-btn:hover {
    background: var(--ff-surface-hover);
    border-color: var(--ff-border-highlight);
  }

  .toggle-btn-content {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .toggle-hint {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
  }

  .advanced-drawer {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 16px;
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    animation: fadeIn 0.2s ease-out;
  }

  .control-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .control-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .control-label {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .control-val {
    font-family: var(--ff-font-mono);
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-primary);
  }

  .control-subtext {
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .ff-slider {
    width: 100%;
    accent-color: var(--ff-primary);
    cursor: pointer;
  }

  .toggles-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .switch-label {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    cursor: pointer;
    padding: 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
  }

  .ff-checkbox {
    accent-color: var(--ff-primary);
    width: 16px;
    height: 16px;
    margin-top: 2px;
    cursor: pointer;
  }

  .switch-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .switch-title {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .switch-desc {
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .format-row {
    display: flex;
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
  }

  .ff-select {
    padding: 6px 12px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-primary);
    font-size: 0.8125rem;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(-4px); }
    to { opacity: 1; transform: translateY(0); }
  }

  @media (max-width: 640px) {
    .preset-chips {
      grid-template-columns: 1fr 1fr;
    }
    .toggles-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
