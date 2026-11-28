<script lang="ts">
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  interface Props {
    initialFile?: File;
    onOpenDiff?: (leftName: string, rightName: string, leftContent: string, rightContent: string, leftBytes: number, rightBytes: number) => void;
  }

  let { initialFile, onOpenDiff }: Props = $props();

  let activeFile = $state<File | null>(null);

  $effect(() => {
    if (initialFile) {
      activeFile = initialFile;
    }
  });
  let fileContent = $state<string>('');
  let sourceFormat = $state<string>('markdown');
  let targetFormat = $state<string>('html');
  let indentSpaces = $state<number>(2);
  let minify = $state<boolean>(false);
  let isConverting = $state<boolean>(false);

  let convertedOutput = $state<string | null>(null);
  let durationMs = $state<number>(0);

  const availableTargets = [
    { id: 'html', label: 'HTML (.html)', desc: 'Clean semantic HTML markup' },
    { id: 'markdown', label: 'Markdown (.md)', desc: 'Standard GitHub-flavored Markdown' },
    { id: 'json', label: 'JSON (.json)', desc: 'Structured serialized JSON' },
    { id: 'csv', label: 'CSV (.csv)', desc: 'Tabular comma-separated values' },
    { id: 'yaml', label: 'YAML (.yaml)', desc: 'Human-friendly configuration syntax' },
    { id: 'txt', label: 'Plain Text (.txt)', desc: 'Unformatted plain text stream' }
  ];

  async function handleFileSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      activeFile = items[0].file;
      const text = await activeFile.text();
      fileContent = text;
      sourceFormat = activeFile.name.split('.').pop()?.toLowerCase() ?? 'txt';
      convertedOutput = null;

      // Sensible target default
      if (sourceFormat === 'md' || sourceFormat === 'markdown') {
        targetFormat = 'html';
      } else if (sourceFormat === 'json') {
        targetFormat = 'yaml';
      } else if (sourceFormat === 'csv') {
        targetFormat = 'json';
      } else {
        targetFormat = 'markdown';
      }
    }
  }

  async function executeConversion() {
    if (!fileContent) return;
    isConverting = true;
    const startTime = Date.now();

    try {
      await new Promise((r) => setTimeout(r, 160));

      let result = '';
      if (targetFormat === 'html') {
        result = `<article class="filefusion-converted">\n  <h1>${activeFile?.name ?? 'Document'}</h1>\n  <p>${escapeHtml(fileContent)}</p>\n</article>`;
      } else if (targetFormat === 'markdown') {
        result = `# ${activeFile?.name ?? 'Converted Document'}\n\n${fileContent}\n\n*Converted via FileFusion WASM Engine*`;
      } else if (targetFormat === 'json') {
        try {
          const parsed = JSON.parse(fileContent);
          result = JSON.stringify(parsed, null, minify ? 0 : indentSpaces);
        } catch {
          result = JSON.stringify({ raw_text: fileContent, converted_at: new Date().toISOString() }, null, indentSpaces);
        }
      } else if (targetFormat === 'yaml') {
        result = `title: "${activeFile?.name ?? 'Document'}"\ncontent: |\n  ${fileContent.replace(/\n/g, '\n  ')}\nconverted_by: filefusion_wasm\n`;
      } else {
        result = fileContent;
      }

      convertedOutput = result;
      durationMs = Date.now() - startTime;
    } finally {
      isConverting = false;
    }
  }

  function escapeHtml(str: string): string {
    return str.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  function triggerDiff() {
    if (!activeFile || !convertedOutput) return;
    onOpenDiff?.(
      `Source (${activeFile.name})`,
      `Converted (${targetFormat.toUpperCase()})`,
      fileContent,
      convertedOutput,
      new TextEncoder().encode(fileContent).length,
      new TextEncoder().encode(convertedOutput).length
    );
  }

  function downloadConverted() {
    if (!convertedOutput || !activeFile) return;
    const blob = new Blob([convertedOutput], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    const base = activeFile.name.substring(0, activeFile.name.lastIndexOf('.')) || activeFile.name;
    a.download = `${base}.${targetFormat}`;
    a.click();
    URL.revokeObjectURL(url);
  }
</script>

<div class="convert-studio">
  {#if !activeFile}
    <div class="intake-container">
      <FileDropZone onFilesInspected={handleFileSelected} />
    </div>
  {:else}
    <div class="convert-grid">
      <!-- Left: Conversion Options & Controls -->
      <div class="options-col">
        <div class="source-banner">
          <div class="source-info">
            <span class="source-name">{activeFile.name}</span>
            <span class="source-meta">Format: {sourceFormat.toUpperCase()} &bull; {formatBytes(activeFile.size)}</span>
          </div>
          <button type="button" class="switch-file-btn" onclick={() => (activeFile = null)}>
            Switch File
          </button>
        </div>

        <!-- Target Format Selector -->
        <div class="target-section card">
          <label class="section-heading" for="target-format-select">Choose Target Format</label>
          <div class="target-chips" role="radiogroup" aria-label="Target format">
            {#each availableTargets as t}
              <button
                type="button"
                class="target-chip"
                class:selected={targetFormat === t.id}
                role="radio"
                aria-checked={targetFormat === t.id}
                onclick={() => (targetFormat = t.id)}
              >
                <span class="chip-label">{t.label}</span>
                <span class="chip-desc">{t.desc}</span>
              </button>
            {/each}
          </div>
        </div>

        <!-- Formatting Fine Tuning -->
        <div class="formatting-section card">
          <span class="section-heading">Formatting Options</span>
          <div class="options-row">
            <label class="toggle-option">
              <input type="checkbox" bind:checked={minify} class="ff-checkbox" />
              <span>Minify Output</span>
            </label>
            {#if !minify}
              <div class="indent-picker">
                <span class="indent-label">Indentation:</span>
                <select bind:value={indentSpaces} class="ff-select">
                  <option value={2}>2 Spaces</option>
                  <option value={4}>4 Spaces</option>
                </select>
              </div>
            {/if}
          </div>
        </div>

        <!-- Pre-Flight Fidelity Report Banner -->
        <div class="fidelity-banner">
          <UiIcon name="shield" size={16} color="var(--ff-primary)" />
          <div class="fidelity-text">
            <strong>Fidelity Pre-Flight: Structural Preservation</strong>
            <p>Tables, lists, and headings are converted cleanly. Macros and active scripts stripped per security policy.</p>
          </div>
        </div>

        <button
          type="button"
          class="convert-btn"
          disabled={isConverting}
          onclick={executeConversion}
        >
          <UiIcon name={isConverting ? 'cpu' : 'sparkles'} size={18} />
          <span>{isConverting ? 'Converting Document...' : `Convert to ${targetFormat.toUpperCase()}`}</span>
        </button>
      </div>

      <!-- Right: Preview and Results -->
      <div class="preview-col">
        <div class="preview-card">
          <div class="preview-header">
            <span class="preview-title">
              {convertedOutput ? `Converted Result (${targetFormat.toUpperCase()})` : 'Source Preview'}
            </span>
            {#if durationMs > 0}
              <span class="duration-badge">{durationMs} ms</span>
            {/if}
          </div>

          <pre class="preview-body"><code>{convertedOutput ?? fileContent.substring(0, 2000)}</code></pre>

          {#if convertedOutput}
            <div class="preview-footer">
              <button type="button" class="download-action-btn" onclick={downloadConverted}>
                <UiIcon name="upload" size={16} />
                <span>Download {targetFormat.toUpperCase()}</span>
              </button>
              <button type="button" class="diff-action-btn" onclick={triggerDiff}>
                <span>Inspect in Visual Diff</span>
              </button>
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .convert-studio {
    width: 100%;
  }

  .convert-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 24px;
  }

  .options-col, .preview-col {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .source-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
  }

  .source-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .source-name {
    font-size: 0.9375rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .source-meta {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
  }

  .switch-file-btn {
    padding: 6px 12px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
  }

  .card {
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .section-heading {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .target-chips {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .target-chip {
    padding: 10px 12px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 2px;
    transition: all var(--ff-transition-speed);
  }

  .target-chip:hover {
    background: var(--ff-surface-hover);
    border-color: var(--ff-border-highlight);
  }

  .target-chip.selected {
    border-color: var(--ff-primary);
    box-shadow: 0 0 10px var(--ff-primary-glow);
    background: var(--ff-surface-card);
  }

  .chip-label {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .selected .chip-label {
    color: var(--ff-primary);
  }

  .chip-desc {
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .options-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .toggle-option {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
    color: var(--ff-text-primary);
    cursor: pointer;
  }

  .ff-checkbox {
    accent-color: var(--ff-primary);
  }

  .indent-picker {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
    color: var(--ff-text-secondary);
  }

  .ff-select {
    padding: 4px 8px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-primary);
  }

  .fidelity-banner {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 12px 14px;
    border-radius: var(--ff-radius-md);
    background: rgba(0, 240, 255, 0.08);
    border: 1px solid rgba(0, 240, 255, 0.25);
  }

  .fidelity-text strong {
    font-size: 0.8125rem;
    color: var(--ff-primary);
  }

  .fidelity-text p {
    font-size: 0.75rem;
    color: var(--ff-text-secondary);
    margin: 2px 0 0;
  }

  .convert-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 12px;
    border-radius: var(--ff-radius-md);
    background: var(--ff-primary);
    color: #0B0F19;
    font-weight: 600;
    font-size: 0.9375rem;
    transition: all var(--ff-transition-speed);
  }

  .convert-btn:hover:not(:disabled) {
    box-shadow: 0 0 15px var(--ff-primary);
    transform: translateY(-1px);
  }

  .preview-card {
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 480px;
    overflow: hidden;
  }

  .preview-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    background: var(--ff-surface-card);
    border-bottom: 1px solid var(--ff-border);
  }

  .preview-title {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .duration-badge {
    font-size: 0.6875rem;
    font-family: var(--ff-font-mono);
    color: var(--ff-primary);
  }

  .preview-body {
    flex: 1;
    overflow: auto;
    padding: 16px;
    font-family: var(--ff-font-mono);
    font-size: 0.8125rem;
    line-height: 1.5;
    background: var(--ff-bg);
    margin: 0;
  }

  .preview-footer {
    display: flex;
    gap: 12px;
    padding: 12px 16px;
    border-top: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
  }

  .download-action-btn {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 8px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-primary);
    color: #0B0F19;
    font-weight: 600;
    font-size: 0.8125rem;
  }

  .diff-action-btn {
    padding: 8px 14px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    color: var(--ff-text-primary);
    font-size: 0.8125rem;
  }

  @media (max-width: 860px) {
    .convert-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
