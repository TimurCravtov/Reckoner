<script lang="ts">
  import Icon from '../ui/Icon.svelte'
  import { settings } from '../settings/settings.svelte'
  import { explorer } from './explorer.svelte'
  import { crumbs, parent } from './paths'

  let { onnewfolder }: { onnewfolder: () => void } = $props()

  const up = $derived(explorer.path ? parent(explorer.path) : null)
  let trail = $state<HTMLElement>()

  // Keep the open folder in sight when the way to it is longer than the bar.
  $effect(() => {
    void explorer.path
    if (trail) trail.scrollLeft = trail.scrollWidth
  })
</script>

<header>
  <div class="group">
    <button title="Back" aria-label="Back" disabled={explorer.index === 0} onclick={() => history.back()}><Icon name="back" /></button>
    <button title="Forward" aria-label="Forward" disabled={explorer.index === explorer.last} onclick={() => history.forward()}><Icon name="forward" /></button>
    <button title="Up" aria-label="Up" disabled={!up} onclick={() => up && explorer.go(up)}><Icon name="up" /></button>
  </div>

  <div class="trail" bind:this={trail}>
    {#each explorer.path ? crumbs(explorer.path) : [] as crumb (crumb.path)}
      <button onclick={() => explorer.go(crumb.path)}>{crumb.name}</button>
    {/each}
  </div>

  <div class="group">
    <button title="Refresh" aria-label="Refresh" onclick={() => explorer.refresh()}><Icon name="refresh" /></button>
    <button title="New folder" aria-label="New folder" onclick={onnewfolder}><Icon name="newFolder" /></button>
    <button title="Show hidden files" aria-label="Show hidden files" aria-pressed={settings.showHidden} onclick={() => (settings.showHidden = !settings.showHidden)}><Icon name="eye" /></button>
    <button title="Light or dark" aria-label="Light or dark" onclick={() => (settings.theme = settings.theme === 'dark' ? 'light' : 'dark')}><Icon name="theme" /></button>
  </div>
</header>

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 8px;
    border-bottom: 1px solid var(--line);
    background: var(--panel);
  }
  .group {
    display: flex;
    gap: 2px;
  }
  .group button {
    display: grid;
    place-items: center;
    border-color: transparent;
    background: none;
  }
  .group button[aria-pressed='true'] {
    background: var(--selected);
  }
  .trail {
    display: flex;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .trail button {
    flex: none;
    border-color: transparent;
    background: none;
    white-space: nowrap;
  }
  .trail button:not(:last-child)::after {
    content: '›';
    margin-left: 10px;
    color: var(--muted);
  }
  /* The way to the folder gets a line of its own on a phone. */
  @media (max-width: 640px) {
    header {
      justify-content: space-between;
    }
    .trail {
      order: 1;
      flex-basis: 100%;
    }
  }
</style>
