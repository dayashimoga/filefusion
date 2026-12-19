<!--
  @file SplitCurtainDiff.svelte
  Interactive Before / After Split-Curtain Diff Viewer (`17.2.1`) for Web Image Studio & PDF DPI diffing.
  Displays draggable curtain handle, accessible range slider, SSIM/PSNR badges, and exact byte savings.
-->
<script lang="ts">
  import { formatBytes } from '$lib/wasm/inspection';

  interface Props {
    beforeSrc: string;
    afterSrc: string;
    beforeLabel?: string;
    afterLabel?: string;
    beforeBytes: number;
    afterBytes: number;
    ssim?: number;
    psnrDb?: number;
    beforeDpi?: number;
    afterDpi?: number;
  }

  let {
    beforeSrc,
    afterSrc,
    beforeLabel = 'Original',
    afterLabel = 'Optimized',
    beforeBytes,
    afterBytes,
    ssim,
    psnrDb,
    beforeDpi,
    afterDpi
  }: Props = $props();

  let splitPercent = $state<number>(50);
  let stageRef: HTMLDivElement | null = null;
  let dragging = false;

  const savedBytes = $derived(beforeBytes - afterBytes);
  const savingsPct = $derived(beforeBytes > 0 ? ((beforeBytes - afterBytes) / beforeBytes) * 100 : 0);

  function setFromPointer(clientX: number) {
    if (!stageRef) return;
    const rect = stageRef.getBoundingClientRect();
    if (rect.width <= 0) return;
    splitPercent = Math.max(0, Math.min(100, ((clientX - rect.left) / rect.width) * 100));
  }
</script>

<div class="curtain-card">
  <div class="telemetry-bar">
    <span class="bytes-delta">{formatBytes(beforeBytes)} &rarr; {formatBytes(afterBytes)}</span>
    <span class={`pill ${savedBytes >= 0 ? 'success' : 'warning'}`}>
      {savedBytes >= 0 ? `-${savingsPct.toFixed(1)}% (${formatBytes(savedBytes)} saved)` : `+${Math.abs(savingsPct).toFixed(1)}%`}
    </span>
    {#if ssim !== undefined}
      <span class="pill primary">SSIM {ssim.toFixed(4)}</span>
    {/if}
    {#if psnrDb !== undefined}
      <span class="pill secondary">PSNR {Number.isFinite(psnrDb) ? `${psnrDb.toFixed(1)} dB` : '∞ dB'}</span>
    {/if}
    {#if beforeDpi !== undefined && afterDpi !== undefined}
      <span class="pill muted">{beforeDpi} &rarr; {afterDpi} DPI</span>
    {/if}
  </div>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="stage"
    bind:this={stageRef}
    onpointerdown={(e) => {
      dragging = true;
      setFromPointer(e.clientX);
    }}
    onpointermove={(e) => {
      if (dragging) setFromPointer(e.clientX);
    }}
    onpointerup={() => (dragging = false)}
    onpointerleave={() => (dragging = false)}
  >
    <img src={afterSrc} alt={afterLabel} class="layer" draggable="false" />
    <div class="before-clip" style:clip-path={`inset(0 ${100 - splitPercent}% 0 0)`}>
      <img src={beforeSrc} alt={beforeLabel} class="layer" draggable="false" />
    </div>

    <span class="corner left">{beforeLabel}</span>
    <span class="corner right">{afterLabel}</span>

    <div class="divider" style:left={`${splitPercent}%`}>
      <span class="knob" aria-hidden="true">&#8596;</span>
    </div>
  </div>

  <div class="slider-bar">
    <span>Before</span>
    <input
      type="range"
      min="0"
      max="100"
      step="0.5"
      bind:value={splitPercent}
      aria-label="Before and after split position"
    />
    <span>After</span>
  </div>
</div>

<style>
  .curtain-card {
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .telemetry-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    padding: 10px 12px;
    border-bottom: 1px solid var(--ff-border);
  }

  .bytes-delta {
    font-size: 0.78rem;
    font-weight: 700;
    color: var(--ff-text-primary);
  }

  .pill {
    font-size: 0.7rem;
    font-weight: 700;
    padding: 2px 8px;
    border-radius: var(--ff-radius-full);
    border: 1px solid currentColor;
  }

  .pill.success { color: var(--ff-success); }
  .pill.warning { color: var(--ff-warning); }
  .pill.primary { color: var(--ff-primary); }
  .pill.secondary { color: var(--ff-secondary, #8b5cf6); }
  .pill.muted { color: var(--ff-text-muted); }

  .stage {
    position: relative;
    height: 320px;
    background: repeating-conic-gradient(rgba(128, 128, 128, 0.14) 0% 25%, transparent 0% 50%) 50% / 16px 16px;
    user-select: none;
    cursor: ew-resize;
    overflow: hidden;
  }

  .layer {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    pointer-events: none;
  }

  .before-clip {
    position: absolute;
    inset: 0;
  }

  .corner {
    position: absolute;
    top: 10px;
    padding: 3px 8px;
    border-radius: 4px;
    background: rgba(2, 6, 23, 0.72);
    color: #f8fafc;
    font-size: 0.72rem;
    font-weight: 700;
    pointer-events: none;
  }

  .corner.left { left: 10px; }
  .corner.right { right: 10px; }

  .divider {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--ff-primary);
    transform: translateX(-1px);
    pointer-events: none;
  }

  .knob {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: 28px;
    height: 28px;
    border-radius: 50%;
    background: var(--ff-primary);
    color: #020617;
    font-size: 0.9rem;
    font-weight: 800;
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  }

  .slider-bar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 12px;
    font-size: 0.72rem;
    color: var(--ff-text-muted);
  }

  .slider-bar input {
    flex: 1;
    accent-color: var(--ff-primary);
  }
</style>
