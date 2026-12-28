<script lang="ts">
  import FileIcon from '../ui/FileIcon.svelte'
  import Icon from '../ui/Icon.svelte'
  import { explorer } from './explorer.svelte'
  import { crumbs, parent } from './paths'

  const tab = $derived(explorer.tab)
  const up = $derived(explorer.path ? parent(explorer.path) : null)
  const trail = $derived(explorer.path ? crumbs(explorer.path) : [])

  /** The text of the address while it is being typed. */
  let typed = $state<string | null>(null)
  let search: HTMLInputElement
  let way = $state<HTMLElement>()

  export const editAddress = () => (typed = explorer.path)
  export const focusSearch = () => search.focus()

  // Keep the open folder in sight when the way to it is longer than the bar.
  $effect(() => {
    void explorer.path
    if (way) way.scrollLeft = way.scrollWidth
  })

  function submit(e: KeyboardEvent) {
    if (e.key === 'Escape') typed = null
    if (e.key !== 'Enter' || typed === null) return
    let path = typed.trim().replace(/^"|"$/g, '')
    if (/^[A-Za-z]:$/.test(path)) path += '\\'
    typed = null
    if (/^([A-Za-z]:[\\/]|\\\\|\/)/.test(path)) explorer.go(path)
    else explorer.error = 'Type a full path, such as C:\\Users.'
  }

  function focused(node: HTMLInputElement) {
    node.focus()
    node.select()
  }
</script>

<div class="row">
  <button title="Back (Alt+Left)" aria-label="Back" disabled={!tab?.at} onclick={() => explorer.back()}><Icon name="back" /></button>
  <button title="Forward (Alt+Right)" aria-label="Forward" disabled={!tab || tab.at >= tab.history.length - 1} onclick={() => explorer.forward()}><Icon name="forward" /></button>
  <button title="Up (Alt+Up)" aria-label="Up" disabled={!up} onclick={() => up && explorer.go(up)}><Icon name="up" /></button>
  <button title="Refresh (F5)" aria-label="Refresh" onclick={() => explorer.refresh()}><Icon name="refresh" /></button>

  <div class="field address">
    {#if typed !== null}
      <input aria-label="Address" spellcheck="false" bind:value={typed} {@attach focused} onkeydown={submit} onblur={() => (typed = null)} />
    {:else}
      <div class="way" bind:this={way}>
        <span class="start"><FileIcon kind="computer" /></span>
        {#each trail as crumb (crumb.path)}
          <span class="between"><Icon name="chevron" size={12} /></span>
          <button onclick={() => explorer.go(crumb.path)}>{crumb.name}</button>
        {/each}
        <button class="blank" aria-label="Type a path (Ctrl+L)" onclick={editAddress}></button>
      </div>
    {/if}
  </div>

  <div class="field search">
    <input
      bind:this={search}
      bind:value={explorer.query}
      aria-label="Search this folder"
      placeholder="Search {trail.at(-1)?.name ?? ''}"
      spellcheck="false"
      onkeydown={(e) => e.key === 'Escape' && ((explorer.query = ''), search.blur())}
    />
    <Icon name="search" size={14} />
  </div>
</div>

<style>
  .row {
    display: flex;
    flex: none;
    align-items: center;
    gap: 4px;
    padding: 6px 8px;
    background: var(--panel);
  }
  .row > button {
    display: grid;
    flex: none;
    place-items: center;
    width: 34px;
    height: 32px;
  }
  .field {
    display: flex;
    align-items: center;
    height: 32px;
    border: 1px solid var(--line);
    border-bottom-color: var(--muted);
    border-radius: 5px;
    background: var(--field);
  }
  .field:focus-within {
    border-bottom: 2px solid var(--accent);
  }
  .address {
    flex: 1;
    min-width: 0;
    margin-left: 4px;
  }
  .search {
    width: 220px;
    padding-right: 10px;
    color: var(--muted);
  }
  input {
    width: 100%;
    min-width: 0;
    padding: 0 10px;
    border: none;
    background: none;
    color: var(--text);
    outline: none;
  }
  .way {
    display: flex;
    flex: 1;
    align-items: center;
    height: 100%;
    overflow-x: auto;
    scrollbar-width: none;
    padding-left: 8px;
  }
  .way button {
    flex: none;
    height: 24px;
    white-space: nowrap;
  }
  .way .blank {
    flex: 1;
    min-width: 30px;
    cursor: text;
  }
  .way .blank:hover {
    background: none;
  }
  .start,
  .between {
    display: grid;
    flex: none;
    color: var(--muted);
  }
</style>
