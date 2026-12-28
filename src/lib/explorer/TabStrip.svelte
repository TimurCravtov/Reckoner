<script lang="ts">
  // The tabs of one pane, right above it. What is left of the line drags the window.
  import { flip } from 'svelte/animate'
  import { cubicOut } from 'svelte/easing'
  import { fade } from 'svelte/transition'
  import FileIcon from '../ui/FileIcon.svelte'
  import Icon from '../ui/Icon.svelte'
  import { grow, time } from '../ui/motion'
  import { showMenu } from './actions.svelte'
  import { explorer } from './explorer.svelte'
  import { HOME, nameOf } from './places'
  import { startTabDrag, tabDrag } from './tabDrag.svelte'
  import type { View } from './view.svelte'

  interface Props {
    tabs: View[]
    shown: View
    /** The place of its pane. */
    pane: number
    split: boolean
    /** Leaves room for the window's buttons. */
    corner: boolean
  }

  let { tabs, shown, pane, split, corner }: Props = $props()

  const alone = $derived(split && tabs.length === 1)
  const name = (tab: View) => nameOf(tab.path)

  /** Where a dragged tab would come in this line, if it is over it. */
  const mark = $derived(tabDrag.drop && 'at' in tabDrag.drop && tabDrag.drop.pane === pane ? tabDrag.drop.at : -1)

  /** Narrower than this a tab's name cannot be read: the line scrolls instead, and a list of all of them comes up. */
  const NARROWEST = 120
  let width = $state(0)
  const crowded = $derived(tabs.length * NARROWEST > width)

  // The line fades out on a side that has more tabs to scroll to.
  let line = $state<HTMLElement>()
  let left = $state(false)
  let right = $state(false)

  function edges() {
    if (!line) return
    left = line.scrollLeft > 1
    right = line.scrollLeft + line.clientWidth < line.scrollWidth - 1
  }

  $effect(() => {
    void [width, tabs.length, shown]
    edges()
  })

  const inSight = (shows: boolean) => (node: HTMLElement) => {
    void width
    if (shows) sight(node)
  }
  const sight = (node: Element) => node.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: time(1) ? 'smooth' : 'auto' })

  function list(e: MouseEvent) {
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect()
    showMenu({ x: box.left, y: box.bottom + 4 }, tabs.map((tab) => ({ label: name(tab), checked: tab === shown, action: () => explorer.pick(tab.id) })))
  }

  function menu(e: MouseEvent, tab: View) {
    e.preventDefault()
    e.stopPropagation()
    showMenu(e, [
      { label: alone ? 'Leave split view' : 'Move to split view', hint: 'Alt+click', action: () => explorer.toggleSplit(tab.id) },
      { label: 'Duplicate tab', action: () => explorer.openTab(tab.path) },
      'line',
      { label: 'Close tab', hint: 'Ctrl+W', action: () => explorer.closeTab(tab.id) },
    ])
  }
</script>

<div class={['strip', { corner }]} data-tauri-drag-region>
  <div class={['tabs', { left, right }]} role="tablist" bind:this={line} bind:clientWidth={width} onscroll={edges} onwheel={(e) => (e.currentTarget.scrollLeft += e.deltaY || e.deltaX)}>
    {#each tabs as tab, i (tab.id)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class={['tab', { shown: tab === shown, dragged: tab.id === tabDrag.id, before: mark === i, after: mark === tabs.length && i === tabs.length - 1 }]}
        style:min-width="{NARROWEST}px"
        {@attach inSight(tab === shown)}
        onpointerdown={(e) => (e.target as Element).closest('.shut') || startTabDrag(e, tab.id, name(tab))}
        in:grow={{ basis: 210, least: NARROWEST }}
        out:fade={{ duration: time(120) }}
        animate:flip={{ duration: time(200), easing: cubicOut }}
        onintroend={(e) => (sight(e.currentTarget), edges())}
        onmousedown={(e) => e.button === 1 && e.preventDefault() /* the wheel would scroll the line instead of closing */}
        onauxclick={(e) => e.button === 1 && explorer.closeTab(tab.id)}
        oncontextmenu={(e) => menu(e, tab)}
      >
        <button
          class="name"
          role="tab"
          title={`${tab.path || 'Home'}\nAlt + click: ${alone ? 'leave split view' : 'split view'}`}
          aria-selected={tab === shown}
          onclick={(e) => (e.altKey ? explorer.toggleSplit(tab.id) : explorer.pick(tab.id))}
        >
          <FileIcon kind={tab.path === HOME ? 'home' : 'folder'} />
          <span>{name(tab)}</span>
        </button>
        <button class="small shut" title="Close tab" aria-label="Close tab" onclick={() => explorer.closeTab(tab.id)}><Icon name="close" size={14} /></button>
      </div>
    {/each}
  </div>
  {#if crowded}<button class="small plus" title="All tabs" aria-label="All tabs" onclick={list}><Icon name="chevronDown" /></button>{/if}
  <button class="small plus" title="New tab (Ctrl+T)" aria-label="New tab" onclick={() => explorer.openTab()}><Icon name="plus" /></button>
  <div class="space" data-tauri-drag-region></div>
</div>

<style>
  .strip {
    display: flex;
    flex: none;
    height: 38px;
    padding: 6px 0 0 8px;
  }
  .corner {
    padding-right: 138px;
  }
  .tabs {
    display: flex;
    gap: 2px;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
    /* The tab brought into sight stops short of the fade. */
    scroll-padding-inline: 48px;
    --left: #000;
    --right: #000;
    mask-image: linear-gradient(90deg, var(--left), #000 48px, #000 calc(100% - 48px), var(--right));
  }
  .tabs.left {
    --left: transparent;
  }
  .tabs.right {
    --right: transparent;
  }
  .tab {
    position: relative;
    display: flex;
    flex: 0 1 210px;
    align-items: center;
    width: 210px;
    padding-right: 5px;
    border-radius: 8px 8px 0 0;
    color: var(--muted);
    transition: background 140ms ease, color 140ms ease, opacity 140ms ease;
  }
  .tab:hover {
    background: var(--hover);
  }
  .tab.shown {
    background: var(--panel);
    color: var(--text);
  }
  .tab.dragged {
    opacity: 0.4;
  }
  /* Where the tab in hand would come. */
  .tab.before::before,
  .tab.after::before {
    position: absolute;
    top: 4px;
    bottom: 4px;
    left: -1px;
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
    content: '';
    animation: mark 140ms ease-out;
  }
  .tab.after::before {
    right: 0;
    left: auto;
  }
  @keyframes mark {
    from {
      opacity: 0;
      scale: 1 0.2;
    }
  }
  .name {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 8px;
    min-width: 0;
    height: 100%;
    padding: 0 4px 0 10px;
  }
  .name:enabled:hover {
    background: none;
  }
  .name :global(svg) {
    flex: none;
  }
  .name span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .small {
    display: grid;
    flex: none;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
  }
  /* Only where it is needed, so that the name has the room. */
  .shut {
    display: none;
  }
  .tab.shown .shut,
  .tab:hover .shut {
    display: grid;
  }
  .plus {
    align-self: center;
    width: 28px;
    height: 26px;
    margin-left: 4px;
  }
  .space {
    flex: 1;
  }
</style>
