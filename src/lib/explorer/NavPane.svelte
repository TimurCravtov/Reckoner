<script lang="ts">
  import type { Place } from '../backend/files'
  import FileIcon, { type Kind } from '../ui/FileIcon.svelte'
  import { showMenu } from './actions.svelte'
  import { explorer } from './explorer.svelte'

  let { places }: { places: Place[] } = $props()

  const KINDS: Record<string, Kind> = { Home: 'home', Desktop: 'desktop', Documents: 'documents', Downloads: 'downloads', Pictures: 'pictures', Computer: 'computer' }
  const isDrive = (place: Place) => /^[A-Z]:$/.test(place.name)

  const home = $derived(places[0])
  const folders = $derived(places.slice(1).filter((p) => !isDrive(p)))
  const drives = $derived(places.filter(isDrive))
</script>

{#snippet row(path: string, label: string, kind: Kind)}
  <button
    class={{ current: path === explorer.active?.path }}
    onclick={() => explorer.active?.go(path)}
    title={label}
    onmousedown={(e) => e.button === 1 && e.preventDefault()}
    onauxclick={(e) => e.button === 1 && explorer.openTab(path)}
    oncontextmenu={(e) => {
      e.preventDefault()
      e.stopPropagation()
      showMenu(e, [
        { label: 'Open', action: () => explorer.active?.go(path) },
        { label: 'Open in new tab', action: () => explorer.openTab(path) },
        { label: 'Open in split view', action: () => explorer.openBeside(path) },
      ])
    }}
  >
    <FileIcon {kind} />
    <span>{label}</span>
  </button>
{/snippet}

<nav aria-label="Places">
  {#if home}
    {@render row(home.path, home.name, 'home')}
    <hr />
  {/if}
  {#each folders as place (place.path)}
    {@render row(place.path, place.name, KINDS[place.name] ?? 'folder')}
  {/each}
  {#if drives.length}
    <hr />
    <h2><FileIcon kind="computer" /> <span>This PC</span></h2>
    {#each drives as drive (drive.path)}
      <div class="inner">{@render row(drive.path, `Drive (${drive.name})`, 'drive')}</div>
    {/each}
  {/if}
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: 1px;
    height: 100%;
    padding: 8px 4px 8px 8px;
    overflow: auto;
  }
  button,
  h2 {
    display: flex;
    flex: none;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 30px;
    margin: 0;
    padding: 0 10px;
    font-size: 12px;
    font-weight: 400;
    text-align: left;
  }
  button span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button :global(svg) {
    flex: none;
  }
  button {
    position: relative;
  }
  /* A bar grows beside the folder that is open. */
  button::before {
    position: absolute;
    left: 0;
    width: 3px;
    height: 16px;
    border-radius: 2px;
    background: var(--accent);
    content: '';
    scale: 1 0;
    transition: scale 200ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  button.current::before {
    scale: 1;
  }
  button.current {
    background: var(--selected);
  }
  .inner {
    flex: none;
    padding-left: 14px;
  }
  hr {
    width: calc(100% - 12px);
    margin: 8px 6px;
    border: none;
    border-top: 1px solid var(--line);
  }
  @media (max-width: 760px) {
    nav {
      padding-right: 0;
    }
    span {
      display: none;
    }
    .inner {
      padding-left: 0;
    }
  }
</style>
