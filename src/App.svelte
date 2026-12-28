<script lang="ts">
  import { onMount } from 'svelte'
  import { createFolder, deleteEntry, places as loadPlaces, renameEntry, type Entry, type Place } from './lib/backend/files'
  import { explorer } from './lib/explorer/explorer.svelte'
  import FileList from './lib/explorer/FileList.svelte'
  import Places from './lib/explorer/Places.svelte'
  import TitleBar from './lib/explorer/TitleBar.svelte'
  import Toolbar from './lib/explorer/Toolbar.svelte'
  import { android } from './lib/platform/android'
  import { isAndroid } from './lib/platform/platform'
  import { settings } from './lib/settings/settings.svelte'
  import Dialog from './lib/ui/Dialog.svelte'

  type Ask = { kind: 'new' } | { kind: 'rename' | 'delete'; entry: Entry }

  let places = $state<Place[]>([])
  let access = $state(android?.hasAccess() ?? true)
  let ask = $state<Ask | null>(null)

  const shown = $derived(settings.showHidden ? explorer.entries : explorer.entries.filter((e) => !e.hidden))

  async function start() {
    await explorer.run(async () => {
      places = await loadPlaces()
      if (places[0]) await explorer.start(places[0].path)
    })
  }

  onMount(() => {
    if (access) start()
  })

  // The person grants access in Android's settings and comes back.
  function returned() {
    if (document.visibilityState !== 'visible') return
    if (!access && android?.hasAccess()) {
      access = true
      start()
    } else if (access && explorer.path) explorer.refresh()
  }

  async function change(action: () => Promise<unknown>) {
    // Started before the dialog closes, as the action reads what the dialog was about.
    const running = explorer.run(action)
    ask = null
    if (await running) await explorer.refresh()
  }
</script>

<svelte:document onvisibilitychange={returned} />

{#if !isAndroid}<TitleBar />{/if}

{#if !access}
  <main class="center">
    <h1>Reckoner needs access to your files</h1>
    <p>Allow "All files access" on the next screen, then come back.</p>
    <button onclick={() => android?.askAccess()}>Allow access</button>
  </main>
{:else}
  <Toolbar onnewfolder={() => explorer.path && (ask = { kind: 'new' })} />
  <div class="body">
    <Places {places} />
    <main>
      {#if explorer.error}<p class="error" role="alert">{explorer.error}</p>{/if}
      <FileList entries={shown} onrename={(entry) => (ask = { kind: 'rename', entry })} ondelete={(entry) => (ask = { kind: 'delete', entry })} />
      {#if !explorer.loading && !explorer.error && !shown.length}<p class="empty">This folder is empty.</p>{/if}
    </main>
  </div>
  <footer>{explorer.loading ? 'Loading…' : `${shown.length} ${shown.length === 1 ? 'item' : 'items'}`}<span>Reckoner {__APP_VERSION__}</span></footer>
{/if}

{#if ask?.kind === 'new'}
  <Dialog title="New folder" value="New folder" confirm="Create" onconfirm={(name) => change(() => createFolder(explorer.path, name))} oncancel={() => (ask = null)} />
{:else if ask?.kind === 'rename'}
  {const entry = $derived(ask.entry)}
  <Dialog title="Rename" value={entry.name} confirm="Rename" onconfirm={(name) => change(() => renameEntry(entry.path, name))} oncancel={() => (ask = null)} />
{:else if ask?.kind === 'delete'}
  {const entry = $derived(ask.entry)}
  <Dialog
    title={isAndroid ? 'Delete for good?' : 'Move to the recycle bin?'}
    text={isAndroid ? `${entry.name} cannot be brought back.` : entry.name}
    confirm="Delete"
    danger
    onconfirm={() => change(() => deleteEntry(entry.path))}
    oncancel={() => (ask = null)}
  />
{/if}

<style>
  .body {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  main {
    flex: 1;
    min-width: 0;
    overflow: auto;
  }
  .center {
    display: grid;
    place-content: center;
    justify-items: center;
    padding: 24px;
    text-align: center;
  }
  .error,
  .empty {
    margin: 16px;
    color: var(--muted);
  }
  .error {
    color: var(--danger);
  }
  footer {
    display: flex;
    justify-content: space-between;
    padding: 4px 12px;
    border-top: 1px solid var(--line);
    background: var(--panel);
    color: var(--muted);
    font-size: 12px;
  }
  @media (max-width: 640px) {
    .body {
      flex-direction: column;
    }
  }
</style>
