<script lang="ts">
  // The tab in hand, at the pointer.
  import FileIcon from '../ui/FileIcon.svelte'
  import { pop } from '../ui/motion'
  import { tabDrag } from './tabDrag.svelte'
</script>

{#if tabDrag.id}
  <div class="ghost" transition:pop style:translate="{tabDrag.x + 10}px {tabDrag.y + 8}px"><FileIcon kind="folder" /> <span>{tabDrag.name}</span></div>
{/if}

<style>
  div {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 210px;
    height: 32px;
    padding: 0 14px 0 10px;
    border: 1px solid var(--accent);
    border-radius: 8px;
    background: var(--menu);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
    pointer-events: none;
  }
  div :global(svg) {
    flex: none;
  }
  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
