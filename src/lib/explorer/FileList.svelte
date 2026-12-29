<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { flip } from 'svelte/animate'
  import { cubicOut } from 'svelte/easing'
  import type { Entry } from '../backend/files'
  import { isAndroid } from '../platform/platform'
  import { preview } from '../preview/preview.svelte'
  import { settings, type Column } from '../settings/settings.svelte'
  import Icon from '../ui/Icon.svelte'
  import { time } from '../ui/motion'
  import { moved, reorder } from '../ui/reorder'
  import { chosenMenu, entryMenu, folderMenu, showMenu, zoom } from './actions.svelte'
  import { apps } from './apps.svelte'
  import { BoxSelect } from './boxSelect.svelte'
  import type { Box } from './picking'
  import { explorer } from './explorer.svelte'
  import { folderSizes } from './folderSizes.svelte'
  import { Glide } from './glide'
  import { isZip } from './jobs.svelte'
  import { date, size, typeName } from './format'
  import EntryIcon from './EntryIcon.svelte'
  import { parent } from './paths'
  import NameInput from './NameInput.svelte'
  import type { View } from './view.svelte'
  import { textSize } from './zoom'

  let { view }: { view: View } = $props()

  const LABELS: Record<Column, string> = { name: 'Name', modified: 'Date modified', type: 'Type', size: 'Size' }
  const WIDTHS: Record<Column, [number, number]> = { name: [140, 0], modified: [70, 140], type: [60, 130], size: [56, 90] }

  /** Below these widths of the list a column gives its room to the names. */
  const NEEDS: Record<Column, number> = { name: 0, modified: 400, type: 540, size: 300 }
  let width = $state(Infinity)
  const scale = $derived(settings.zoom[view.layout])
  /** Columns widen with their text, but do not get narrower than usual. */
  const wider = $derived(Math.max(1, scale))
  const columns = $derived(settings.columns.filter((c) => width >= NEEDS[c] * wider))

  /** Entries slide to their new places, unless there are so many that it would stutter. */
  const slide = $derived({ duration: view.shown.length > 300 ? 0 : time(200), easing: cubicOut })

  const swap = (from: number, to: number) => (settings.columns = moved(settings.columns, from, to))

  const template = $derived(columns.map((c) => `minmax(${WIDTHS[c][0] * wider}px, ${WIDTHS[c][1] ? `${WIDTHS[c][1] * wider}px` : '1fr'})`).join(' '))

  function cell(entry: Entry, column: Column) {
    if (column === 'modified') return date(entry.modified)
    if (column === 'type') return typeName(entry.name, entry.isDir)
    return entry.isDir ? folderSizes.text(entry.path) || (settings.folderSizes ? '…' : '') : size(entry.size)
  }

  $effect(() => {
    if (!settings.folderSizes) return
    const stops = view.shown.filter((e) => e.isDir).map((e) => folderSizes.want(e.path))
    return () => stops.forEach((stop) => stop())
  })

  $effect(() => {
    for (const entry of view.shown) if (!entry.isDir) apps.want(entry.name)
  })

  /** The entry that the first of several quick clicks was on. */
  let clicked = ''

  // A click selects and a double click opens. A tap on a phone opens.
  function click(entry: Entry, e: MouseEvent) {
    e.stopPropagation()
    if (e.detail <= 1) clicked = entry.path
    // The first click opened this folder, and the next one was not meant for what has come up under the pointer.
    if (clicked !== entry.path) return
    if (e.shiftKey) view.extend(entry.path)
    else if (e.ctrlKey) view.toggle(entry.path)
    else {
      view.selected = entry.path
      if (!isAndroid) preview.ask(entry)
    }
    if (isAndroid) view.open(entry)
  }

  function menu(e: MouseEvent, entry?: Entry) {
    e.preventDefault()
    e.stopPropagation()
    // A right click on something selected is for all that is.
    if (!entry || !view.picked.has(entry.path)) view.selected = entry?.path ?? null
    showMenu(e, !entry ? folderMenu(view) : view.chosen.length > 1 ? chosenMenu(view) : entryMenu(view, entry))
  }

  const drag = new BoxSelect()

  let list: HTMLElement
  let turned = 0
  let pointer: { x: number; y: number } | null = null

  // Ctrl + wheel. A touchpad sends many small turns for one pinch, a wheel one big one.
  function wheel(e: WheelEvent) {
    if (!e.ctrlKey) return
    e.preventDefault()
    if (drag.box) return
    if (Math.sign(e.deltaY) !== Math.sign(turned)) turned = 0
    turned += e.deltaMode ? e.deltaY * 40 : e.deltaY
    if (Math.abs(turned) < 50) return
    pointer = { x: e.clientX, y: e.clientY }
    zoom(view, turned < 0 ? 1 : -1)
    turned = 0
  }

  const glide = new Glide()
  let drawn = ''

  // What is under the pointer, or else at the top, stays at its height while everything grows or shrinks.
  $effect.pre(() => {
    void scale
    const rows = `${view.id} ${view.layout}`
    const same = rows === drawn
    drawn = rows
    // Another tab or layout may have another size, but nothing was zoomed.
    if (!untrack(() => list) || !same) return
    const play = glide.from(list)
    const under = pointer && document.elementFromPoint(pointer.x, pointer.y)?.closest<HTMLElement>('.rows > [role=row]')
    pointer = null
    const { top } = list.getBoundingClientRect()
    const row = under ?? [...list.querySelectorAll<HTMLElement>('.rows > [role=row]')].find((r) => r.getBoundingClientRect().bottom > top)
    const was = row && (under || list.scrollTop) ? row.getBoundingClientRect().top : null
    tick().then(() => {
      if (!list) return
      glide.stop()
      if (row?.isConnected && was !== null) list.scrollTop += row.getBoundingClientRect().top - was
      play()
    })
  })

  // Keeps the entry picked with the keyboard in sight.
  function follow(selected: boolean) {
    return (node: HTMLElement) => {
      if (selected) node.scrollIntoView({ block: 'nearest' })
    }
  }
