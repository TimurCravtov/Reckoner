<script lang="ts">
  // The window has no system frame (tauri.conf.json): this holds the tabs and the window buttons, and drags it.
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import FileIcon from '../ui/FileIcon.svelte'
  import Icon from '../ui/Icon.svelte'
  import { reorder } from '../ui/reorder'
  import { explorer, type Tab } from './explorer.svelte'
  import { crumbs } from './paths'

  let { home }: { home: string } = $props()

  const window = getCurrentWindow()
  let maximized = $state(false)

  const title = (tab: Tab) => crumbs(tab.history[tab.at]!).at(-1)!.name

  onMount(() => {
    const check = async () => (maximized = await window.isMaximized())
    check()
    const stop = window.onResized(check)
    return () => void stop.then((unlisten) => unlisten())
  })
</script>

<div class="bar" data-tauri-drag-region>
  <div class="tabs" role="tablist">
    {#each explorer.tabs as tab, i (tab.id)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class={['tab', { current: tab.id === explorer.current }]}
        {@attach reorder('tab', i, (from, to) => explorer.moveTab(from, to))}
        onauxclick={(e) => e.button === 1 && explorer.closeTab(tab.id)}
      >
        <button class="name" role="tab" aria-selected={tab.id === explorer.current} onclick={() => explorer.switchTab(tab.id)}>
          <FileIcon kind="folder" />
          <span>{title(tab)}</span>
        </button>
        <button class="shut" title="Close tab (Ctrl+W)" aria-label="Close tab" onclick={() => explorer.closeTab(tab.id)}><Icon name="close" size={14} /></button>
      </div>
    {/each}
  </div>
  <button class="plus" title="New tab (Ctrl+T)" aria-label="New tab" onclick={() => explorer.openTab(home)}><Icon name="plus" /></button>
  <div class="space" data-tauri-drag-region></div>
  <button class="system" title="Minimize" aria-label="Minimize" onclick={() => window.minimize()}><Icon name="minimize" /></button>
  <button class="system" title={maximized ? 'Restore' : 'Maximize'} aria-label={maximized ? 'Restore' : 'Maximize'} onclick={() => window.toggleMaximize()}>
    <Icon name={maximized ? 'restore' : 'maximize'} />
  </button>
  <button class="system close" title="Close" aria-label="Close" onclick={() => window.close()}><Icon name="close" /></button>
</div>

<style>
  .bar {
    display: flex;
    flex: none;
    height: 40px;
    background: var(--titlebar);
  }
  .tabs {
    display: flex;
    min-width: 0;
    padding: 6px 0 0 8px;
  }
  .tab {
    display: flex;
    align-items: center;
    width: 220px;
    min-width: 0;
    padding-right: 6px;
    border-radius: 8px 8px 0 0;
  }
  .tab:hover {
    background: var(--hover);
  }
  .tab.current {
    background: var(--panel);
    box-shadow: 0 -1px 4px rgb(0 0 0 / 0.15);
  }
  .tab:global([data-over]) {
    box-shadow: inset 2px 0 var(--accent);
  }
  .name {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 8px;
    min-width: 0;
    height: 100%;
    padding-left: 12px;
  }
  .name:hover {
    background: none !important;
  }
  .name span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .shut,
  .plus {
    display: grid;
    flex: none;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
  }
  .plus {
    align-self: center;
    width: 32px;
    height: 28px;
    margin-left: 4px;
  }
  .space {
    flex: 1;
    min-width: 40px;
  }
  .system {
    display: grid;
    flex: none;
    place-items: center;
    width: 46px;
    padding: 0;
    border: none;
    border-radius: 0;
  }
  .close:hover {
    background: #c42b1c !important;
    color: #fff;
  }
</style>
