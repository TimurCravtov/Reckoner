<script lang="ts">
  import { onMount } from 'svelte'
  import { places } from './lib/backend/files'
  import { turnIsle } from './lib/backend/isle'
  import { onReveal, takeRevealed } from './lib/backend/reveal'
  import { actions, askDelete, confirmDelete, newFolder, startRename, zoom } from './lib/explorer/actions.svelte'
  import { explorer } from './lib/explorer/explorer.svelte'
  import { act, areReal, copyPaths, isReal, paste, showAll, showProperties } from './lib/explorer/native.svelte'
  import NavPane from './lib/explorer/NavPane.svelte'
  import Pane from './lib/explorer/Pane.svelte'
  import TabGhost from './lib/explorer/TabGhost.svelte'
  import { followIsland, island } from './lib/isle/there.svelte'
  import { android } from './lib/platform/android'
  import { isAndroid } from './lib/platform/platform'
  import { settings } from './lib/settings/settings.svelte'
  import Dialog from './lib/ui/Dialog.svelte'
  import PreviewPanel from './lib/preview/PreviewPanel.svelte'
  import { preview } from './lib/preview/preview.svelte'
  import JobCards from './lib/explorer/JobCards.svelte'
  import Logo from './lib/ui/Logo.svelte'
  import Menu from './lib/ui/Menu.svelte'
  import Splitter from './lib/ui/Splitter.svelte'
  import WindowButtons from './lib/ui/WindowButtons.svelte'

  let access = $state(android?.hasAccess() ?? true)
  let failed = $state('')

  /** A file that another app wants to show. */
  const reveal = () => takeRevealed().then((path) => path && explorer.reveal(path), () => {})

  async function start() {
    explorer.openTab()
    if (!isAndroid) reveal()
    try {
      explorer.places = await places()
    } catch (e) {
      failed = String(e)
    }
  }

  onMount(() => {
    if (access) start()
    if (isAndroid) return
    const unfollow = followIsland()
    const heard = onReveal(reveal)
    return () => {
      unfollow()
      heard.then((stop) => stop(), () => {})
    }
  })

  // Back from somewhere else: the folder may have changed. (Or, on a phone, access was just granted.)
  function returned() {
    if (document.visibilityState !== 'visible') return
    if (!access && android?.hasAccess()) {
      access = true
      start()
    } else if (access && !explorer.panes.some((pane) => pane.view.renaming)) explorer.refresh(false)
  }

  const deletingName = $derived(actions.deleting?.length === 1 ? actions.deleting[0]!.name : `${actions.deleting?.length} items`)

  /** Moves the selection; in the grid, up and down go a whole line. */
  function step(key: string, extend: boolean) {
    const view = explorer.active
    if (!view) return
    const list = view.shown
    const tiles = [...document.querySelectorAll<HTMLElement>('.pane.active .rows > [role=row]')]
    const line = view.layout === 'grid' ? tiles.filter((t) => t.offsetTop === tiles[0]?.offsetTop).length : 1
    const from = view.selected ?? view.chosen.at(-1)?.path
    const at = list.findIndex((e) => e.path === from)
    const by: Record<string, number> = { ArrowUp: -line, ArrowDown: line, ArrowLeft: -1, ArrowRight: 1, Home: -list.length, End: list.length }
    const next = at < 0 ? 0 : Math.min(list.length - 1, Math.max(0, at + by[key]!))
    const path = list[next]?.path ?? null
    if (extend && path) view.extend(path)
    else view.selected = path
  }

  function shortcut(e: KeyboardEvent): (() => unknown) | undefined {
    const view = explorer.active
    if (!view) return
    const address = () => (view.typed = view.path)
    const search = () => document.querySelector<HTMLInputElement>('.pane.active .search input')?.focus()
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key
    if (e.altKey && key === 'Enter') return () => showProperties(view)
    if (e.altKey) {
      return { ArrowLeft: () => view.back(), ArrowRight: () => view.forward(), ArrowUp: () => view.up(), d: address }[key]
    }
    if (e.ctrlKey && e.shiftKey && key === 'n') return newFolder
    if (e.shiftKey && key === 'F10') return () => showAll(view)
    if (e.ctrlKey && !e.altKey && ['c', 'x', 'v'].includes(key)) {
      // Text that is marked in a preview is copied as text.
      if (key === 'v') return isReal(view) && !e.shiftKey ? () => paste(view) : undefined
      if (!areReal(view) || String(getSelection())) return
      return e.shiftKey ? (key === 'c' ? () => copyPaths(view) : undefined) : () => act(view, key === 'x' ? 'cut' : 'copy')
    }
    if (e.ctrlKey) {
      return {
        t: () => explorer.openTab(),
        w: () => explorer.closeTab(view.id),
        Tab: () => explorer.step(e.shiftKey ? -1 : 1),
        a: () => view.pickAll(),
        '+': () => zoom(view, 1),
        '=': () => zoom(view, 1),
        '-': () => zoom(view, -1),
        0: () => zoom(view, 0),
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
    if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(key)) return () => step(key, e.shiftKey)
  }

  const isTyped = (target: EventTarget | null) => target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement

  function keydown(e: KeyboardEvent) {
    if (isTyped(e.target) || actions.deleting || actions.menu) return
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

<svelte:window onkeydown={keydown} onmouseup={mouse} oncontextmenu={(e) => isTyped(e.target) || e.preventDefault()} />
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
      <div class="brand" data-tauri-drag-region><Logo /> <span data-tauri-drag-region>Reckoner</span>
        {#if island.on !== null}
          <button class={['isle', { on: island.on }]} title={island.on ? 'Remove the island' : 'Show the island'} aria-label="Island" aria-pressed={island.on} onclick={() => turnIsle(!island.on)}><i></i></button>
        {/if}
      </div>
      <NavPane />
    </aside>
    <Splitter width={settings.navWidth} side="left" onresize={(width) => (settings.navWidth = width)} />
    <main>
      {#if failed}<p class="center" role="alert">{failed}</p>{/if}
      {#each explorer.panes as { key, ...pane }, i (key)}
        <Pane index={i} {...pane} split={explorer.panes.length > 1} corner={i === explorer.panes.length - 1 && !preview.open} />
      {/each}
    </main>
    {#if preview.open}
      <Splitter width={settings.previewWidth} side="right" most={1000} onresize={(width) => (settings.previewWidth = Math.max(260, width))} />
      <PreviewPanel />
    {/if}
  </div>
{/if}

<TabGhost />
<JobCards />

{#if actions.menu}
  <Menu {...actions.menu} onclose={() => (actions.menu = null)} />
{/if}

{#if actions.deleting}
  <Dialog
    title={isAndroid ? 'Delete for good?' : 'Move to the recycle bin?'}
    text={isAndroid ? `${deletingName} cannot be brought back.` : deletingName}
    confirm="Delete"
    onconfirm={confirmDelete}
    oncancel={() => (actions.deleting = null)}
  />
{/if}

<style>
  /* A narrow window keeps the sidebar as a line of icons. */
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
    padding-left: 14px;
    font-size: 14px;
    font-weight: 600;
  }
  .brand span {
    flex: 1;
  }
  /* A small screen with the island on its edge. */
  .isle {
    display: grid;
    width: 30px;
    height: 26px;
    margin-right: 4px;
    padding: 0;
    color: var(--muted);
    place-items: center;
  }
  .isle i {
    position: relative;
    width: 18px;
    height: 13px;
    border: 1.4px solid currentColor;
    border-radius: 3px;
  }
  .isle i::before {
    position: absolute;
    top: 0;
    left: 50%;
    width: 8px;
    height: 4px;
    border-radius: 0 0 3px 3px;
    background: currentColor;
    content: '';
    scale: 1 0;
    transform-origin: 50% 0;
    transition: scale 260ms cubic-bezier(0.3, 1.8, 0.5, 1);
    translate: -50% 0;
  }
  .isle.on {
    color: var(--accent);
  }
  .isle.on i::before {
    scale: 1;
  }
  .brand > :global(svg) {
    flex: none;
    width: 26px;
    color: var(--logo);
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
  @media (max-width: 760px) {
    aside {
      width: 52px !important;
    }
    .brand {
      padding-left: 13px;
      font-size: 0;
    }
    .isle {
      display: none;
    }
    .window > :global([role='separator']) {
      display: none;
    }
    .window {
      padding-left: 0;
    }
  }
</style>
