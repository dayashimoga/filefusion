<script lang="ts">
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import { formatBytes } from '$lib/wasm/inspection';

  type DiffMode = 'side-by-side' | 'unified' | 'slider';

  interface Props {
    leftName: string;
    rightName: string;
    leftContent: string;
    rightContent: string;
    leftBytes?: number;
    rightBytes?: number;
    leftEntropy?: number;
    rightEntropy?: number;
    onClose?: () => void;
  }

  let {
    leftName,
    rightName,
    leftContent,
    rightContent,
    leftBytes = 0,
    rightBytes = 0,
    leftEntropy = 0,
    rightEntropy = 0,
    onClose
  }: Props = $props();

  let mode = $state<DiffMode>('side-by-side');
  let sliderPercent = $state<number>(50);
  let isDraggingSlider = $state<boolean>(false);

  // Line-by-line diff computation
  let leftLines = $derived(leftContent.split('\n'));
  let rightLines = $derived(rightContent.split('\n'));
  let maxLines = $derived(Math.max(leftLines.length, rightLines.length));

  let byteDelta = $derived(rightBytes - leftBytes);
  let reductionPercent = $derived(
    leftBytes > 0 ? Math.round(((leftBytes - rightBytes) / leftBytes) * 100) : 0
  );

  function handleSliderMouseDown(e: MouseEvent) {
    isDraggingSlider = true;
    updateSlider(e);
  }

  function handleSliderMouseMove(e: MouseEvent) {
    if (isDraggingSlider) {
      updateSlider(e);
    }
  }

  function handleSliderMouseUp() {
    isDraggingSlider = false;
  }

  function updateSlider(e: MouseEvent) {
    const container = document.getElementById('diff-slider-container');
    if (!container) return;
    const rect = container.getBoundingClientRect();
    const x = Math.max(0, Math.min(e.clientX - rect.left, rect.width));
    sliderPercent = Math.round((x / rect.width) * 100);
  }
</script>

<div
  class="diff-viewer-modal"
  role="dialog"
  tabindex="-1"
  aria-modal="true"
  aria-label="Visual Diff Viewer"
  onmousemove={handleSliderMouseMove}
  onmouseup={handleSliderMouseUp}
