<script lang="ts">
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { STUDIOS, type StudioId } from '$lib/navigation/studios';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import InspectionCard from '$lib/components/intake/InspectionCard.svelte';
  import { filterItemsForStudio, isItemCompatibleWithStudio } from '$lib/components/intake/studio_filter';
  import BatchQueueBanner from '$lib/components/batch/BatchQueueBanner.svelte';
  import DiffViewer from '$lib/components/diff/DiffViewer.svelte';
  import CompressStudio from '$lib/components/studios/CompressStudio.svelte';
  import ConvertStudio from '$lib/components/studios/ConvertStudio.svelte';
  import PdfStudio from '$lib/components/studios/PdfStudio.svelte';
  import WorkflowsStudio from '$lib/components/studios/WorkflowsStudio.svelte';
  import SettingsStudio from '$lib/components/studios/SettingsStudio.svelte';
  import IntelligenceStudio from '$lib/components/studios/IntelligenceStudio.svelte';
  import ImageStudio from '$lib/components/studios/ImageStudio.svelte';
  import ArchiveRepairStudio from '$lib/components/studios/ArchiveRepairStudio.svelte';
  import VideoStudio from '$lib/components/studios/VideoStudio.svelte';
  import AudioStudio from '$lib/components/studios/AudioStudio.svelte';
  import PreviewStudio from '$lib/components/studios/PreviewStudio.svelte';
  import JobsActivityStudio from '$lib/components/studios/JobsActivityStudio.svelte';
  import WorkspaceSubTabs from '$lib/components/navigation/WorkspaceSubTabs.svelte';
  import StudioIcon from '$lib/components/icons/StudioIcon.svelte';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  let inspectedItems = $state<InspectedItem[]>([]);
  let previewOverlayOpen = $state<boolean>(false);
  let previewOverlayFile = $state<File | null>(null);

  function openPreviewStudio(file?: File) {
    previewOverlayFile = file ?? null;
    previewOverlayOpen = true;
  }

  function closePreviewStudio() {
    previewOverlayOpen = false;
    previewOverlayFile = null;
  }

  // Diff Viewer Modal State
  let diffModalData = $state<{
    leftName: string;
    rightName: string;
    leftContent: string;
    rightContent: string;
    leftBytes: number;
    rightBytes: number;
  } | null>(null);

  function handleFilesInspected(items: InspectedItem[]) {
    inspectedItems = [...items, ...inspectedItems];
  }

  function handleDismissItem(target: InspectedItem) {
    inspectedItems = inspectedItems.filter((item) => item !== target);
  }

  function handleClearAllInspections() {
    inspectedItems = [];
  }

  function handleClearStudioInspections(studioId: StudioId) {
    inspectedItems = inspectedItems.filter((item) => !isItemCompatibleWithStudio(studioId, item));
  }

  const studioFiltered = $derived(filterItemsForStudio(navigation.activeStudioId, inspectedItems));

  function openDiffModal(
    leftName: string,
    rightName: string,
    leftContent: string,
    rightContent: string,
    leftBytes: number,
    rightBytes: number
  ) {
    diffModalData = {
      leftName,
      rightName,
      leftContent,
      rightContent,
      leftBytes,
      rightBytes
    };
  }

  function closeDiffModal() {
    diffModalData = null;
  }

  const quickStudios: StudioId[] = ['convert', 'compress', 'pdf', 'image', 'intelligence', 'archive', 'workflows'];
</script>

