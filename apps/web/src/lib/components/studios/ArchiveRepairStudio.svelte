<!--
  @file ArchiveRepairStudio.svelte
  Unified Web Archive & Repair Studio (`15.2.1`):
  - Local WASM packing/inspection for ZIP & POSIX TAR (`FileFusionWorkerClient`)
  - Honest CLI / REST API offload guidance for Zstd, Brotli, and 7z
  - Real WebCrypto PBKDF2-SHA256 + AES-256-GCM `.ffenc` encryption & decryption
  - Structural container header diagnosis with recoverability grade (A-F) & hex offsets
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import {
    FileFusionWorkerClient,
    type WasmArchiveInspectReport,
    type WasmArchivePackOutcome
  } from '@filefusion/wasm';
  import FileDropZone, { type InspectedItem } from '$lib/components/intake/FileDropZone.svelte';
  import { formatBytes } from '$lib/wasm/inspection';
  import { offloadClient } from '$lib/api/offload_client.svelte';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import {
    ARCHIVE_FORMAT_META,
    decryptAesGcmContainer,
    diagnoseFileHeader,
    encryptAesGcmContainer,
    isFfencWebContainer,
    type ArchiveContainerFormat,
    type HeaderDiagnosisReport
  } from './archive_repair';

  interface Props {
    initialTab?: 'archive' | 'repair';
    initialFiles?: InspectedItem[];
  }

  let { initialTab = 'archive', initialFiles = [] }: Props = $props();

  const workerClient = new FileFusionWorkerClient();

  let activeTab = $state<'archive' | 'repair'>('archive');

  // Sync tab when user switches between Archive & Repair in rail
  $effect(() => {
    activeTab = initialTab;
  });

  // Pack / Encrypt state
  let packFiles = $state<File[]>([]);
  let selectedFormat = $state<ArchiveContainerFormat>('zip');
  let archiveName = $state<string>('filefusion-bundle');
  let vaultPassphrase = $state<string>('');
  let vaultMode = $state<'encrypt' | 'decrypt'>('encrypt');
  let isWorking = $state<boolean>(false);
  let progressPercent = $state<number>(0);
  let progressStage = $state<string>('');
  let actionError = $state<string | null>(null);
  let packOutcome = $state<WasmArchivePackOutcome | null>(null);
  let vaultSummary = $state<{ mode: 'encrypt' | 'decrypt'; fileName: string; bytesIn: number; bytesOut: number } | null>(null);
  let outputBytes = $state<Uint8Array | null>(null);
  let outputDownloadName = $state<string>('');

  // Repair / Header Diagnosis state
  let diagFile = $state<File | null>(null);
  let diagnosis = $state<HeaderDiagnosisReport | null>(null);
  let inspectedArchive = $state<WasmArchiveInspectReport | null>(null);
  let diagError = $state<string | null>(null);
  let isDiagnosing = $state<boolean>(false);

  $effect(() => {
    if (initialFiles.length > 0 && packFiles.length === 0 && !diagFile) {
      if (initialTab === 'repair') {
        void runDiagnosis(initialFiles[0].file);
      } else {
        packFiles = initialFiles.map((i) => i.file);
      }
    }
  });

  onDestroy(() => {
    workerClient.terminate();
  });

  const formatMeta = $derived(
    ARCHIVE_FORMAT_META.find((f) => f.id === selectedFormat) ?? ARCHIVE_FORMAT_META[0]
  );

  function handlePackFilesAdded(items: InspectedItem[]) {
    const incoming = items.map((i) => i.file);
    packFiles = [...packFiles, ...incoming];
    actionError = null;
    packOutcome = null;
    vaultSummary = null;
  }

  function removePackFile(index: number) {
    packFiles = packFiles.filter((_, idx) => idx !== index);
  }

  function clearPackFiles() {
    packFiles = [];
    packOutcome = null;
    vaultSummary = null;
    outputBytes = null;
    actionError = null;
  }

  async function executePackOrVault() {
    if (packFiles.length === 0) return;
    actionError = null;
    packOutcome = null;
    vaultSummary = null;
    outputBytes = null;

    if (formatMeta.support === 'offload') {
      actionError = `${formatMeta.label} requires native Rust CLI or an enabled REST API offload server.`;
      return;
    }

    isWorking = true;
    progressPercent = 10;
    progressStage = 'Preparing entries';

    try {
      if (selectedFormat === 'zip' || selectedFormat === 'tar') {
        const entries = await Promise.all(
          packFiles.map(async (file) => ({
            name: file.name,
            buffer: await file.arrayBuffer()
          }))
        );
        const { buffer, outcome } = await workerClient.packArchive(
          entries,
          selectedFormat,
          (percent, stage) => {
            progressPercent = percent;
            progressStage = stage;
          }
        );
        outputBytes = new Uint8Array(buffer);
        outputDownloadName = `${(archiveName.trim() || 'filefusion-bundle')}${formatMeta.ext}`;
        packOutcome = outcome;
        progressPercent = 100;
        progressStage = 'Complete';
      } else if (selectedFormat === 'ffenc') {
        const target = packFiles[0];
        const raw = new Uint8Array(await target.arrayBuffer());
        progressPercent = 40;

        if (vaultMode === 'encrypt') {
          progressStage = 'Deriving AES-256-GCM key & encrypting';
          const enc = await encryptAesGcmContainer(raw, vaultPassphrase);
          outputBytes = enc;
          outputDownloadName = `${target.name}.ffenc`;
          vaultSummary = { mode: 'encrypt', fileName: outputDownloadName, bytesIn: raw.byteLength, bytesOut: enc.byteLength };
        } else {
          if (!isFfencWebContainer(raw)) {
            throw new Error('Selected file is not a valid FFW1 WebCrypto vault container.');
          }
          progressStage = 'Authenticating & decrypting vault';
          const dec = await decryptAesGcmContainer(raw, vaultPassphrase);
          outputBytes = dec;
          outputDownloadName = target.name.endsWith('.ffenc') ? target.name.slice(0, -6) : `${target.name}.decrypted`;
          vaultSummary = { mode: 'decrypt', fileName: outputDownloadName, bytesIn: raw.byteLength, bytesOut: dec.byteLength };
        }
        progressPercent = 100;
        progressStage = 'Complete';
      }
    } catch (err) {
      actionError = err instanceof Error ? err.message : String(err);
    } finally {
      isWorking = false;
    }
  }

  function downloadOutput() {
    if (!outputBytes || !outputDownloadName) return;
    const blob = new Blob([outputBytes as BlobPart], { type: 'application/octet-stream' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = outputDownloadName;
    a.click();
    URL.revokeObjectURL(url);
  }

  async function handleDiagFileSelected(items: InspectedItem[]) {
    if (items.length > 0) {
      await runDiagnosis(items[0].file);
    }
  }

  async function runDiagnosis(file: File) {
    diagFile = file;
    diagnosis = null;
    inspectedArchive = null;
    diagError = null;
    isDiagnosing = true;

    try {
      const buffer = await file.arrayBuffer();
      const bytes = new Uint8Array(buffer);
      const report = diagnoseFileHeader(file.name, bytes);
      diagnosis = report;

      if (report.format === 'ZIP' || report.format === 'TAR') {
        try {
          inspectedArchive = await workerClient.inspectArchive(buffer, file.name);
        } catch (err) {
          diagError = `Archive entry scan warning: ${err instanceof Error ? err.message : String(err)}`;
        }
      }
    } catch (err) {
      diagError = err instanceof Error ? err.message : String(err);
    } finally {
      isDiagnosing = false;
    }
  }

  function gradeTone(grade: string): string {
    if (grade === 'A') return 'success';
    if (grade === 'B') return 'primary';
    if (grade === 'C') return 'warning';
    return 'danger';
  }
</script>

<div class="archive-repair-studio">
  <div class="tab-bar" role="tablist" aria-label="Archive and Repair Modes">
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'archive'}
      class="tab-btn"
      class:active={activeTab === 'archive'}
      onclick={() => (activeTab = 'archive')}
    >
      Pack &amp; Encrypt
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'repair'}
      class="tab-btn"
      class:active={activeTab === 'repair'}
      onclick={() => (activeTab = 'repair')}
    >
      Header Diagnosis &amp; Repair
    </button>
  </div>

  {#if activeTab === 'archive'}
    <div class="split-grid">
      <div class="left-col">
        <FileDropZone onFilesInspected={handlePackFilesAdded} />

        {#if packFiles.length > 0}
          <section class="panel">
            <div class="panel-head">
              <h3 class="panel-title">Queued Entries ({packFiles.length})</h3>
              <button type="button" class="link-btn" onclick={clearPackFiles}>Clear All</button>
            </div>
            <ul class="entry-list">
              {#each packFiles as file, idx (`${file.name}-${idx}`)}
                <li class="entry-row">
                  <span class="entry-name">{file.name}</span>
                  <span class="entry-size">{formatBytes(file.size)}</span>
                  <button
                    type="button"
                    class="icon-close"
                    aria-label={`Remove ${file.name}`}
                    onclick={() => removePackFile(idx)}
                  >
                    <UiIcon name="x" size={14} />
                  </button>
                </li>
              {/each}
            </ul>
          </section>
        {/if}
      </div>

      <div class="right-col">
        <section class="panel">
          <div class="panel-head">
            <h3 class="panel-title">Container Format</h3>
            <span class="mode-badge">{formatMeta.badge}</span>
          </div>

          <div class="format-grid">
            {#each ARCHIVE_FORMAT_META as meta}
              <button
                type="button"
                class="format-card"
                class:active={selectedFormat === meta.id}
                onclick={() => {
                  selectedFormat = meta.id;
                  actionError = null;
                }}
              >
                <span class="fmt-name">{meta.label}</span>
                <span class={`fmt-tier ${meta.support}`}>{meta.badge}</span>
              </button>
            {/each}
          </div>

          <p class="muted-note">{formatMeta.description}</p>

          {#if selectedFormat === 'zip' || selectedFormat === 'tar'}
            <label class="field">
              <span>Output Archive Name</span>
              <input type="text" bind:value={archiveName} placeholder="filefusion-bundle" />
            </label>
            <div class="guard-note">
              <UiIcon name="shield" size={14} color="var(--ff-success)" />
              <span>Path-traversal protection (`FR-SEC-001`) rejects `..` and absolute entry names.</span>
            </div>
          {:else if selectedFormat === 'ffenc'}
            <div class="vault-mode-row">
              <button
                type="button"
                class="pill-btn"
                class:active={vaultMode === 'encrypt'}
                onclick={() => (vaultMode = 'encrypt')}
              >
                Encrypt
              </button>
              <button
                type="button"
                class="pill-btn"
                class:active={vaultMode === 'decrypt'}
                onclick={() => (vaultMode = 'decrypt')}
              >
                Decrypt
              </button>
            </div>
            <label class="field">
              <span>Passphrase (minimum 4 chars; uses first queued file)</span>
              <input type="password" bind:value={vaultPassphrase} placeholder="Enter strong passphrase" />
            </label>
          {:else}
            <div class="offload-box">
              <strong>Native CLI / REST API Offload Required</strong>
              <p class="muted-note">
                In-browser WASM packs stored ZIP and POSIX TAR natively. For {formatMeta.label}, use the desktop CLI or configure an API offload endpoint in Settings.
              </p>
              <code class="cli-code">{formatMeta.cliHint}</code>
              <div class="offload-status">
                <span>API Offload: {offloadClient.config.enabled ? `Enabled (${offloadClient.config.endpointUrl})` : 'Disabled (Local-Only)'}</span>
                <button type="button" class="link-btn" onclick={() => navigation.selectStudio('settings')}>
                  Open Settings
                </button>
              </div>
            </div>
          {/if}

          {#if actionError}
            <div class="error-banner" role="alert">
              <UiIcon name="alert" size={16} color="var(--ff-danger)" />
              <span>{actionError}</span>
            </div>
          {/if}

          <button
            type="button"
            class="primary-btn"
            disabled={isWorking || packFiles.length === 0 || formatMeta.support === 'offload'}
            onclick={executePackOrVault}
          >
            {isWorking
              ? `Working ${progressPercent}%...`
              : selectedFormat === 'ffenc'
                ? `${vaultMode === 'encrypt' ? 'Encrypt' : 'Decrypt'} First File`
                : `Pack ${packFiles.length} File(s) to ${formatMeta.label}`}
          </button>

          {#if isWorking}
            <div class="progress-track">
              <div class="progress-fill" style:width={`${progressPercent}%`}></div>
            </div>
            <span class="muted-note">{progressStage}</span>
          {/if}
        </section>

        {#if packOutcome || vaultSummary}
          <section class="panel success-panel">
            <div class="panel-head">
              <h3 class="panel-title">
                {packOutcome ? 'Archive Ready' : vaultSummary?.mode === 'encrypt' ? 'Vault Encrypted' : 'Vault Decrypted'}
              </h3>
              <UiIcon name="check" size={18} color="var(--ff-success)" />
            </div>
            <p class="muted-note">
              {#if packOutcome}
                Packed <strong>{packOutcome.entryCount}</strong> entries &bull; {formatBytes(packOutcome.bytesIn)} in &rarr; <strong>{formatBytes(packOutcome.bytesOut)}</strong> out ({packOutcome.format.toUpperCase()}).
              {:else if vaultSummary}
                {vaultSummary.fileName} &bull; {formatBytes(vaultSummary.bytesIn)} &rarr; <strong>{formatBytes(vaultSummary.bytesOut)}</strong>.
              {/if}
            </p>
            <button type="button" class="primary-btn" onclick={downloadOutput}>
              <UiIcon name="upload" size={16} />
              <span>Download {outputDownloadName}</span>
            </button>
          </section>
        {/if}
      </div>
    </div>
  {:else}
    <!-- Repair & Header Diagnosis Tab -->
    <div class="repair-stack">
      <FileDropZone onFilesInspected={handleDiagFileSelected} />

      {#if isDiagnosing}
        <div class="panel"><p class="muted-note">Analyzing container magic bytes and trailer records...</p></div>
      {/if}

      {#if diagError}
        <div class="error-banner" role="alert">
          <UiIcon name="alert" size={16} color="var(--ff-danger)" />
          <span>{diagError}</span>
        </div>
      {/if}

      {#if diagnosis}
        <section class="panel">
          <div class="panel-head">
            <div>
              <h3 class="panel-title">{diagnosis.fileName}</h3>
              <span class="muted-note">{diagnosis.format} &bull; {formatBytes(diagnosis.sizeBytes)}</span>
            </div>
            <span class={`grade-pill ${gradeTone(diagnosis.recoverabilityGrade)}`}>
              Grade {diagnosis.recoverabilityGrade}
            </span>
          </div>

          <p class="diag-summary">{diagnosis.summary}</p>

          <div class="hex-box">
            <span class="hex-label">Header Magic Bytes</span>
            <code>{diagnosis.magicHex || '(empty)'}</code>
          </div>

          <ul class="check-list">
            {#each diagnosis.checks as item}
              <li class="check-item">
                <span class={`check-dot ${item.status}`}>{item.status.toUpperCase()}</span>
                <div class="check-copy">
                  <strong>{item.label}</strong>
                  <span>{item.detail}</span>
                </div>
              </li>
            {/each}
          </ul>

          {#if diagnosis.brokenOffsets.length > 0}
            <div class="offset-row">
              <span class="hex-label">Broken / Suspect Offsets:</span>
              {#each diagnosis.brokenOffsets as offset}
                <code class="offset-chip">{offset}</code>
              {/each}
            </div>
          {/if}

          <div class="recommendation-box">
            <strong>Recommended Action:</strong>
            <span>{diagnosis.recommendedAction}</span>
          </div>
        </section>

        {#if inspectedArchive}
          <section class="panel">
            <div class="panel-head">
              <h3 class="panel-title">Archive Entry Manifest ({inspectedArchive.entries.length})</h3>
              <span class="mode-badge">{formatBytes(inspectedArchive.totalUncompressedBytes)} uncompressed</span>
            </div>
            <div class="table-wrap">
              <table class="entries-table">
                <thead>
                  <tr>
                    <th>Entry Path</th>
                    <th>Size</th>
                  </tr>
                </thead>
                <tbody>
                  {#each inspectedArchive.entries as entry}
                    <tr>
                      <td><code>{entry.name}</code></td>
                      <td>{formatBytes(entry.sizeBytes)}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </section>
        {/if}
      {/if}
    </div>
  {/if}
</div>

<style>
  .archive-repair-studio {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .tab-bar {
    display: flex;
    gap: 8px;
    border-bottom: 1px solid var(--ff-border);
    padding-bottom: 8px;
    flex-wrap: wrap;
  }

  .tab-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-secondary);
    padding: 8px 16px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.86rem;
    font-weight: 600;
    cursor: pointer;
  }

  .tab-btn.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
    background: color-mix(in srgb, var(--ff-primary) 12%, transparent);
  }

  .split-grid {
    display: grid;
    grid-template-columns: minmax(280px, 1fr) minmax(320px, 1.15fr);
    gap: 18px;
    align-items: start;
  }

  @media (max-width: 900px) {
    .split-grid {
      grid-template-columns: 1fr;
    }
  }

  .left-col,
  .right-col,
  .repair-stack {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .panel {
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-md);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .success-panel {
    border-color: var(--ff-success);
  }

  .panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .panel-title {
    margin: 0;
    font-size: 0.94rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .mode-badge {
    font-size: 0.72rem;
    font-weight: 600;
    padding: 2px 9px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-elevated);
    color: var(--ff-primary);
    border: 1px solid var(--ff-border);
  }

  .format-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  @media (max-width: 520px) {
    .format-grid {
      grid-template-columns: 1fr;
    }
  }

  .format-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    padding: 10px 12px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    cursor: pointer;
    text-align: left;
  }

  .format-card.active {
    border-color: var(--ff-primary);
    background: color-mix(in srgb, var(--ff-primary) 12%, transparent);
  }

  .fmt-name {
    font-size: 0.84rem;
    font-weight: 600;
    color: var(--ff-text-primary);
  }

  .fmt-tier {
    font-size: 0.7rem;
    font-weight: 600;
  }

  .fmt-tier.wasm,
  .fmt-tier.webcrypto {
    color: var(--ff-success);
  }

  .fmt-tier.offload {
    color: var(--ff-warning);
  }

  .muted-note {
    margin: 0;
    font-size: 0.8rem;
    color: var(--ff-text-muted);
    line-height: 1.4;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
  }

  .field input {
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-primary);
    font-size: 0.86rem;
  }

  .guard-note {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 0.76rem;
    color: var(--ff-text-secondary);
  }

  .vault-mode-row {
    display: flex;
    gap: 8px;
  }

  .pill-btn {
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-elevated);
    color: var(--ff-text-secondary);
    padding: 6px 14px;
    border-radius: var(--ff-radius-sm);
    font-size: 0.8rem;
    font-weight: 600;
    cursor: pointer;
  }

  .pill-btn.active {
    border-color: var(--ff-primary);
    color: var(--ff-primary);
  }

  .offload-box {
    border: 1px solid var(--ff-warning);
    border-radius: var(--ff-radius-sm);
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 0.82rem;
    color: var(--ff-text-primary);
  }

  .cli-code {
    padding: 6px 8px;
    border-radius: 4px;
    background: var(--ff-surface-elevated);
    font-size: 0.76rem;
    color: var(--ff-primary);
  }

  .offload-status {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .entry-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .entry-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    font-size: 0.82rem;
  }

  .entry-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--ff-text-primary);
  }

  .entry-size {
    font-size: 0.76rem;
    color: var(--ff-text-muted);
  }

  .icon-close,
  .link-btn {
    border: none;
    background: transparent;
    color: var(--ff-primary);
    cursor: pointer;
    font-size: 0.78rem;
    font-weight: 600;
    padding: 2px 4px;
  }

  .icon-close {
    color: var(--ff-text-muted);
  }

  .primary-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: none;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-primary);
    color: #020617;
    padding: 10px 14px;
    font-size: 0.85rem;
    font-weight: 600;
    cursor: pointer;
  }

  .primary-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .progress-track {
    height: 6px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-surface-elevated);
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: var(--ff-primary);
    transition: width 150ms ease;
  }

  .error-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 9px 12px;
    border-radius: var(--ff-radius-sm);
    border: 1px solid var(--ff-danger);
    color: var(--ff-danger);
    font-size: 0.8rem;
  }

  .grade-pill {
    font-size: 0.8rem;
    font-weight: 700;
    padding: 4px 11px;
    border-radius: var(--ff-radius-full);
    border: 1px solid currentColor;
  }

  .grade-pill.success {
    color: var(--ff-success);
  }
  .grade-pill.primary {
    color: var(--ff-primary);
  }
  .grade-pill.warning {
    color: var(--ff-warning);
  }
  .grade-pill.danger {
    color: var(--ff-danger);
  }

  .diag-summary {
    margin: 0;
    font-size: 0.88rem;
    color: var(--ff-text-primary);
  }

  .hex-box {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
  }

  .hex-label {
    font-size: 0.72rem;
    font-weight: 600;
    color: var(--ff-text-muted);
    text-transform: uppercase;
  }

  .hex-box code {
    font-size: 0.8rem;
    color: var(--ff-primary);
    word-break: break-all;
  }

  .check-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .check-item {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }

  .check-dot {
    font-size: 0.68rem;
    font-weight: 700;
    padding: 2px 7px;
    border-radius: 4px;
    flex-shrink: 0;
  }

  .check-dot.pass {
    background: color-mix(in srgb, var(--ff-success) 18%, transparent);
    color: var(--ff-success);
  }

  .check-dot.warn {
    background: color-mix(in srgb, var(--ff-warning) 18%, transparent);
    color: var(--ff-warning);
  }

  .check-dot.fail {
    background: color-mix(in srgb, var(--ff-danger) 18%, transparent);
    color: var(--ff-danger);
  }

  .check-copy {
    display: flex;
    flex-direction: column;
    gap: 1px;
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
  }

  .check-copy strong {
    color: var(--ff-text-primary);
  }

  .offset-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .offset-chip {
    font-size: 0.76rem;
    padding: 2px 7px;
    border-radius: 4px;
    background: color-mix(in srgb, var(--ff-danger) 14%, transparent);
    color: var(--ff-danger);
  }

  .recommendation-box {
    font-size: 0.8rem;
    color: var(--ff-text-secondary);
    padding: 8px 10px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-elevated);
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }

  .table-wrap {
    overflow-x: auto;
  }

  .entries-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.8rem;
  }

  .entries-table th,
  .entries-table td {
    text-align: left;
    padding: 6px 8px;
    border-bottom: 1px solid var(--ff-border);
    color: var(--ff-text-secondary);
  }

  .entries-table th {
    color: var(--ff-text-muted);
    font-weight: 600;
  }
</style>
