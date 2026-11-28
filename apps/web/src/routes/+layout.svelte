<script lang="ts">
  import type { Snippet } from 'svelte';
  import '$lib/theme/theme.css';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import StudioRail from '$lib/components/navigation/StudioRail.svelte';
  import StudioAppBar from '$lib/components/navigation/StudioAppBar.svelte';
  import CommandPalette from '$lib/components/palette/CommandPalette.svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();
</script>

<div class="app-layout">
  <!-- 14-Studio Sidebar / Rail -->
  <StudioRail />

  <!-- Main Content Area with Top App Bar -->
  <div class="app-viewport" class:rail-collapsed={navigation.isRailCollapsed}>
    <StudioAppBar />

    <main class="app-main">
      {@render children()}
    </main>
  </div>

  <!-- Global Ctrl+K Command Palette Modal -->
  <CommandPalette />
</div>

<style>
  .app-layout {
    display: flex;
    min-height: 100vh;
    background-color: var(--ff-bg);
  }

  .app-viewport {
    flex: 1;
    display: flex;
    flex-direction: column;
    margin-left: 240px;
    min-height: 100vh;
    transition: margin-left var(--ff-transition-speed) var(--ff-ease);
  }

  .app-viewport.rail-collapsed {
    margin-left: 72px;
  }

  .app-main {
    flex: 1;
    margin-top: 64px;
    padding: 32px;
    display: flex;
    flex-direction: column;
    max-width: 1400px;
    width: 100%;
    margin-left: auto;
    margin-right: auto;
  }

  @media (max-width: 768px) {
    .app-viewport {
      margin-left: 0 !important;
    }

    .app-main {
      padding: 16px;
    }
  }
</style>