>
  <div class="diff-card">
    <!-- Header -->
    <div class="diff-header">
      <div class="diff-titles">
        <h2 class="diff-title">Visual Difference &amp; Fidelity Audit</h2>
        <span class="diff-sub">{leftName} &rarr; {rightName}</span>
      </div>

      <!-- Mode Selector Tabs -->
      <div class="mode-tabs" role="tablist">
        <button
          type="button"
          class="mode-tab"
          class:active={mode === 'side-by-side'}
          role="tab"
          aria-selected={mode === 'side-by-side'}
          onclick={() => (mode = 'side-by-side')}
        >
          Side-by-Side
        </button>
        <button
          type="button"
          class="mode-tab"
          class:active={mode === 'unified'}
          role="tab"
          aria-selected={mode === 'unified'}
          onclick={() => (mode = 'unified')}
        >
          Unified Diff
        </button>
        <button
          type="button"
          class="mode-tab"
          class:active={mode === 'slider'}
          role="tab"
          aria-selected={mode === 'slider'}
          onclick={() => (mode = 'slider')}
        >
          Interactive Slider
        </button>
      </div>

      {#if onClose}
        <button
          type="button"
          class="close-btn"
          aria-label="Close diff viewer"
          onclick={onClose}
        >
          <UiIcon name="x" size={18} color="var(--ff-text-muted)" />
        </button>
      {/if}
    </div>

    <!-- Metrics Bar -->
    <div class="diff-metrics-bar">
      <div class="metric-pill">
        <span class="metric-label">Original:</span>
        <span class="metric-val">{formatBytes(leftBytes)}</span>
      </div>
      <div class="metric-pill">
        <span class="metric-label">Transformed:</span>
        <span class="metric-val">{formatBytes(rightBytes)}</span>
      </div>
      <div class="metric-pill">
        <span class="metric-label">Byte Delta:</span>
        <span class="metric-val {byteDelta <= 0 ? 'saved' : 'grew'}">
          {byteDelta <= 0 ? `-${formatBytes(Math.abs(byteDelta))} (${reductionPercent}%)` : `+${formatBytes(byteDelta)}`}
        </span>
      </div>
      {#if leftEntropy > 0 || rightEntropy > 0}
        <div class="metric-pill">
          <span class="metric-label">Entropy Delta:</span>
          <span class="metric-val">{leftEntropy.toFixed(2)} &rarr; {rightEntropy.toFixed(2)}</span>
        </div>
      {/if}
    </div>

    <!-- Diff Content Body -->
    <div class="diff-body">
      {#if mode === 'side-by-side'}
        <!-- Mode 1: Side by Side View -->
        <div class="split-view">
          <!-- Left Pane -->
          <div class="split-pane left">
            <div class="pane-header">
              <span>Original ({leftName})</span>
            </div>
            <pre class="pane-content"><code>{#each leftLines as line, i}<span class="line-row"><span class="line-num">{i + 1}</span><span class="line-text">{line}</span></span>{/each}</code></pre>
          </div>

          <!-- Right Pane -->
          <div class="split-pane right">
            <div class="pane-header">
              <span>Transformed ({rightName})</span>
            </div>
            <pre class="pane-content"><code>{#each rightLines as line, i}<span class="line-row"><span class="line-num">{i + 1}</span><span class="line-text">{line}</span></span>{/each}</code></pre>
          </div>
        </div>
      {:else if mode === 'unified'}
        <!-- Mode 2: Unified Diff View -->
        <div class="unified-view">
          <pre class="unified-content"><code>{#each Array.from({ length: maxLines }) as _, i}{@const l = leftLines[i] ?? ''}{@const r = rightLines[i] ?? ''}{#if l === r}<span class="diff-line same"><span class="diff-marker"> </span><span class="line-num">{i + 1}</span><span class="diff-text">{l}</span></span>{:else}<span class="diff-line rem"><span class="diff-marker">-</span><span class="line-num">{i + 1}</span><span class="diff-text">{l}</span></span><span class="diff-line add"><span class="diff-marker">+</span><span class="line-num">{i + 1}</span><span class="diff-text">{r}</span></span>{/if}{/each}</code></pre>
        </div>
      {:else if mode === 'slider'}
        <!-- Mode 3: Interactive Split Screen Slider -->
        <div
          id="diff-slider-container"
          class="slider-view"
          role="slider"
          tabindex="0"
          aria-label="Before/After Split Slider"
          aria-valuenow={sliderPercent}
          aria-valuemin={0}
          aria-valuemax={100}
          onmousedown={handleSliderMouseDown}
        >
          <!-- Left/Before Layer -->
          <div class="slider-layer before" style="clip-path: inset(0 {100 - sliderPercent}% 0 0);">
            <div class="layer-badge before-badge">Before: {leftName}</div>
            <pre class="layer-content"><code>{leftContent}</code></pre>
          </div>

          <!-- Right/After Layer -->
          <div class="slider-layer after" style="clip-path: inset(0 0 0 {sliderPercent}%);">
            <div class="layer-badge after-badge">After: {rightName}</div>
            <pre class="layer-content"><code>{rightContent}</code></pre>
          </div>

          <!-- Draggable Divider Line & Handle -->
          <div class="slider-divider" style="left: {sliderPercent}%;">
            <div class="slider-handle" title="Drag to compare before and after">
              <span class="handle-arrows">&harr;</span>
            </div>
          </div>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .diff-viewer-modal {
    width: 100%;
    margin-bottom: 24px;
    animation: fadeIn 0.2s ease-out;
  }

  .diff-card {
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    box-shadow: var(--ff-shadow-md);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .diff-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--ff-border);
    gap: 16px;
    flex-wrap: wrap;
  }

  .diff-titles {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .diff-title {
    font-size: 1.0625rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    margin: 0;
  }

  .diff-sub {
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
    font-family: var(--ff-font-mono);
  }

  .mode-tabs {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
  }

  .mode-tab {
    padding: 6px 14px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.8125rem;
    font-weight: 500;
    color: var(--ff-text-secondary);
    transition: all var(--ff-transition-speed);
  }

  .mode-tab:hover {
    color: var(--ff-text-primary);
  }

  .mode-tab.active {
    background: var(--ff-surface);
    color: var(--ff-primary);
    box-shadow: var(--ff-shadow-sm);
    font-weight: 600;
  }

  .close-btn {
    width: 32px;
    height: 32px;
    border-radius: var(--ff-radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .close-btn:hover {
    background: var(--ff-surface-card);
  }

  .diff-metrics-bar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 20px;
    background: var(--ff-surface-card);
    border-bottom: 1px solid var(--ff-border);
    overflow-x: auto;
  }

  .metric-pill {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.75rem;
  }

  .metric-label {
    color: var(--ff-text-muted);
  }

  .metric-val {
    font-family: var(--ff-font-mono);
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .metric-val.saved {
    color: var(--ff-success);
  }

  .metric-val.grew {
    color: var(--ff-warning);
  }

  .diff-body {
    height: 420px;
    overflow: hidden;
    position: relative;
    background: var(--ff-bg);
  }

  .split-view {
    display: grid;
    grid-template-columns: 1fr 1fr;
    height: 100%;
  }

  .split-pane {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
  }

  .split-pane.left {
    border-right: 1px solid var(--ff-border);
  }

  .pane-header {
    padding: 8px 16px;
    background: var(--ff-surface-card);
    border-bottom: 1px solid var(--ff-border);
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--ff-text-muted);
  }

  .pane-content {
    flex: 1;
    overflow: auto;
    padding: 12px;
    font-family: var(--ff-font-mono);
    font-size: 0.8125rem;
    line-height: 1.5;
    margin: 0;
  }

  .line-row {
    display: flex;
    gap: 12px;
  }

  .line-num {
    width: 32px;
    color: var(--ff-text-muted);
    user-select: none;
    text-align: right;
    flex-shrink: 0;
  }

  .line-text {
    flex: 1;
    white-space: pre-wrap;
    word-break: break-all;
  }

  .unified-view {
    height: 100%;
    overflow: auto;
  }

  .unified-content {
    padding: 12px;
    font-family: var(--ff-font-mono);
    font-size: 0.8125rem;
    line-height: 1.5;
    margin: 0;
  }

  .diff-line {
    display: flex;
    gap: 8px;
    padding: 1px 4px;
  }

  .diff-line.add {
    background: rgba(16, 185, 129, 0.15);
    color: var(--ff-success);
  }

  .diff-line.rem {
    background: rgba(239, 68, 68, 0.15);
    color: var(--ff-danger);
  }

  .diff-marker {
    width: 14px;
    font-weight: 700;
    user-select: none;
  }

  .slider-view {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    cursor: ew-resize;
    user-select: none;
  }

  .slider-layer {
    position: absolute;
    inset: 0;
    overflow: auto;
    padding: 24px;
  }

  .slider-layer.before {
    background: var(--ff-bg);
  }

  .slider-layer.after {
    background: var(--ff-surface);
  }

  .layer-badge {
    position: absolute;
    top: 12px;
    padding: 4px 10px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.75rem;
    font-weight: 600;
    z-index: 5;
  }

  .before-badge {
    left: 12px;
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-secondary);
  }

  .after-badge {
    right: 12px;
    background: var(--ff-primary);
    color: #0B0F19;
  }

  .layer-content {
    font-family: var(--ff-font-mono);
    font-size: 0.875rem;
    line-height: 1.6;
    margin: 0;
    padding-top: 32px;
  }

  .slider-divider {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--ff-primary);
    box-shadow: 0 0 10px var(--ff-primary);
    z-index: 10;
  }

  .slider-handle {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: var(--ff-primary);
    color: #0B0F19;
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 0 15px var(--ff-primary);
    font-weight: 700;
  }

  .handle-arrows {
    font-size: 1rem;
    line-height: 1;
  }

  @keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }
</style>
