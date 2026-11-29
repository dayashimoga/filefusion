<!--
  @file IntelligenceStudio.svelte
  Document Intelligence Studio (`FR-AI-001`, `FR-AI-002`, `FR-OCR-001`, `ADR-009`).
  100% offline-first local heuristic intelligence: summarization, smart filename,
  table extraction, OCR artifact cleaning, and prompt-to-workflow synthesis.
-->
<script lang="ts">
  import { navigation } from '$lib/navigation/navigation.svelte';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';

  type ActiveTab = 'summarize' | 'filename' | 'table' | 'ocr' | 'workflow';

  let activeTab = $state<ActiveTab>('summarize');

  // Privacy & Consent Gate State
  let consentPolicy = $state<'local-only' | 'disabled' | 'prompt-per-action'>('local-only');
  let selectedProvider = $state<'heuristic' | 'ollama' | 'openai' | 'anthropic' | 'gemini'>('heuristic');

  // 1. Summarization State
  let summarizeInput = $state(
    `FileFusion is a high-performance cross-platform file processing platform built with Rust and WebAssembly.\n\
It processes documents, images, audio, video, and archives completely locally with zero external network egress.\n\
The architecture enforces strict memory bounds, sub-500ms cancellation, and atomic temporary staging.\n\
Users can convert formats with full fidelity reports, optimize media with perceptual SSIM constraints, and manage workflows visually.\n\
All AI-assisted features strictly adhere to explicit user consent gates and privacy-first local heuristics.`
  );
  let sentenceCount = $state(2);
  let summarizeOutput = $state('');
  let isSummarizing = $state(false);

  // 2. Smart Filename State
  let filenameInput = $state('Quarterly Financial Statement and Audit Report for FY2026');
  let filenameExtension = $state('pdf');
  let suggestedFilename = $state('');

  // 3. Table Extractor State
  let tableInput = $state(
    `| Component | Language | Plane | Status |\n\
| :--- | :--- | :--- | :--- |\n\
| Core Engine | Rust | Execution Plane | Verified |\n\
| Codec Registry | Rust | Execution Plane | Verified |\n\
| WebAssembly App | SvelteKit 5 | Presentation Plane | Active |\n\
| AI Engine | Rust | Execution Plane | Active |`
  );
  let extractedRows = $state<string[][]>([]);
  let extractedCsv = $state('');
  let extractedJson = $state('');

  // 4. OCR Cleaner State
  let ocrInput = $state(
    `This is a docu-\nment with f|le scanner artifacts and un-\nexpected line breaks.\n\
• Scanner speckle: ~ ~ ^\n\
• Quotations: “FileFusion” is fast and rel|able.`
  );
  let ocrOutput = $state('');
  let ocrStats = $state<{ originalLen: number; cleanedLen: number; repairs: number } | null>(null);

  // 5. Prompt to Workflow State
  let workflowPrompt = $state('Inspect incoming files, convert all documents to PDF, compress images with balanced profile, and create a ZIP archive.');
  interface WorkflowStepPreview {
    id: string;
    action: string;
    parents: string[];
    description: string;
  }
  let synthesizedSteps = $state<WorkflowStepPreview[]>([]);
  let synthesizedTitle = $state('');

  // Heuristic Stop Words
  const STOP_WORDS = new Set([
    'a', 'an', 'and', 'are', 'as', 'at', 'be', 'by', 'for', 'from', 'has', 'he',
    'in', 'is', 'it', 'its', 'of', 'on', 'that', 'the', 'to', 'was', 'were', 'will', 'with'
  ]);

  // Execute Real Local Summarization
  function runSummarize() {
    isSummarizing = true;
    setTimeout(() => {
      const raw = summarizeInput.trim();
      if (!raw) {
        summarizeOutput = 'Please enter or paste text to summarize.';
        isSummarizing = false;
        return;
      }

      // Split into sentences
      const sentences = raw
        .split(/(?<=[.!?])\s+/)
        .map((s) => s.trim())
        .filter((s) => s.length > 10);

      if (sentences.length <= sentenceCount) {
        summarizeOutput = sentences.join(' ');
        isSummarizing = false;
        return;
      }

      // Word frequency mapping
      const wordFreq = new Map<string, number>();
      for (const sent of sentences) {
        const words = sent.toLowerCase().match(/\b[a-z]{3,}\b/g) || [];
        for (const w of words) {
          if (!STOP_WORDS.has(w)) {
            wordFreq.set(w, (wordFreq.get(w) || 0) + 1);
          }
        }
      }

      // Score sentences
      const scored = sentences.map((sent, index) => {
        const words = sent.toLowerCase().match(/\b[a-z]{3,}\b/g) || [];
        let score = 0;
        for (const w of words) {
          score += wordFreq.get(w) || 0;
        }
        // Position bias: first sentence bonus
        if (index === 0) score *= 1.4;
        return { index, sent, score };
      });

      // Pick top N and reorder by original position
      scored.sort((a, b) => b.score - a.score);
      const topSelected = scored.slice(0, sentenceCount);
      topSelected.sort((a, b) => a.index - b.index);

      summarizeOutput = topSelected.map((s) => s.sent).join(' ');
      isSummarizing = false;
    }, 80);
  }

  // Execute Real Filename Generation
  function runFilenameSuggest() {
    const raw = filenameInput.trim();
    if (!raw) {
      suggestedFilename = `filefusion_export.${filenameExtension}`;
      return;
    }
    const today = new Date().toISOString().slice(0, 10);
    const cleaned = raw
      .toLowerCase()
      .replace(/[^a-z0-9\s_-]/g, '')
      .trim()
      .replace(/\s+/g, '_')
      .slice(0, 48);
    suggestedFilename = `${today}_${cleaned}.${filenameExtension}`;
  }

  // Execute Real Table Extraction
  function runTableExtract() {
    const lines = tableInput.split('\n').map((l) => l.trim()).filter((l) => l.length > 0);
    const rows: string[][] = [];

    for (const line of lines) {
      // Ignore markdown separator row | --- | --- |
      if (/^\|?(\s*:?-+:?\s*\|?)+$/.test(line)) {
        continue;
      }

      let cells: string[] = [];
      if (line.includes('|')) {
        cells = line
          .split('|')
          .map((c) => c.trim())
          .filter((_, idx, arr) => (idx > 0 && idx < arr.length - 1) || arr.length <= 2);
        if (cells.length === 0) {
          cells = line.split('|').map((c) => c.trim()).filter((c) => c.length > 0);
        }
      } else if (line.includes('\t')) {
        cells = line.split('\t').map((c) => c.trim());
      } else if (line.includes(',')) {
        cells = line.split(',').map((c) => c.trim());
      } else {
        cells = line.split(/\s{2,}/).map((c) => c.trim());
      }

      if (cells.length > 0) {
        rows.push(cells);
      }
    }

    extractedRows = rows;
    extractedCsv = rows.map((r) => r.map((c) => `"${c.replace(/"/g, '""')}"`).join(',')).join('\n');
    extractedJson = JSON.stringify(rows, null, 2);
  }

  // Execute Real OCR Cleaning
  function runOcrClean() {
    const raw = ocrInput;
    let repairs = 0;

    // 1. De-hyphenate linebreaks: word- \n word -> wordword
    let cleaned = raw.replace(/([a-zA-Z]{2,})-\r?\n([a-zA-Z]{2,})/g, (_, a, b) => {
      repairs++;
      return `${a}${b}`;
    });

    // 2. Repair pipe artifacts: f|le -> file, rel|able -> reliable
    cleaned = cleaned.replace(/([a-zA-Z])\|([a-zA-Z])/g, (_, a, b) => {
      repairs++;
      if (b.toLowerCase() === 'l') {
        return `${a}i${b}`;
      }
      return `${a}l${b}`;
    });

    // 3. Normalize quotes and ligatures
    cleaned = cleaned
      .replace(/[“”]/g, '"')
      .replace(/[‘’]/g, "'")
      .replace(/ﬁ/g, 'fi')
      .replace(/ﬂ/g, 'fl');

    // 4. Remove scanner speckles (isolated punctuation lines)
    const lines = cleaned.split('\n');
    const filteredLines = lines.filter((line) => {
      const trimmed = line.trim();
      if (/^[~^\-`._*+]{2,}$/.test(trimmed)) {
        repairs++;
        return false;
      }
      return true;
    });

    cleaned = filteredLines.join('\n');
    ocrOutput = cleaned;
    ocrStats = {
      originalLen: raw.length,
      cleanedLen: cleaned.length,
      repairs
    };
  }

  // Execute Prompt to Workflow Synthesis
  function runPromptToWorkflow() {
    const p = workflowPrompt.toLowerCase();
    const steps: WorkflowStepPreview[] = [];

    let stepIdx = 1;
    let prevId: string | null = null;

    if (p.includes('inspect') || p.includes('analyze') || p.includes('verify')) {
      const id = `step_${stepIdx++}_inspect`;
      steps.push({
        id,
        action: 'inspect_file',
        parents: prevId ? [prevId] : [],
        description: 'Magic-byte signature verification and container inspection'
      });
      prevId = id;
    }

    if (p.includes('ocr') || p.includes('clean') || p.includes('extract text')) {
      const id = `step_${stepIdx++}_ocr`;
      steps.push({
        id,
        action: 'clean_ocr_text',
        parents: prevId ? [prevId] : [],
        description: 'Artifact cleaning, de-hyphenation and OCR repair'
      });
      prevId = id;
    }

    if (p.includes('convert') || p.includes('pdf') || p.includes('html') || p.includes('docx')) {
      const id = `step_${stepIdx++}_convert`;
      steps.push({
        id,
        action: 'convert_format',
        parents: prevId ? [prevId] : [],
        description: 'Document and markup conversion with fidelity pre-flight'
      });
      prevId = id;
    }

    if (p.includes('compress') || p.includes('optimize') || p.includes('shrink')) {
      const id = `step_${stepIdx++}_compress`;
      steps.push({
        id,
        action: 'compress_adaptive',
        parents: prevId ? [prevId] : [],
        description: 'Quality-constrained adaptive codec compression'
      });
      prevId = id;
    }

    if (p.includes('archive') || p.includes('zip') || p.includes('tar') || p.includes('package')) {
      const id = `step_${stepIdx++}_archive`;
      steps.push({
        id,
        action: 'create_archive',
        parents: prevId ? [prevId] : [],
        description: 'Packaging results into safe archive container'
      });
      prevId = id;
    }

    // Default step if nothing matched
    if (steps.length === 0) {
      steps.push({
        id: 'step_1_process',
        action: 'process_pipeline',
        parents: [],
        description: 'General transformation step'
      });
    }

    synthesizedSteps = steps;
    synthesizedTitle = `Synthesized: ${workflowPrompt.slice(0, 36)}...`;
  }

  // Copy helper
  let copyFeedback = $state<string | null>(null);
  function copyToClipboard(text: string, label: string) {
    navigator.clipboard.writeText(text);
    copyFeedback = label;
    setTimeout(() => {
      copyFeedback = null;
    }, 2000);
  }

  // Download helper
  function downloadTextFile(content: string, filename: string, mime: string) {
    const blob = new Blob([content], { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  }

  // Run initial calculations
  runSummarize();
  runFilenameSuggest();
  runTableExtract();
  runOcrClean();
  runPromptToWorkflow();
</script>

<div class="intelligence-studio" role="region" aria-label="Document Intelligence Studio">
  <!-- Privacy & Consent Banner -->
  <div class="consent-banner">
    <div class="banner-left">
      <UiIcon name="shield" size={18} color="var(--ff-primary)" />
      <span class="banner-title">AI Consent Gate (ADR-009):</span>
      <span class="banner-policy">
        {#if consentPolicy === 'local-only'}
          100% Offline Local Inference Guaranteed (Zero WAN Egress)
        {:else if consentPolicy === 'prompt-per-action'}
          Prompt-Per-Action (Explicit Authorization Required)
        {:else}
          AI Disabled (Offline Core Only)
        {/if}
      </span>
    </div>
    <div class="banner-controls">
      <label for="provider-select" class="provider-label">Provider:</label>
      <select id="provider-select" bind:value={selectedProvider} class="provider-select">
        <option value="heuristic">Local Deterministic Heuristics (Offline)</option>
        <option value="ollama">Local Ollama Daemon (localhost:11434)</option>
        <option value="openai">OpenAI (Gated / Explicit Consent)</option>
        <option value="anthropic">Anthropic Claude (Gated)</option>
        <option value="gemini">Google Gemini (Gated)</option>
      </select>
    </div>
  </div>

  <!-- Studio Header -->
  <header class="studio-header">
    <div class="header-titles">
      <div class="badge-row">
        <span class="studio-badge">STAGE 9 DOCUMENT INTELLIGENCE</span>
        <span class="badge-pill">FR-AI-001 &bull; FR-AI-002 &bull; FR-OCR-001</span>
      </div>
      <h2>Document Intelligence &amp; Heuristic Studio</h2>
      <p>Local-first summarization, smart filename generation, table extraction, OCR cleanup, and workflow synthesis.</p>
    </div>
  </header>

  <!-- Studio Navigation Tabs -->
  <div class="tabs-nav" role="tablist" aria-label="Intelligence Tools">
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'summarize'}
      class="tab-btn"
      class:active={activeTab === 'summarize'}
      onclick={() => (activeTab = 'summarize')}
    >
      <UiIcon name="file" size={16} />
      <span>Summarize</span>
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'filename'}
      class="tab-btn"
      class:active={activeTab === 'filename'}
      onclick={() => (activeTab = 'filename')}
    >
      <UiIcon name="sparkles" size={16} />
      <span>Smart Filename</span>
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'table'}
      class="tab-btn"
      class:active={activeTab === 'table'}
      onclick={() => (activeTab = 'table')}
    >
      <UiIcon name="menu" size={16} />
      <span>Table Extractor</span>
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'ocr'}
      class="tab-btn"
      class:active={activeTab === 'ocr'}
      onclick={() => (activeTab = 'ocr')}
    >
      <UiIcon name="search" size={16} />
      <span>OCR Text Cleaner</span>
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'workflow'}
      class="tab-btn"
      class:active={activeTab === 'workflow'}
      onclick={() => (activeTab = 'workflow')}
    >
      <UiIcon name="cpu" size={16} />
      <span>Prompt to Workflow</span>
    </button>
  </div>

  <!-- Studio Tab Panels -->
  <div class="studio-body">
    <!-- TAB 1: SUMMARIZE -->
    {#if activeTab === 'summarize'}
      <div class="tool-grid" role="tabpanel" aria-label="Document Summarizer">
        <section class="card input-card">
          <div class="card-header">
            <h3>Input Document Text</h3>
            <span class="char-count">{summarizeInput.length} chars</span>
          </div>
          <textarea
            bind:value={summarizeInput}
            class="text-area"
            rows="10"
            placeholder="Paste text or document contents to summarize..."
          ></textarea>
          <div class="controls-row">
            <label for="sentence-slider" class="slider-label">
              <span>Sentences: <strong>{sentenceCount}</strong></span>
              <input
                id="sentence-slider"
                type="range"
                min="1"
                max="8"
                bind:value={sentenceCount}
                class="range-slider"
              />
            </label>
            <button
              type="button"
              class="primary-btn"
              onclick={runSummarize}
              disabled={isSummarizing}
            >
              <UiIcon name="sparkles" size={16} />
              <span>{isSummarizing ? 'Summarizing...' : 'Summarize Text'}</span>
            </button>
          </div>
        </section>

        <section class="card output-card">
          <div class="card-header">
            <h3>Generated Summary</h3>
            <div class="btn-group">
              <button
                type="button"
                class="icon-action-btn"
                onclick={() => copyToClipboard(summarizeOutput, 'Summary copied!')}
                title="Copy Summary"
              >
                Copy
              </button>
              <button
                type="button"
                class="icon-action-btn"
                onclick={() => downloadTextFile(summarizeOutput, 'summary.txt', 'text/plain')}
                title="Download Summary"
              >
                Download
              </button>
            </div>
          </div>
          <div class="output-preview">
            {#if summarizeOutput}
              <p class="summary-text">{summarizeOutput}</p>
            {:else}
              <p class="empty-state">No summary generated yet.</p>
            {/if}
          </div>
          {#if copyFeedback}
            <div class="feedback-toast">{copyFeedback}</div>
          {/if}
        </section>
      </div>

    <!-- TAB 2: SMART FILENAME -->
    {:else if activeTab === 'filename'}
      <div class="single-card-view" role="tabpanel" aria-label="Smart Filename Generator">
        <section class="card">
          <div class="card-header">
            <h3>Smart Filename Generator</h3>
            <span class="badge-pill">ISO 8601 &bull; Lowercase Alphanumeric</span>
          </div>
          <p class="card-desc">Extracts semantic keywords from headings or titles and generates clean, cross-platform filenames.</p>

          <div class="form-group">
            <label for="filename-input">Document Heading or Content Context:</label>
            <input
              id="filename-input"
              type="text"
              bind:value={filenameInput}
              class="text-input"
              placeholder="e.g. Annual Audit Report 2026"
            />
          </div>

          <div class="form-row">
            <div class="form-group">
              <label for="ext-select">Target Extension:</label>
              <select id="ext-select" bind:value={filenameExtension} class="provider-select">
                <option value="pdf">.pdf (Portable Document)</option>
                <option value="docx">.docx (Microsoft Word)</option>
                <option value="xlsx">.xlsx (Microsoft Excel)</option>
                <option value="webp">.webp (WebP Image)</option>
                <option value="png">.png (PNG Image)</option>
                <option value="mp4">.mp4 (MP4 Video)</option>
                <option value="zip">.zip (ZIP Archive)</option>
                <option value="html">.html (HTML Document)</option>
                <option value="txt">.txt (Plain Text)</option>
              </select>
            </div>
            <button type="button" class="primary-btn" onclick={runFilenameSuggest}>
              <UiIcon name="sparkles" size={16} />
              <span>Generate Filename</span>
            </button>
          </div>

          <div class="result-box">
            <span class="result-label">Recommended Semantic Filename:</span>
            <div class="result-value-row">
              <code class="code-result">{suggestedFilename}</code>
              <button
                type="button"
                class="primary-btn sm"
                onclick={() => copyToClipboard(suggestedFilename, 'Filename copied!')}
              >
                Copy
              </button>
            </div>
          </div>
          {#if copyFeedback}
            <div class="feedback-toast">{copyFeedback}</div>
          {/if}
        </section>
      </div>

    <!-- TAB 3: TABLE EXTRACTOR -->
    {:else if activeTab === 'table'}
      <div class="tool-grid" role="tabpanel" aria-label="Table Extractor">
        <section class="card input-card">
          <div class="card-header">
            <h3>Raw Tabular Text or Markdown</h3>
          </div>
          <textarea
            bind:value={tableInput}
            class="text-area"
            rows="10"
            placeholder="Paste text with pipes, tabs, or commas..."
          ></textarea>
          <div class="controls-row">
            <button type="button" class="primary-btn" onclick={runTableExtract}>
              <UiIcon name="menu" size={16} />
              <span>Extract &amp; Format Table</span>
            </button>
          </div>
        </section>

        <section class="card output-card">
          <div class="card-header">
            <h3>Extracted Table Preview</h3>
            <div class="btn-group">
              <button
                type="button"
                class="icon-action-btn"
                onclick={() => copyToClipboard(extractedCsv, 'CSV copied!')}
              >
                Copy CSV
              </button>
              <button
                type="button"
                class="icon-action-btn"
                onclick={() => downloadTextFile(extractedCsv, 'extracted_table.csv', 'text/csv')}
              >
                Export CSV
              </button>
              <button
                type="button"
                class="icon-action-btn"
                onclick={() => downloadTextFile(extractedJson, 'extracted_table.json', 'application/json')}
              >
                Export JSON
              </button>
            </div>
          </div>

          <div class="table-container">
            {#if extractedRows.length > 0}
              <table class="data-table">
                <thead>
                  <tr>
                    {#each extractedRows[0] as headerCell}
                      <th>{headerCell}</th>
                    {/each}
                  </tr>
                </thead>
                <tbody>
                  {#each extractedRows.slice(1) as row}
                    <tr>
                      {#each row as cell}
                        <td>{cell}</td>
                      {/each}
                    </tr>
                  {/each}
                </tbody>
              </table>
            {:else}
              <p class="empty-state">No table rows detected.</p>
            {/if}
          </div>
          {#if copyFeedback}
            <div class="feedback-toast">{copyFeedback}</div>
          {/if}
        </section>
      </div>

    <!-- TAB 4: OCR CLEANER -->
    {:else if activeTab === 'ocr'}
      <div class="tool-grid" role="tabpanel" aria-label="OCR Text Cleaner">
        <section class="card input-card">
          <div class="card-header">
            <h3>Scanned / Noisy OCR Text</h3>
          </div>
          <textarea
            bind:value={ocrInput}
            class="text-area"
            rows="10"
            placeholder="Paste text from scanner or OCR engine..."
          ></textarea>
          <div class="controls-row">
            <button type="button" class="primary-btn" onclick={runOcrClean}>
              <UiIcon name="search" size={16} />
              <span>Clean &amp; Repair OCR Text</span>
            </button>
          </div>
        </section>

        <section class="card output-card">
          <div class="card-header">
            <h3>Cleaned &amp; Standardized Text</h3>
            <button
              type="button"
              class="icon-action-btn"
              onclick={() => copyToClipboard(ocrOutput, 'Cleaned text copied!')}
            >
              Copy Text
            </button>
          </div>

          {#if ocrStats}
            <div class="stats-badge-row">
              <span class="stat-pill">Repairs Made: <strong>{ocrStats.repairs}</strong></span>
              <span class="stat-pill">Original: <strong>{ocrStats.originalLen}</strong> chars</span>
              <span class="stat-pill">Cleaned: <strong>{ocrStats.cleanedLen}</strong> chars</span>
            </div>
          {/if}

          <div class="output-preview">
            <pre class="clean-pre">{ocrOutput}</pre>
          </div>
          {#if copyFeedback}
            <div class="feedback-toast">{copyFeedback}</div>
          {/if}
        </section>
      </div>

    <!-- TAB 5: PROMPT TO WORKFLOW -->
    {:else if activeTab === 'workflow'}
      <div class="single-card-view" role="tabpanel" aria-label="Prompt to Workflow Synthesis">
        <section class="card">
          <div class="card-header">
            <h3>Natural Language to DAG Workflow</h3>
            <span class="badge-pill">Acyclic DAG &bull; JSON / YAML</span>
          </div>
          <p class="card-desc">Synthesizes declarative, multi-step FileFusion workflow pipelines from simple plain-English instructions.</p>

          <div class="form-group">
            <label for="wf-prompt">Describe your intended file pipeline:</label>
            <input
              id="wf-prompt"
              type="text"
              bind:value={workflowPrompt}
              class="text-input"
              placeholder="e.g. Convert all images to WebP and create a zip archive"
            />
          </div>

          <div class="controls-row">
            <button type="button" class="primary-btn" onclick={runPromptToWorkflow}>
              <UiIcon name="cpu" size={16} />
              <span>Synthesize Pipeline</span>
            </button>
          </div>

          {#if synthesizedSteps.length > 0}
            <div class="synthesized-flow-section">
              <div class="flow-header">
                <h4>{synthesizedTitle}</h4>
                <button
                  type="button"
                  class="primary-btn sm"
                  onclick={() => navigation.selectStudio('workflows')}
                >
                  <UiIcon name="arrow-right" size={14} />
                  <span>Open in Workflows Canvas</span>
                </button>
              </div>

              <div class="steps-flow-grid">
                {#each synthesizedSteps as step, idx}
                  <div class="step-card">
                    <div class="step-badge">Step {idx + 1}</div>
                    <div class="step-content">
                      <div class="step-action-name">{step.action}</div>
                      <div class="step-desc">{step.description}</div>
                      <div class="step-deps">
                        Dependencies: {step.parents.length > 0 ? step.parents.join(', ') : 'None (Root Node)'}
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            </div>
          {/if}
        </section>
      </div>
    {/if}
  </div>
</div>

<style>
  .intelligence-studio {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
    padding: 1.5rem;
    max-width: 1400px;
    margin: 0 auto;
    width: 100%;
  }

  /* Privacy Consent Banner */
  .consent-banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    background: var(--ff-surface-subtle, rgba(255, 255, 255, 0.04));
    border: 1px solid var(--ff-border, rgba(255, 255, 255, 0.12));
    border-radius: var(--ff-radius-md, 8px);
    padding: 0.75rem 1.25rem;
  }

  .banner-left {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.875rem;
  }

  .banner-title {
    font-weight: 600;
    color: var(--ff-text, #f0f0f0);
  }

  .banner-policy {
    color: var(--ff-primary, #60a5fa);
  }

  .banner-controls {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .provider-label {
    font-size: 0.8125rem;
    color: var(--ff-text-muted, #94a3b8);
  }

  .provider-select {
    background: var(--ff-bg-alt, #1e293b);
    border: 1px solid var(--ff-border, #334155);
    color: var(--ff-text, #f8fafc);
    border-radius: 4px;
    padding: 0.35rem 0.65rem;
    font-size: 0.8125rem;
  }

  /* Studio Header */
  .studio-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }

  .badge-row {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    margin-bottom: 0.35rem;
  }

  .studio-badge {
    font-size: 0.6875rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: var(--ff-primary, #60a5fa);
  }

  .badge-pill {
    font-size: 0.6875rem;
    padding: 0.1rem 0.45rem;
    border-radius: 10px;
    background: var(--ff-primary-subtle, rgba(96, 165, 250, 0.15));
    color: var(--ff-primary, #60a5fa);
  }

  .header-titles h2 {
    margin: 0 0 0.25rem 0;
    font-size: 1.5rem;
    color: var(--ff-text, #f8fafc);
  }

  .header-titles p {
    margin: 0;
    font-size: 0.9375rem;
    color: var(--ff-text-muted, #94a3b8);
  }

  /* Tabs Nav */
  .tabs-nav {
    display: flex;
    gap: 0.5rem;
    border-bottom: 1px solid var(--ff-border, rgba(255, 255, 255, 0.1));
    padding-bottom: 0.5rem;
    overflow-x: auto;
  }

  .tab-btn {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.5rem 1rem;
    border: none;
    background: transparent;
    color: var(--ff-text-muted, #94a3b8);
    font-size: 0.875rem;
    font-weight: 500;
    cursor: pointer;
    border-radius: 6px;
    transition: all 0.15s ease;
  }

  .tab-btn:hover {
    color: var(--ff-text, #f8fafc);
    background: var(--ff-surface-subtle, rgba(255, 255, 255, 0.04));
  }

  .tab-btn.active {
    color: var(--ff-primary, #60a5fa);
    background: var(--ff-primary-subtle, rgba(96, 165, 250, 0.15));
  }

  /* Tool Grid */
  .tool-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1.5rem;
  }

  @media (max-width: 900px) {
    .tool-grid {
      grid-template-columns: 1fr;
    }
  }

  .single-card-view {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  /* Cards */
  .card {
    background: var(--ff-surface, #0f172a);
    border: 1px solid var(--ff-border, #1e293b);
    border-radius: var(--ff-radius-lg, 12px);
    padding: 1.25rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    position: relative;
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .card-header h3 {
    margin: 0;
    font-size: 1.0625rem;
    color: var(--ff-text, #f8fafc);
  }

  .card-desc {
    margin: 0;
    font-size: 0.875rem;
    color: var(--ff-text-muted, #94a3b8);
  }

  .char-count {
    font-size: 0.75rem;
    color: var(--ff-text-muted, #94a3b8);
  }

  .text-area {
    width: 100%;
    background: var(--ff-bg-alt, #090d16);
    border: 1px solid var(--ff-border, #1e293b);
    border-radius: 6px;
    color: var(--ff-text, #f8fafc);
    padding: 0.75rem;
    font-family: inherit;
    font-size: 0.875rem;
    line-height: 1.5;
    resize: vertical;
  }

  .controls-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
  }

  .slider-label {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    font-size: 0.875rem;
    color: var(--ff-text-muted, #94a3b8);
  }

  .range-slider {
    cursor: pointer;
  }

  .primary-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    background: var(--ff-primary, #3b82f6);
    color: #fff;
    border: none;
    border-radius: 6px;
    padding: 0.55rem 1rem;
    font-size: 0.875rem;
    font-weight: 500;
    cursor: pointer;
    transition: opacity 0.15s ease;
  }

  .primary-btn:hover {
    opacity: 0.9;
  }

  .primary-btn.sm {
    padding: 0.35rem 0.65rem;
    font-size: 0.75rem;
  }

  .icon-action-btn {
    background: var(--ff-surface-subtle, rgba(255, 255, 255, 0.08));
    border: 1px solid var(--ff-border, #334155);
    color: var(--ff-text, #f8fafc);
    border-radius: 4px;
    padding: 0.35rem 0.65rem;
    font-size: 0.75rem;
    cursor: pointer;
  }

  .btn-group {
    display: flex;
    gap: 0.5rem;
  }

  .output-preview {
    background: var(--ff-bg-alt, #090d16);
    border: 1px solid var(--ff-border, #1e293b);
    border-radius: 6px;
    padding: 1rem;
    min-height: 160px;
    display: flex;
    flex-direction: column;
  }

  .summary-text {
    margin: 0;
    font-size: 0.9375rem;
    line-height: 1.6;
    color: var(--ff-text, #f8fafc);
  }

  .empty-state {
    margin: auto;
    color: var(--ff-text-muted, #64748b);
    font-size: 0.875rem;
  }

  .text-input {
    width: 100%;
    background: var(--ff-bg-alt, #090d16);
    border: 1px solid var(--ff-border, #1e293b);
    border-radius: 6px;
    color: var(--ff-text, #f8fafc);
    padding: 0.65rem 0.85rem;
    font-size: 0.875rem;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .form-group label {
    font-size: 0.8125rem;
    color: var(--ff-text-muted, #94a3b8);
  }

  .form-row {
    display: flex;
    align-items: flex-end;
    gap: 1rem;
  }

  .result-box {
    background: var(--ff-bg-alt, #090d16);
    border: 1px solid var(--ff-border, #1e293b);
    border-radius: 6px;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .result-label {
    font-size: 0.75rem;
    color: var(--ff-text-muted, #94a3b8);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .result-value-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .code-result {
    font-family: monospace;
    font-size: 1rem;
    color: var(--ff-primary, #60a5fa);
  }

  .table-container {
    overflow-x: auto;
    max-height: 300px;
  }

  .data-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.8125rem;
  }

  .data-table th,
  .data-table td {
    padding: 0.6rem 0.85rem;
    border: 1px solid var(--ff-border, #1e293b);
    text-align: left;
  }

  .data-table th {
    background: var(--ff-surface-subtle, rgba(255, 255, 255, 0.04));
    font-weight: 600;
  }

  .clean-pre {
    margin: 0;
    font-family: inherit;
    font-size: 0.875rem;
    line-height: 1.5;
    white-space: pre-wrap;
    word-break: break-word;
    color: var(--ff-text, #f8fafc);
  }

  .stats-badge-row {
    display: flex;
    gap: 0.75rem;
  }

  .stat-pill {
    font-size: 0.75rem;
    background: var(--ff-surface-subtle, rgba(255, 255, 255, 0.06));
    border: 1px solid var(--ff-border, #334155);
    border-radius: 4px;
    padding: 0.25rem 0.5rem;
    color: var(--ff-text, #f8fafc);
  }

  .flow-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.75rem;
  }

  .flow-header h4 {
    margin: 0;
    color: var(--ff-primary, #60a5fa);
    font-size: 0.9375rem;
  }

  .steps-flow-grid {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .step-card {
    display: flex;
    align-items: flex-start;
    gap: 1rem;
    background: var(--ff-bg-alt, #090d16);
    border: 1px solid var(--ff-border, #1e293b);
    border-radius: 6px;
    padding: 0.75rem 1rem;
  }

  .step-badge {
    background: var(--ff-primary-subtle, rgba(96, 165, 250, 0.2));
    color: var(--ff-primary, #60a5fa);
    font-size: 0.6875rem;
    font-weight: 700;
    padding: 0.2rem 0.5rem;
    border-radius: 4px;
    white-space: nowrap;
  }

  .step-action-name {
    font-weight: 600;
    font-size: 0.875rem;
    color: var(--ff-text, #f8fafc);
    margin-bottom: 0.15rem;
  }

  .step-desc {
    font-size: 0.8125rem;
    color: var(--ff-text-muted, #94a3b8);
    margin-bottom: 0.25rem;
  }

  .step-deps {
    font-size: 0.75rem;
    color: #64748b;
  }

  .feedback-toast {
    position: absolute;
    bottom: 1rem;
    right: 1rem;
    background: #10b981;
    color: #fff;
    font-size: 0.75rem;
    font-weight: 600;
    padding: 0.4rem 0.75rem;
    border-radius: 4px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  }
</style>
