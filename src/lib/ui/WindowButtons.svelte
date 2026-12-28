<script lang="ts">
  // The window has no system frame (tauri.conf.json). These lie over its top right corner.
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import Icon from './Icon.svelte'

  const win = getCurrentWindow()
  let maximized = $state(false)

  onMount(() => {
    const check = async () => (maximized = await win.isMaximized())
    check()
    const stop = win.onResized(check)
    return () => void stop.then((unlisten) => unlisten())
  })
</script>

<div>
  <button title="Minimize" aria-label="Minimize" onclick={() => win.minimize()}><Icon name="minimize" /></button>
  <button title={maximized ? 'Restore' : 'Maximize'} aria-label={maximized ? 'Restore' : 'Maximize'} onclick={() => win.toggleMaximize()}>
    <Icon name={maximized ? 'restore' : 'maximize'} />
  </button>
  <button class="close" title="Close" aria-label="Close" onclick={() => win.close()}><Icon name="close" /></button>
</div>

<style>
  div {
    position: fixed;
    top: 0;
    right: 0;
    z-index: 5;
    display: flex;
    height: 38px;
  }
  button {
    display: grid;
    place-items: center;
    width: 46px;
    padding: 0;
    border: none;
    border-radius: 0;
  }
  .close:enabled:hover {
    background: #c42b1c;
    color: #fff;
  }
</style>
