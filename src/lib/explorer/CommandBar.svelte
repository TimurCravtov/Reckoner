<script lang="ts">
  import Icon from '../ui/Icon.svelte'
  import type { Items } from '../ui/Menu.svelte'
  import { askDelete, newFolder, showMenu, sortMenu, startRename, viewMenu } from './actions.svelte'
  import { extract, extractChosen, isZip } from './jobs.svelte'
  import { isPage } from './places'
  import type { View } from './view.svelte'

  let { view }: { view: View } = $props()

  function drop(e: MouseEvent, items: Items) {
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect()
    showMenu({ x: box.left, y: box.bottom + 4 }, items)
  }
</script>

<div class="bar" role="toolbar" aria-label="Commands">
  {#if view.zip}
    <button onclick={() => extract(view.zip!, true)}><span class="accent"><Icon name="extract" size={18} /></span> <span class="word">Extract all</span></button>
    <button disabled={!view.chosen.length} onclick={() => extractChosen(view)}>Extract selected</button>
  {:else}
    <button title="New folder (Ctrl+Shift+N)" disabled={isPage(view.path)} onclick={newFolder}>
      <span class="accent"><Icon name="add" size={18} /></span> <span class="word">New folder</span>
    </button>
    <span class="line"></span>
    <button title="Rename (F2)" aria-label="Rename" disabled={!view.selection} onclick={() => startRename()}><Icon name="rename" size={18} /></button>
    <button title="Delete (Del)" aria-label="Delete" disabled={!view.chosen.length} onclick={() => askDelete()}><Icon name="delete" size={18} /></button>
    {#if view.selection && isZip(view.selection)}
      <button onclick={() => extract(view.selection!.path, true)}><span class="accent"><Icon name="extract" size={18} /></span> <span class="word">Extract</span></button>
    {/if}
  {/if}
  <span class="line"></span>
  <button onclick={(e) => drop(e, sortMenu(view))}><Icon name="sort" size={18} /> <span class="word">Sort</span> <Icon name="chevronDown" size={12} /></button>
  <button onclick={(e) => drop(e, viewMenu(view))}><Icon name="view" size={18} /> <span class="word">View</span> <Icon name="chevronDown" size={12} /></button>
</div>

<style>
  .bar {
    display: flex;
    flex: none;
    align-items: center;
    gap: 4px;
    padding: 4px 10px 6px;
    border-bottom: 1px solid var(--line);
    background: var(--panel);
  }
  button {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 34px;
    padding: 0 10px;
  }
  .accent {
    display: grid;
    color: var(--accent);
  }
  .line {
    width: 1px;
    height: 22px;
    margin: 0 4px;
    background: var(--line);
  }
  @container pane (max-width: 480px) {
    .word {
      display: none;
    }
  }
</style>
