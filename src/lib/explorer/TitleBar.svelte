<script lang="ts">
  // The window has no system frame (tauri.conf.json): this drags it and holds its buttons.
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import Icon from '../ui/Icon.svelte'
  import { explorer } from './explorer.svelte'
  import { crumbs } from './paths'

  const window = getCurrentWindow()
  let maximized = $state(false)

  const folder = $derived(explorer.path ? crumbs(explorer.path).at(-1)!.name : 'Reckoner')

  onMount(() => {
    const check = async () => (maximized = await window.isMaximized())
    check()
    const stop = window.onResized(check)
    return () => void stop.then((unlisten) => unlisten())
  })
</script>

<div class="bar" data-tauri-drag-region>
  <div class="tab" data-tauri-drag-region>
    <span class="folder"><Icon name="folder" /></span>
    <span class="name" data-tauri-drag-region>{folder}</span>
  </div>
  <div class="space" data-tauri-drag-region></div>
  <button title="Minimize" aria-label="Minimize" onclick={() => window.minimize()}><Icon name="minimize" /></button>
  <button title={maximized ? 'Restore' : 'Maximize'} aria-label={maximized ? 'Restore' : 'Maximize'} onclick={() => window.toggleMaximize()}>
    <Icon name={maximized ? 'restore' : 'maximize'} />
  </button>
  <button class="close" title="Close" aria-label="Close" onclick={() => window.close()}><Icon name="close" /></button>
</div>

<style>
  .bar {
    display: flex;
    flex: none;
    height: 40px;
    background: var(--titlebar);
  }
  .tab {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 240px;
    min-width: 0;
    margin: 6px 0 0 8px;
    padding: 0 12px;
    border-radius: 8px 8px 0 0;
    background: var(--panel);
    font-size: 12px;
  }
  .folder {
    display: grid;
    color: var(--folder);
  }
  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .space {
    flex: 1;
  }
  button {
    display: grid;
    place-items: center;
    width: 46px;
    padding: 0;
    border: none;
    border-radius: 0;
    background: none;
    cursor: default;
  }
  button:hover {
    background: var(--hover);
  }
  .close:hover {
    background: #c42b1c;
    color: #fff;
  }
</style>