<div class="page-container">
  <!-- Top Global Batch Progress Banner -->
  <BatchQueueBanner />

  <!-- Visual Diff Viewer Modal (UXJ-03 / Section 8) -->
  {#if diffModalData}
    <DiffViewer
      leftName={diffModalData.leftName}
      rightName={diffModalData.rightName}
      leftContent={diffModalData.leftContent}
      rightContent={diffModalData.rightContent}
      leftBytes={diffModalData.leftBytes}
      rightBytes={diffModalData.rightBytes}
      onClose={closeDiffModal}
    />
  {/if}

  {#if previewOverlayOpen}
    <div class="preview-overlay" role="dialog" aria-modal="true" aria-label="Universal Preview Studio">
      <div class="preview-overlay-inner">
        <PreviewStudio initialFile={previewOverlayFile} onClose={closePreviewStudio} />
      </div>
    </div>
  {/if}

  <WorkspaceSubTabs />

  {#if navigation.isPreviewActive}
    <PreviewStudio
      initialFile={previewOverlayFile ?? inspectedItems[0]?.file ?? null}
      onClose={() => navigation.closePreview()}
    />
  {:else if navigation.activeStudioId === 'workspace'}
    <!-- Workspace / Home Studio View -->
    <div class="workspace-view">
      <!-- Welcome Header -->
      <section class="hero-section">
        <div class="hero-badge">
          <UiIcon name="sparkles" size={14} color="var(--ff-primary)" />
          <span>Universal File Intelligence, Transformation &amp; Optimization</span>
        </div>
        <h1 class="hero-title">FileFusion Web Studio</h1>
        <p class="hero-desc">
          Local-first file transformation platform running Tier 1 Rust engines directly inside your browser via WebAssembly. High performance, zero server uploads, 100% offline privacy.
        </p>
        <div class="hero-actions">
          <button type="button" class="hero-action-btn" onclick={() => openPreviewStudio(inspectedItems[0]?.file)}>
            <UiIcon name="file" size={16} />
            <span>Open Universal Preview</span>
          </button>
          <button type="button" class="hero-action-btn secondary" onclick={() => navigation.selectStudio('history')}>
            <UiIcon name="cpu" size={16} />
            <span>Jobs &amp; Activity</span>
          </button>
        </div>
      </section>

      <!-- Universal Drag-and-Drop Intake (UXJ-01) -->
      <section class="intake-section" aria-label="File Intake">
        <FileDropZone onFilesInspected={handleFilesInspected} />
      </section>

      <!-- Inspection Results Queue -->
      {#if inspectedItems.length > 0}
        <section class="inspections-section" aria-label="Inspected Files">
          <div class="section-header">
            <div class="header-titles">
              <h2 class="section-title">Inspected Files &amp; Recommendations</h2>
              <span class="count-badge">{inspectedItems.length} file{inspectedItems.length === 1 ? '' : 's'}</span>
            </div>
            <button
              type="button"
              class="clear-all-btn"
              onclick={handleClearAllInspections}
            >
              Clear All
            </button>
          </div>

          <div class="inspections-grid">
            {#each inspectedItems as item (item.file)}
              <InspectionCard
                fileName={item.file.name}
                report={item.report}
                onDismiss={() => handleDismissItem(item)}
              />
            {/each}
          </div>
        </section>
      {/if}

      <!-- Quick Studio Launchers Grid -->
      <section class="quick-studios-section" aria-label="Available Studios">
        <div class="section-header">
          <h2 class="section-title">Explore Specialized Studios</h2>
        </div>
        <div class="quick-studios-grid">
          {#each quickStudios as studioId}
            {@const studio = STUDIOS.find((s) => s.id === studioId)}
            {#if studio}
              <button
                type="button"
                class="quick-card"
                onclick={() => navigation.selectStudio(studio.id)}
              >
                <div class="card-icon-box">
                  <StudioIcon id={studio.id} size={22} color="var(--ff-primary)" />
                </div>
                <div class="card-text">
                  <h3 class="card-title">{studio.title}</h3>
                  <p class="card-desc">{studio.description}</p>
                </div>
                <div class="card-arrow" aria-hidden="true">
                  <UiIcon name="arrow-right" size={16} color="var(--ff-text-muted)" />
                </div>
              </button>
            {/if}
          {/each}
        </div>
      </section>
    </div>
  {:else if navigation.activeStudioId === 'compress'}
    <!-- Dedicated Compress Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id="compress" size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">Compress &amp; Optimize Studio</h1>
          <p class="studio-hero-desc">Adaptive codec selection, quality-constrained optimization, no-op guard, and real-time visual diffing.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <CompressStudio onOpenDiff={openDiffModal} />
    </div>
  {:else if navigation.activeStudioId === 'convert'}
    <!-- Dedicated Convert Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id="convert" size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">Document &amp; Markup Convert Studio</h1>
          <p class="studio-hero-desc">High-fidelity Markdown, HTML, JSON, CSV, YAML conversion with structural preservation and pre-flight alerts.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <ConvertStudio onOpenDiff={openDiffModal} />
    </div>
  {:else if navigation.activeStudioId === 'pdf'}
    <!-- Dedicated PDF Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id="pdf" size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">PDF Studio</h1>
          <p class="studio-hero-desc">Merge multiple documents, split page ranges, rotate pages, compress font streams, and apply AES encryption.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <PdfStudio />
    </div>
  {:else if navigation.activeStudioId === 'workflows'}
    <!-- Dedicated Visual Workflow Canvas Studio View -->
    <div class="studio-workspace-view">
      <WorkflowsStudio />
    </div>
  {:else if navigation.activeStudioId === 'settings'}
    <!-- Dedicated Settings & Storage Studio View -->
    <div class="studio-workspace-view">
      <SettingsStudio />
    </div>
  {:else if navigation.activeStudioId === 'intelligence' || navigation.activeStudioId === 'ocr'}
    <!-- Dedicated Document Intelligence Studio View -->
    <div class="studio-workspace-view">
      <IntelligenceStudio />
    </div>
  {:else if navigation.activeStudioId === 'image'}
    <!-- Dedicated Image Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id="image" size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">Image Studio</h1>
          <p class="studio-hero-desc">WebP/JPEG/PNG transcoding, quality &amp; SSIM targeting, aspect-preserving resize, and EXIF stripping inside Web Workers.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <ImageStudio initialFiles={studioFiltered.visible} />
    </div>
  {:else if navigation.activeStudioId === 'archive' || navigation.activeStudioId === 'repair'}
    <!-- Dedicated Archive & Repair Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id={navigation.activeStudioId} size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">Archive &amp; Repair Studio</h1>
          <p class="studio-hero-desc">Local ZIP/TAR packing, WebCrypto AES-256-GCM vaults (.ffenc), CLI/offload format guidance, and structural header diagnosis.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <ArchiveRepairStudio
        initialTab={navigation.activeStudioId === 'repair' ? 'repair' : 'archive'}
        initialFiles={studioFiltered.visible}
      />
    </div>
  {:else if navigation.activeStudioId === 'video'}
    <!-- Dedicated Video Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id="video" size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">Video Studio</h1>
          <p class="studio-hero-desc">ISO Base Media &amp; WebM probe, playback preview, H.264/HEVC/VP9/AV1 CRF presets, remux/trim, and REST API offload.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <VideoStudio initialFiles={studioFiltered.visible} />
    </div>
  {:else if navigation.activeStudioId === 'audio'}
    <!-- Dedicated Audio Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id="audio" size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">Audio Studio</h1>
          <p class="studio-hero-desc">Offline Web Audio WAV loudness normalization (-14/-16/-23 LUFS), trim, playback preview, and FLAC/Opus/AAC/MP3 offload.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <AudioStudio initialFiles={studioFiltered.visible} />
    </div>
  {:else if navigation.activeStudioId === 'history'}
    <!-- Dedicated Jobs & Activity Studio View -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id="history" size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">Jobs &amp; Activity</h1>
          <p class="studio-hero-desc">Live processing queue, searchable job history, cancellation controls, and OPFS staged artifact downloads.</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => openPreviewStudio()}
        >
          <span>Open Preview</span>
        </button>
      </div>

      <JobsActivityStudio onOpenPreview={(file) => openPreviewStudio(file)} />
    </div>
  {:else}
    <!-- Other Studio Dedicated View Shell -->
    <div class="studio-workspace-view">
      <div class="studio-hero">
        <div class="studio-hero-icon">
          <StudioIcon id={navigation.activeStudio.id} size={32} color="var(--ff-primary)" />
        </div>
        <div class="studio-hero-text">
          <h1 class="studio-hero-title">{navigation.activeStudio.title}</h1>
          <p class="studio-hero-desc">{navigation.activeStudio.description}</p>
        </div>
        <button
          type="button"
          class="return-btn"
          onclick={() => navigation.selectStudio('workspace')}
        >
          <span>&larr; Back to Home</span>
        </button>
      </div>

      <section class="intake-section">
        {#key navigation.activeStudioId}
          <FileDropZone onFilesInspected={handleFilesInspected} />
        {/key}
      </section>

      {#if inspectedItems.length > 0}
        <section class="inspections-section">
          <div class="section-header">
            <div class="header-titles">
              <h2 class="section-title">Files Loaded in {navigation.activeStudio.shortName}</h2>
              <span class="count-badge">{studioFiltered.visible.length}</span>
              {#if studioFiltered.hiddenCount > 0}
                <span
                  class="hidden-files-badge"
                  title="Incompatible files remain available in Home and their matching studio"
                >
                  {studioFiltered.hiddenCount} incompatible {studioFiltered.hiddenCount === 1 ? 'file' : 'files'} hidden
                </span>
              {/if}
            </div>
            {#if studioFiltered.visible.length > 0}
              <button
                type="button"
                class="clear-all-btn"
                onclick={() => handleClearStudioInspections(navigation.activeStudioId)}
              >
                Clear {navigation.activeStudio.shortName}
              </button>
            {/if}
          </div>

          {#if studioFiltered.visible.length > 0}
            <div class="inspections-grid">
              {#each studioFiltered.visible as item (item.file)}
                <InspectionCard
                  fileName={item.file.name}
                  report={item.report}
                  onDismiss={() => handleDismissItem(item)}
                />
              {/each}
            </div>
          {:else}
            <div class="empty-filtered-note">
              No compatible files for {navigation.activeStudio.shortName} are loaded yet. Drop a compatible file above, or view all loaded files in Home.
            </div>
          {/if}
        </section>
      {/if}
    </div>
  {/if}
</div>

<style>
  .page-container {
    display: flex;
    flex-direction: column;
    gap: 24px;
    width: 100%;
  }

  .workspace-view, .studio-workspace-view {
    display: flex;
    flex-direction: column;
    gap: 36px;
  }

  .hero-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: 800px;
  }

  .hero-badge {
    align-self: flex-start;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 12px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.75rem;
    font-weight: 500;
    color: var(--ff-primary);
  }

  .hero-title {
    font-size: 2.25rem;
    font-weight: 700;
    color: var(--ff-text-primary);
    letter-spacing: -0.03em;
    line-height: 1.2;
    margin: 0;
  }

  .hero-desc {
    font-size: 1rem;
    color: var(--ff-text-secondary);
    line-height: 1.6;
    margin: 0;
  }

  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 16px;
  }

  .header-titles {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .section-title {
    font-size: 1.125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    margin: 0;
  }

  .count-badge {
    padding: 2px 8px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--ff-primary);
  }

  .clear-all-btn {
    font-size: 0.8125rem;
    color: var(--ff-text-muted);
    padding: 4px 8px;
    border-radius: var(--ff-radius-sm);
    transition: color var(--ff-transition-speed);
  }

  .clear-all-btn:hover {
    color: var(--ff-danger);
  }

  .inspections-grid {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .quick-studios-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 16px;
  }

  .quick-card {
    display: flex;
    align-items: flex-start;
    gap: 16px;
    padding: 20px;
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    text-align: left;
    transition: all var(--ff-transition-speed) var(--ff-ease);
    box-shadow: var(--ff-shadow-sm);
    position: relative;
  }

  .quick-card:hover {
    background: var(--ff-surface-card);
    border-color: var(--ff-primary);
    transform: translateY(-2px);
    box-shadow: var(--ff-shadow-md), 0 0 15px var(--ff-primary-glow);
  }

  .card-icon-box {
    width: 44px;
    height: 44px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .quick-card:hover .card-icon-box {
    border-color: var(--ff-primary);
  }

  .card-text {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .card-title {
    font-size: 0.9375rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    margin: 0;
  }

  .card-desc {
    font-size: 0.8125rem;
    color: var(--ff-text-secondary);
    line-height: 1.4;
    margin: 0;
  }

  .card-arrow {
    align-self: center;
    transition: transform var(--ff-transition-speed);
  }

  .quick-card:hover .card-arrow {
    transform: translateX(4px);
  }

  .studio-hero {
    display: flex;
    align-items: center;
    gap: 20px;
    padding: 24px;
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    box-shadow: var(--ff-shadow-sm);
  }

  .studio-hero-icon {
    width: 56px;
    height: 56px;
    border-radius: var(--ff-radius-lg);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .studio-hero-text {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .studio-hero-title {
    font-size: 1.5rem;
    font-weight: 700;
    color: var(--ff-text-primary);
    margin: 0;
  }

  .studio-hero-desc {
    font-size: 0.875rem;
    color: var(--ff-text-secondary);
    margin: 0;
  }

  .return-btn {
    padding: 8px 16px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-primary);
    font-size: 0.8125rem;
    font-weight: 500;
    transition: all var(--ff-transition-speed);
  }

  .return-btn:hover {
    background: var(--ff-surface-hover);
    border-color: var(--ff-primary);
  }

  .hidden-files-badge {
    padding: 3px 10px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-secondary);
    font-size: 0.75rem;
    font-weight: 500;
  }

  .hero-actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    margin-top: 4px;
  }

  .hero-action-btn {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 9px 15px;
    border-radius: var(--ff-radius-sm);
    border: none;
    background: var(--ff-primary);
    color: #020617;
    font-size: 0.85rem;
    font-weight: 600;
    cursor: pointer;
  }

  .hero-action-btn.secondary {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-primary);
  }

  .preview-overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgba(2, 6, 23, 0.78);
    backdrop-filter: blur(6px);
    display: flex;
    align-items: stretch;
    justify-content: center;
    padding: 20px;
    overflow-y: auto;
  }

  .preview-overlay-inner {
    width: min(1280px, 100%);
    display: flex;
    flex-direction: column;
  }

  .empty-filtered-note {
    padding: 16px 20px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px dashed var(--ff-border);
    color: var(--ff-text-secondary);
    font-size: 0.875rem;
  }

  @media (max-width: 1366px), (max-height: 768px) {
    .studio-hero {
      padding: 12px 16px;
      margin-bottom: 12px;
    }

    .studio-hero p {
      display: none;
    }
  }

  @media (max-width: 640px) {
    .hero-title {
      font-size: 1.75rem;
    }

    .studio-hero {
      flex-direction: column;
      align-items: flex-start;
    }

    .return-btn {
      align-self: stretch;
      text-align: center;
    }
  }
</style>