</script>

{#snippet selecting({ left, top, right, bottom }: Box)}
  <div class="box" style:left="{left}px" style:top="{top}px" style:width="{right - left}px" style:height="{bottom - top}px"></div>
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events (the keys are handled for the whole window, in App.svelte) -->
<div class={['list', view.layout]} role="grid" tabindex="-1" aria-multiselectable="true" bind:this={list} bind:clientWidth={width} style:--columns={template} style:--zoom={scale} style:--text-size="{textSize(view.layout, scale)}px"
  onwheel={wheel}
  onpointerdown={(e) => drag.start(e, e.currentTarget, view)}
  onclick={(e) => e.ctrlKey || e.shiftKey || (view.selected = null)}
  oncontextmenu={(e) => menu(e)}
>
  {#if view.layout === 'details'}
    <div class="head" role="row">
      {#each columns as column (column)}
        <button
          role="columnheader"
          class={column}
          animate:flip={{ duration: time(200), easing: cubicOut }}
          {@attach reorder('column', settings.columns.indexOf(column), swap)}
          onclick={(e) => (e.stopPropagation(), view.sortBy(column))}
        >
          {LABELS[column]}
          {#if view.sortKey === column}<span class={['way', { down: !view.ascending }]}><Icon name="chevronUp" size={12} /></span>{/if}
        </button>
      {/each}
    </div>
  {/if}

  {#key `${view.arrivals} ${view.layout}`}
    <div class={['rows', view.from]}>
      {#each view.shown as entry (entry.path)}
        <div
          class={['row', { selected: view.picked.has(entry.path), hidden: entry.hidden }]}
          role="row"
          tabindex="-1"
          aria-selected={view.picked.has(entry.path)}
          title={view.finding ? entry.path : view.layout === 'grid' ? entry.name : undefined}
          {@attach follow(view.selected === entry.path)}
          onclick={(e) => click(entry, e)}
          ondblclick={() => clicked === entry.path && (preview.cancel(), view.open(entry))}
          animate:flip={slide}
          onmousedown={(e) => e.button === 1 && e.preventDefault()}
          onauxclick={(e) => e.button === 1 && (entry.isDir || (isZip(entry) && !view.zip)) && explorer.openTab(entry.path)}
          oncontextmenu={(e) => menu(e, entry)}
        >
          {#if view.layout === 'grid'}
            <EntryIcon {entry} size={52 * scale} />
            {#if view.renaming === entry.path}<NameInput {view} {entry} />{:else}<span class="name">{entry.name}</span>{/if}
            {#if settings.folderSizes}<span class="note">{cell(entry, 'size')}</span>{/if}
          {:else}
            {#each columns as column (column)}
              {#if column === 'name'}
                <div class="cell name" role="gridcell">
                  <EntryIcon {entry} size={18 * scale} />
                  {#if view.renaming === entry.path}<NameInput {view} {entry} />{:else}<span>{entry.name}</span>{/if}
                  {#if view.finding && parent(entry.path) !== view.path}<span class="where">{parent(entry.path)}</span>{/if}
                </div>
              {:else}
                <div class={['cell', column]} role="gridcell">{cell(entry, column)}</div>
              {/if}
            {/each}
          {/if}
        </div>
      {/each}
    </div>
  {/key}

  {#if drag.box}
    {@render selecting(drag.box)}
  {/if}

  {#if !view.loading && !view.searching && !view.error && !view.shown.length}
    <p>{view.query ? 'No items match your search.' : 'This folder is empty.'}</p>
  {/if}
</div>

<style>
  .list {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: auto;
    outline: none;
  }
  .box {
    position: absolute;
    border: 1px solid var(--accent);
    border-radius: 3px;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    pointer-events: none;
  }
  .head,
  .details .row {
    display: grid;
    grid-template-columns: var(--columns);
    min-width: min-content;
    padding: 0 8px;
  }
  .head {
    position: sticky;
    top: 0;
    z-index: 1;
    border-bottom: 1px solid var(--line);
    background: var(--bg);
  }
  .head button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 30px;
    border-radius: 0;
    color: var(--muted);
    text-align: left;
  }
  .head button:not(:last-child) {
    border-right-color: var(--line);
  }
  .head button.size {
    justify-content: flex-end;
    gap: 6px;
  }
  .head button:global([data-over]) {
    box-shadow: inset 2px 0 var(--accent);
  }
  .way {
    display: grid;
    transition: rotate 200ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .way.down {
    rotate: 180deg;
  }
  /* A folder comes from the side it was gone to: the right going in, the left going back. */
  .rows {
    --x: 0;
    --y: 8px;
    animation: come 200ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .rows.right {
    --x: 24px;
    --y: 0;
  }
  .rows.left {
    --x: -24px;
    --y: 0;
  }
  @keyframes come {
    from {
      opacity: 0;
      translate: var(--x) var(--y);
    }
  }
  .details .rows {
    padding: 4px 0;
  }
  .row {
    font-size: var(--text-size);
    border: 1px solid transparent;
    border-radius: 6px;
    outline: none;
    transition: background 120ms ease, border-color 120ms ease;
  }
  .details .row {
    height: calc(30px * var(--zoom));
    margin: 0 4px;
    padding: 0 3px;
    align-items: center;
  }
  .row:hover {
    background: var(--hover);
  }
  .row.selected {
    border-color: var(--selected-line);
    background: var(--selected);
  }
  .row.hidden {
    opacity: 0.55;
  }
  .cell {
    overflow: hidden;
    padding: 0 8px;
    color: var(--muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cell.size {
    text-align: right;
  }
  .cell.name {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text);
  }
  .cell.name > span:not(:global(.icon)) {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* Where something found is. It gives way to the name. */
  .cell.name > .where {
    flex: 1 1000 auto;
    color: var(--muted);
    font-size: 0.92em;
    white-space: nowrap;
  }
  .grid .rows {
    display: grid;
    /* Of one width, so that they keep still while the window or a pane is resized. */
    grid-template-columns: repeat(auto-fill, calc(60px + 52px * var(--zoom)));
    gap: 6px;
    padding: 10px;
  }
  .grid .row {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 10px 4px 6px;
    text-align: center;
  }
  .grid .row > :global(.icon) {
    transition: scale 180ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .grid .row:hover > :global(.icon) {
    scale: 1.07;
  }
  .grid .row:active > :global(.icon) {
    scale: 0.97;
  }
  .note {
    color: var(--muted);
    font-size: 0.92em;
  }
  .grid .name {
    display: -webkit-box;
    overflow: hidden;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  p {
    margin: 24px;
    animation: come 200ms ease-out;
    color: var(--muted);
    text-align: center;
  }
</style>
