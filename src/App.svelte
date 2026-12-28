<script lang="ts">
  import { onMount } from 'svelte'
  import { places as loadPlaces, type Place } from './lib/backend/files'
  import { actions, askDelete, confirmDelete, newFolder, startRename } from './lib/explorer/actions.svelte'
  import CommandBar from './lib/explorer/CommandBar.svelte'
  import { explorer } from './lib/explorer/explorer.svelte'
  import FileList from './lib/explorer/FileList.svelte'
  import NavPane from './lib/explorer/NavPane.svelte'
  import NavRow from './lib/explorer/NavRow.svelte'
  import { parent } from './lib/explorer/paths'
  import StatusBar from './lib/explorer/StatusBar.svelte'
  import TitleBar from './lib/explorer/TitleBar.svelte'
  import { android } from './lib/platform/android'
  import { isAndroid } from './lib/platform/platform'
  import { settings } from './lib/settings/settings.svelte'
  import Dialog from './lib/ui/Dialog.svelte'
  import Menu from './lib/ui/Menu.svelte'
  import Splitter from './lib/ui/Splitter.svelte'

  let places = $state<Place[]>([])
  let access = $state(android?.hasAccess() ?? true)
  let navRow = $state<NavRow>()

  const home = $derived(places[0]?.path ?? '')

  async function start() {
    await explorer.run(async () => {
      places = await loadPlaces()
      if (places[0]) await explorer.openTab(places[0].path)
    })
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
    } else if (access && explorer.path && !explorer.renaming) explorer.refresh()
  }

  /** Moves the selection; in the grid, up and down go a whole line. */
  function step(key: string) {
    const list = explorer.shown
    const tiles = [...document.querySelectorAll<HTMLElement>('.rows > [role=row]')]
    const line = settings.view === 'grid' ? tiles.filter((t) => t.offsetTop === tiles[0]?.offsetTop).length : 1
    const at = list.findIndex((e) => e.path === explorer.selected)
    const by: Record<string, number> = { ArrowUp: -line, ArrowDown: line, ArrowLeft: -1, ArrowRight: 1, Home: -list.length, End: list.length }
    const next = at < 0 ? 0 : Math.min(list.length - 1, Math.max(0, at + by[key]!))
    explorer.selected = list[next]?.path ?? null
  }

  function shortcut(e: KeyboardEvent): (() => unknown) | undefined {
    const tab = () => {
      const at = explorer.tabs.findIndex((t) => t.id === explorer.current)
      const by = e.shiftKey ? explorer.tabs.length - 1 : 1
      return explorer.switchTab(explorer.tabs[(at + by) % explorer.tabs.length]!.id)
    }
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key
    if (e.altKey) {
      const up = () => parent(explorer.path) && explorer.go(parent(explorer.path)!)
      return { ArrowLeft: () => explorer.back(), ArrowRight: () => explorer.forward(), ArrowUp: up, d: () => navRow?.editAddress() }[key]
    }
    if (e.ctrlKey && e.shiftKey && key === 'n') return newFolder
    if (e.ctrlKey) {
      return {
        t: () => explorer.openTab(home),
        w: () => explorer.closeTab(explorer.current),
        Tab: tab,
        l: () => navRow?.editAddress(),
        f: () => navRow?.focusSearch(),
        r: () => explorer.refresh(),
      }[key]
    }
    if (key === 'F5') return () => explorer.refresh()
    if (key === 'F3') return () => navRow?.focusSearch()
    if (key === 'F2') return () => startRename()
    if (key === 'Delete') return () => askDelete()
    if (key === 'Backspace') return () => explorer.back()
    if (key === 'Escape') return () => (explorer.selected = null)
    // A button that has the focus is pressed by Enter itself.
    if (key === 'Enter' && !(e.target instanceof HTMLButtonElement)) return () => explorer.selection && explorer.open(explorer.selection)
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
    if (e.button === 3) explorer.back()
    if (e.button === 4) explorer.forward()
  }
</script>

<svelte:window onkeydown={keydown} onmouseup={mouse} oncontextmenu={(e) => e.target instanceof HTMLInputElement || e.preventDefault()} />
<svelte:document onvisibilitychange={returned} />

{#if !isAndroid}<TitleBar {home} />{/if}

{#if !access}
  <main class="center">
    <h1>Reckoner needs access to your files</h1>
    <p>Allow "All files access" on the next screen, then come back.</p>
    <button onclick={() => android?.askAccess()}>Allow access</button>
  </main>
{:else}
  <NavRow bind:this={navRow} />
  <CommandBar />
  <div class="body">
    <div class="nav" style:width="{settings.navWidth}px"><NavPane {places} /></div>
    <Splitter width={settings.navWidth} side="left" onresize={(width) => (settings.navWidth = width)} />
    <main class="card">
      {#if explorer.error}<p class="error" role="alert">{explorer.error}</p>{/if}
      <FileList />
    </main>
  </div>
  <StatusBar />
{/if}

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
  .body {
    display: flex;
    flex: 1;
    min-height: 0;
    padding: 8px 8px 0 0;
  }
  .nav {
    flex: none;
    min-height: 0;
  }
  .card {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--bg);
    box-shadow: var(--shadow);
  }
  .center {
    display: grid;
    flex: 1;
    place-content: center;
    justify-items: center;
    padding: 24px;
    text-align: center;
  }
  .error {
    flex: none;
    margin: 0;
    padding: 8px 14px;
    border-bottom: 1px solid var(--line);
    color: var(--danger);
  }
</style>
