<script lang="ts">
  import EntryIcon from '../explorer/EntryIcon.svelte'
  import { apps } from '../explorer/apps.svelte'
  import { explorer } from '../explorer/explorer.svelte'
  import { parent } from '../explorer/paths'
  import { nameOf } from '../explorer/places'
  import type { View } from '../explorer/view.svelte'

  let { view, path, isDir }: { view: View; path: string; isDir: boolean } = $props()

  const entry = $derived({ name: nameOf(path), path, isDir, hidden: false, size: 0, modified: null })
  $effect(() => {
    if (!isDir) apps.want(entry.name)
  })
</script>

<button
  title={path}
  onclick={() => view.open(entry)}
  onmousedown={(e) => e.button === 1 && e.preventDefault()}
  onauxclick={(e) => e.button === 1 && isDir && explorer.openTab(path)}
>
  <EntryIcon {entry} size={34} />
  <span class="words">
    <span class="name">{entry.name}</span>
    <span class="where">{parent(path) ?? ''}</span>
  </span>
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    height: 100%;
    padding: 6px 14px;
    border-radius: 9px;
    text-align: left;
  }
  /* The card is held by it, too. */
  button:enabled:active {
    scale: none;
  }
  button :global(.icon) {
    transition: scale 260ms cubic-bezier(0.3, 1.8, 0.5, 1);
  }
  button:hover :global(.icon) {
    scale: 1.1;
  }
  .words {
    display: grid;
    gap: 4px;
    min-width: 0;
  }
  .name,
  .where {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    font-size: 13px;
  }
  .where {
    color: var(--muted);
    font-size: 11px;
  }
  /* Taller than wide: the icon above the name. */
  @container (min-height: 120px) {
    button {
      flex-direction: column;
      justify-content: center;
      gap: 10px;
      text-align: center;
    }
    .words {
      width: 100%;
    }
  }
</style>
