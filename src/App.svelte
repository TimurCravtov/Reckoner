<script lang="ts">
  import { onMount } from 'svelte'
  import logo from './assets/logo.svg'
  import { places as loadPlaces, type Place } from './lib/backend/files'
  import { actions, askDelete, confirmDelete, newFolder, startRename } from './lib/explorer/actions.svelte'
  import { explorer } from './lib/explorer/explorer.svelte'
  import NavPane from './lib/explorer/NavPane.svelte'
  import Pane from './lib/explorer/Pane.svelte'
  import TabGhost from './lib/explorer/TabGhost.svelte'
  import { parent } from './lib/explorer/paths'
  import { android } from './lib/platform/android'
  import { isAndroid } from './lib/platform/platform'
  import { settings } from './lib/settings/settings.svelte'
  import Dialog from './lib/ui/Dialog.svelte'
  import Menu from './lib/ui/Menu.svelte'
  import Splitter from './lib/ui/Splitter.svelte'
  import WindowButtons from './lib/ui/WindowButtons.svelte'

  let places = $state<Place[]>([])
  let access = $state(android?.hasAccess() ?? true)
  let failed = $state('')

  async function start() {
    try {
      places = await loadPlaces()
      if (!places[0]) return
      explorer.home = places[0].path
      explorer.openTab()
    } catch (e) {
      failed = String(e)
    }
  }

  onMount(() => {
    if (access) start()
  })

  // Back from somewhere else: the folder may have changed. (Or, on a phone, access was just granted.)
  function returned() {
    if (document.visibilityState !== 'visible') return
    if (!access && android?.hasAccess()) {
      access = true
      start()
    } else if (access && !explorer.panes.some((pane) => pane.view.renaming)) explorer.refresh()
  }

  /** Moves the selection; in the grid, up and down go a whole line. */
  function step(key: string) {
    const view = explorer.active
    if (!view) return
    const list = view.shown
    const tiles = [...document.querySelectorAll<HTMLElement>('.pane.active .rows > [role=row]')]
    const line = view.layout === 'grid' ? tiles.filter((t) => t.offsetTop === tiles[0]?.offsetTop).length : 1
    const at = list.findIndex((e) => e.path === view.selected)
    const by: Record<string, number> = { ArrowUp: -line, ArrowDown: line, ArrowLeft: -1, ArrowRight: 1, Home: -list.length, End: list.length }
    const next = at < 0 ? 0 : Math.min(list.length - 1, Math.max(0, at + by[key]!))
    view.selected = list[next]?.path ?? null
  }

  function shortcut(e: KeyboardEvent): (() => unknown) | undefined {
    const view = explorer.active
    if (!view) return
    const address = () => (view.typed = view.path)
    const search = () => document.querySelector<HTMLInputElement>('.pane.active .search input')?.focus()
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key
    if (e.altKey) {
      const up = () => parent(view.path) && view.go(parent(view.path)!)
      return { ArrowLeft: () => view.back(), ArrowRight: () => view.forward(), ArrowUp: up, d: address }[key]
    }
    if (e.ctrlKey && e.shiftKey && key === 'n') return newFolder
    if (e.ctrlKey) {
      return {
        t: () => explorer.openTab(),
        w: () => explorer.closeTab(view.id),
        Tab: () => explorer.step(e.shiftKey ? -1 : 1),
        l: address,
        f: search,
        r: () => explorer.refresh(),
      }[key]
    }
    if (key === 'F5') return () => explorer.refresh()
    if (key === 'F3') return search
    if (key === 'F2') return () => startRename()
    if (key === 'Delete') return () => askDelete()
    if (key === 'Backspace') return () => view.back()
    if (key === 'Escape') return () => (view.selected = null)
    // A button that has the focus is pressed by Enter itself.
    if (key === 'Enter' && !(e.target instanceof HTMLButtonElement)) return () => view.selection && view.open(view.selection)
    if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(key)) return () => step(key)
  }

  function keydown(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || actions.deleting || actions.menu) return
    const run = shortcut(e)
    if (!run) return
    e.preventDefault()
    run()
  }

  // The side buttons of a mouse.
  function mouse(e: MouseEvent) {
    if (e.button === 3) explorer.active?.back()
    if (e.button === 4) explorer.active?.forward()
  }
</script>

<svelte:window onkeydown={keydown} onmouseup={mouse} oncontextmenu={(e) => e.target instanceof HTMLInputElement || e.preventDefault()} />
<svelte:document onvisibilitychange={returned} />

{#if !isAndroid}<WindowButtons />{/if}

{#if !access}
  <main class="center">
    <h1>Reckoner needs access to your files</h1>
    <p>Allow "All files access" on the next screen, then come back.</p>
    <button onclick={() => android?.askAccess()}>Allow access</button>
  </main>
{:else}
  <div class="window">
    <aside style:width="{settings.navWidth}px">
      <div class="brand" data-tauri-drag-region><img src={logo} alt="" /> Reckoner</div>
      <NavPane {places} />
    </aside>
    <Splitter width={settings.navWidth} side="left" onresize={(width) => (settings.navWidth = width)} />
    <main>
      {#if failed}<p class="center" role="alert">{failed}</p>{/if}
      {#each explorer.panes as { key, ...pane }, i (key)}
        <Pane index={i} {...pane} split={explorer.panes.length > 1} corner={i === explorer.panes.length - 1} />
      {/each}
    </main>
  </div>
{/if}

<TabGhost />

{#if actions.menu}
  <Menu {...actions.menu} onclose={() => (actions.menu = null)} />
{/if}

{#if actions.deleting}
  <Dialog
    title={isAndroid ? 'Delete for good?' : 'Move to the recycle bin?'}
    text={isAndroid ? `${actions.deleting.name} cannot be brought back.` : actions.deleting.name}
    confirm="Delete"
    onconfirm={confirmDelete}
    oncancel={() => (actions.deleting = null)}
  />
{/if}

<style>
  /* A narrow window keeps the sidebar as a line of icons. */
  @media (max-width: 760px) {
    aside {
      width: 52px !important;
    }
    .brand {
      font-size: 0;
    }
    .window > :global([role='separator']) {
      display: none;
    }
    .window {
      padding-left: 0;
    }
  }
  .window {
    display: flex;
    flex: 1;
    min-height: 0;
    padding: 0 8px 8px 0;
  }
  aside {
    display: flex;
    flex: none;
    flex-direction: column;
    min-height: 0;
  }
  .brand {
    display: flex;
    flex: none;
    align-items: center;
    gap: 10px;
    height: 38px;
    padding-left: 16px;
    font-weight: 600;
  }
  .brand img {
    width: 18px;
    height: 18px;
    pointer-events: none;
  }
  main {
    display: flex;
    flex: 1;
    gap: 8px;
    min-width: 0;
  }
  .center {
    display: grid;
    flex: 1;
    place-content: center;
    justify-items: center;
    padding: 24px;
    text-align: center;
  }
</style>
