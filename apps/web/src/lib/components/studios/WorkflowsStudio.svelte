<!--
  @file WorkflowsStudio.svelte
  Studio container for Workflows & Vault (`18.2.2`):
  surfaces inline Vault/Security/Intelligence telemetry above the Visual DAG canvas
  with 1-click navigation to Privacy Vault (.ffenc), BLAKE3/Entropy/Spoof Inspector,
  and File Repair.
-->
<script lang="ts">
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { batchQueue } from '$lib/components/batch/batch_queue.svelte';
  import WorkflowCanvas from '../workflow/WorkflowCanvas.svelte';
</script>

<div class="workflows-studio-view">
  <section class="vault-telemetry-strip" aria-label="Workflows and Vault Telemetry">
    <button type="button" class="vault-tile" onclick={() => navigation.selectStudio('archive')}>
      <span class="tile-label">Privacy Vault</span>
      <strong>.ffenc / AES-256-GCM</strong>
      <small>Argon2id + bomb quarantine</small>
    </button>
    <button type="button" class="vault-tile" onclick={() => navigation.selectStudio('intelligence')}>
      <span class="tile-label">Integrity Inspector</span>
      <strong>BLAKE3 &amp; Entropy</strong>
      <small>Spoof check + magic hex</small>
    </button>
    <button type="button" class="vault-tile" onclick={() => navigation.selectStudio('repair')}>
      <span class="tile-label">File Repair</span>
      <strong>Header Diagnosis</strong>
      <small>ZIP / PDF / ISO BMFF</small>
    </button>
    <button type="button" class="vault-tile" onclick={() => navigation.selectStudio('history')}>
      <span class="tile-label">Active Queue</span>
      <strong>{batchQueue.runningCount + batchQueue.queuedCount} Live &bull; {batchQueue.completedCount} Done</strong>
      <small>100% offline execution</small>
    </button>
  </section>

  <WorkflowCanvas />
</div>

<style>
  .workflows-studio-view {
    display: flex;
    flex-direction: column;
    gap: 14px;
    height: 100%;
    width: 100%;
  }

  .vault-telemetry-strip {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
  }

  @media (max-width: 900px) {
    .vault-telemetry-strip {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (max-width: 520px) {
    .vault-telemetry-strip {
      grid-template-columns: 1fr;
    }
  }

  .vault-tile {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 12px 14px;
    border-radius: var(--ff-radius-md);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    box-shadow: var(--ff-specular-top);
    color: var(--ff-text-primary);
    text-align: left;
    cursor: pointer;
    transition: border-color var(--ff-transition-speed) var(--ff-ease);
  }

  .vault-tile:hover {
    border-color: var(--ff-primary);
  }

  .tile-label {
    font-size: 0.68rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--ff-primary);
    font-weight: 700;
  }

  .vault-tile strong {
    font-size: 0.88rem;
  }

  .vault-tile small {
    font-size: 0.72rem;
    color: var(--ff-text-muted);
  }
</style>
