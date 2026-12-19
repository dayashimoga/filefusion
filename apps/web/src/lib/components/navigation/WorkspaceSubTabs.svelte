<!--
  @file WorkspaceSubTabs.svelte
  Contextual sub-tab pills inside grouped workspaces (Transform, Media Studio, Workflows & Vault).
-->
<script lang="ts">
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { getStudio, getWorkspaceForStudio } from '$lib/navigation/studios';

  const group = $derived(getWorkspaceForStudio(navigation.activeStudioId));
</script>

{#if !navigation.isPreviewActive && group.members.length > 1}
  <div class="subtab-bar" role="tablist" aria-label={`${group.label} sub-studios`}>
    {#each group.members as id (id)}
      {@const info = getStudio(id)}
      <button
        type="button"
        role="tab"
        aria-selected={navigation.activeStudioId === id}
        class="subtab"
        class:active={navigation.activeStudioId === id}
        onclick={() => navigation.selectStudio(id)}
      >
        {info.shortName}
      </button>
    {/each}
  </div>
{/if}

<style>
  .subtab-bar {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    margin-bottom: 14px;
  }

  .subtab {
    padding: 6px 14px;
    border-radius: var(--ff-radius-full);
    border: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
    color: var(--ff-text-secondary);
    font-size: 0.78rem;
    font-weight: 600;
    cursor: pointer;
  }

  .subtab.active {
    border-color: var(--ff-primary);
    color: #020617;
    background: var(--ff-primary);
  }
</style>
