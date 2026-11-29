<!--
  @file WorkflowsStudio.svelte
  Studio container for the Visual Workflow Canvas (`FR-WFL-002`, `UC-013`).
-->
<script lang="ts">
  import WorkflowCanvas from '../workflow/WorkflowCanvas.svelte';
</script>

<div class="workflows-studio-view">
  <WorkflowCanvas />
</div>

<style>
  .workflows-studio-view {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
  }
</style>
