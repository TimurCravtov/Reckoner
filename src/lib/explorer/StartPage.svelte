<script lang="ts">
  // The main page: what a new tab starts with, and what is left when the last one is closed.
  // "This PC" is the part of it with the drives.
  import { driveSpace, type Space } from '../backend/files'
  import { isPinned, pin, unpin } from '../home/widgets.svelte'
  import WidgetGrid from '../home/WidgetGrid.svelte'
  import { settings } from '../settings/settings.svelte'
  import FileIcon, { type Kind } from '../ui/FileIcon.svelte'
  import { showMenu } from './actions.svelte'
  import { explorer } from './explorer.svelte'
  import { size } from './format'
  import { grouped, HOME, kindOf, labelOf, nameOf } from './places'
  import type { View } from './view.svelte'

  let { view }: { view: View } = $props()

  const { folders, drives, clouds } = $derived(grouped(explorer.places))
  let spaces = $state<Record<string, Space>>({})

  $effect(() => {
    // Each on its own, as one that is slow or not there must not hold up the others.
    for (const { path } of drives) driveSpace(path).then((space) => (spaces[path] = space), () => {})
  })

  const used = (space: Space) => (space.total ? 1 - space.free / space.total : 0)

  function menu(e: MouseEvent, path: string) {
    e.preventDefault()
    e.stopPropagation()
    showMenu(e, [
      { label: 'Open', action: () => view.go(path) },
      { label: 'Open in new tab', action: () => explorer.openTab(path) },
      { label: 'Open in split view', action: () => explorer.openBeside(path) },
      'line',
      isPinned(path) ? { label: 'Unpin from Home', action: () => unpin(path) } : { label: 'Pin to Home', action: () => pin(path, true) },
    ])
  }
</script>

{#snippet card(i: number, path: string, label: string, kind: Kind, note: string, space?: Space)}
  <button
    class="card"
    style:--i={i}
    title={path}
    onclick={() => view.go(path)}
    onmousedown={(e) => e.button === 1 && e.preventDefault()}
    onauxclick={(e) => e.button === 1 && explorer.openTab(path)}
    oncontextmenu={(e) => menu(e, path)}
  >
    <FileIcon {kind} size={34} />
    <span class="words">
      <span class="label">{label}</span>
      {#if kind === 'drive'}
        <span class="meter"><i class={{ full: space && used(space) > 0.9 }} style:scale="{space ? used(space) : 0} 1"></i></span>
      {/if}
      <span class="note">{note}</span>
    </span>
  </button>
{/snippet}

<div class="page">
  {#if view.path === HOME}
    <WidgetGrid {view} />
    <h2>Folders</h2>
    <div class="cards">
      {#each folders as place, i (place.path)}{@render card(i, place.path, labelOf(place), kindOf(place), place.path)}{/each}
    </div>
  {/if}

  {#if drives.length}
    <h2>Drives</h2>
    <div class="cards">
      {#each drives as drive, i (drive.path)}
        {const space = $derived(spaces[drive.path])}
        {@render card(i, drive.path, labelOf(drive), 'drive', space ? `${size(space.free)} free of ${size(space.total)}` : ' ', space)}
      {/each}
    </div>
  {/if}

  {#if clouds.length}
    <h2>Cloud</h2>
    <div class="cards">
      {#each clouds as place, i (place.path)}{@render card(i, place.path, place.name, kindOf(place), place.path)}{/each}
    </div>
  {/if}

  {#if view.path === HOME && settings.recent.length}
    <h2>Recent <button class="clear" onclick={() => (settings.recent = [])}>Clear</button></h2>
    <div class="cards">
      {#each settings.recent as path, i (path)}{@render card(i, path, nameOf(path), 'folder', path)}{/each}
    </div>
  {/if}
</div>

<style>
  .page {
    flex: 1;
    min-height: 0;
    padding: 8px 20px 24px;
    overflow: auto;
    /* The widgets go by the width, which must not change as they come. */
    scrollbar-gutter: stable;
    animation: come 220ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  @keyframes come {
    from {
      opacity: 0;
      translate: 0 8px;
    }
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    margin: 14px 0 6px;
    font-size: 14px;
    font-weight: 600;
  }
  .clear {
    height: 24px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 400;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 10px;
  }
  .card {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
    min-height: 68px;
    padding: 10px 14px;
    border-color: var(--line);
    border-radius: 10px;
    background: var(--panel);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
    text-align: left;
    animation: arrive 320ms cubic-bezier(0.2, 0.8, 0.2, 1) calc(min(var(--i, 0), 14) * 28ms) backwards;
    transition: translate 160ms ease, box-shadow 160ms ease, border-color 160ms ease, scale 120ms ease;
  }
  .card:enabled:hover {
    border-color: var(--accent);
    background: var(--panel);
    box-shadow: var(--shadow);
    translate: 0 -2px;
  }
  .card :global(svg) {
    flex: none;
    transition: scale 260ms cubic-bezier(0.3, 1.8, 0.5, 1);
  }
  .card:hover :global(svg) {
    scale: 1.1;
  }
  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .label {
    font-size: 13px;
  }
  .label,
  .note {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .note {
    color: var(--muted);
    font-size: 11px;
  }
  .meter {
    height: 6px;
    overflow: hidden;
    border-radius: 3px;
    background: var(--line);
  }
  .meter i {
    display: block;
    height: 100%;
    border-radius: 3px;
    background: var(--accent);
    transform-origin: left;
    transition: scale 600ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .meter i.full {
    background: var(--danger);
  }
</style>
