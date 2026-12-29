<script lang="ts">
  import FileIcon from '../ui/FileIcon.svelte'
  import Icon from '../ui/Icon.svelte'
  import { time } from '../ui/motion'
  import { explorer } from './explorer.svelte'
  import { crumbs } from './paths'
  import { HOME, isPage, nameOf, SETTINGS, TASKS } from './places'
  import type { View } from './view.svelte'

  let { view }: { view: View } = $props()

  const trail = $derived(isPage(view.path) ? [] : crumbs(view.path))
  let way = $state<HTMLElement>()
  let width = $state(0)
  let cut = $state(false)

  // Keep the open folder in sight when the way to it is longer than the bar.
  $effect(() => {
    void [view.path, width]
    if (!way) return
    way.scrollLeft = way.scrollWidth
    cut = way.scrollWidth > way.clientWidth
  })

  function refresh(e: MouseEvent) {
    const icon = (e.currentTarget as HTMLElement).firstElementChild
    icon?.animate([{ rotate: '0deg' }, { rotate: '360deg' }], { duration: time(500), easing: 'cubic-bezier(0.2, 0.8, 0.2, 1)' })
    explorer.refresh()
  }

  function submit(e: KeyboardEvent) {
    if (e.key === 'Escape') view.typed = null
    if (e.key !== 'Enter' || view.typed === null) return
    let path = view.typed.trim().replace(/^"|"$/g, '')
    if (/^[A-Za-z]:$/.test(path)) path += '\\'
    view.typed = null
    if (/^([A-Za-z]:[\\/]|\\\\|\/)/.test(path)) view.go(path)
    else view.error = 'Type a full path, such as C:\\Users.'
  }

  function focused(node: HTMLInputElement) {
    node.focus()
    node.select()
  }
</script>

<div class="row">
  <button class="back" title="Back (Alt+Left)" aria-label="Back" disabled={!view.at} onclick={() => view.back()}><Icon name="back" /></button>
  <button class="forward" title="Forward (Alt+Right)" aria-label="Forward" disabled={view.at >= view.history.length - 1} onclick={() => view.forward()}><Icon name="forward" /></button>
  <button class="up" title="Up (Alt+Up)" aria-label="Up" disabled={view.above === null} onclick={() => view.up()}><Icon name="up" /></button>
  <button class="refresh" title="Refresh (F5)" aria-label="Refresh" onclick={refresh}><Icon name="refresh" /></button>

  <div class="field address">
    {#if view.typed !== null}
      <input aria-label="Address" spellcheck="false" bind:value={view.typed} {@attach focused} onkeydown={submit} onblur={() => (view.typed = null)} />
    {:else}
      <button class="start" title="Home" aria-label="Home" onclick={() => view.go(HOME)}><FileIcon kind="home" /></button>
      <div class={['way', { cut }]} bind:this={way} bind:clientWidth={width}>
        {#if isPage(view.path)}<span class="here">{nameOf(view.path)}</span>{/if}
        {#each trail as crumb (crumb.path)}
          <span class="between"><Icon name="chevron" size={12} /></span>
          <button onclick={() => view.go(crumb.path)}>{crumb.name}</button>
        {/each}
        <button class="blank" aria-label="Type a path (Ctrl+L)" onclick={() => (view.typed = view.path)}></button>
      </div>
    {/if}
  </div>

  {#if view.path !== SETTINGS}
    <div class="field search">
      <input
        bind:value={view.query}
        aria-label="Search"
        placeholder={view.path === HOME ? 'Search your files' : view.path === TASKS ? 'Search tasks' : `Search ${nameOf(view.path)}`}
        spellcheck="false"
        onkeydown={(e) => e.key === 'Escape' && ((view.query = ''), e.currentTarget.blur())}
      />
      <Icon name="search" size={14} />
    </div>
  {/if}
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
  .row > button :global(svg) {
    transition: translate 160ms ease;
  }
  .back:enabled:hover :global(svg) {
    translate: -2px;
  }
  .forward:enabled:hover :global(svg) {
    translate: 2px;
  }
  .up:enabled:hover :global(svg) {
    translate: 0 -2px;
  }
  .field {
    transition: border-color 120ms ease;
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
    transition: width 180ms cubic-bezier(0.2, 0.8, 0.2, 1), border-color 120ms ease;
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
  }
  /* The beginning of a long path fades out. */
  .way.cut {
    mask-image: linear-gradient(90deg, transparent, #000 28px);
  }
  .start {
    height: 24px;
    margin-left: 4px;
    place-items: center;
  }
  .here {
    padding: 0 4px;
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
  @container pane (max-width: 620px) {
    .search {
      width: 130px;
    }
    .refresh {
      display: none !important;
    }
  }
  @container pane (max-width: 400px) {
    .search {
      width: 34px;
    }
    .search:focus-within {
      width: 130px;
    }
    .row > .forward {
      display: none;
    }
  }
</style>
