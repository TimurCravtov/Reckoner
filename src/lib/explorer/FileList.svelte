<script lang="ts">
  import type { Entry } from '../backend/files'
  import Icon from '../ui/Icon.svelte'
  import { isAndroid } from '../platform/platform'
  import { explorer } from './explorer.svelte'
  import { date, size } from './format'

  interface Props {
    entries: Entry[]
    onrename: (entry: Entry) => void
    ondelete: (entry: Entry) => void
  }

  let { entries, onrename, ondelete }: Props = $props()

  // A tap opens on a phone. With a mouse, a click selects and a double click opens.
  function click(entry: Entry, e: MouseEvent) {
    explorer.selected = entry.path
    // detail is 0 when Enter or Space pressed the button.
    if (isAndroid || e.detail === 0) explorer.open(entry)
  }

  function key(entry: Entry, e: KeyboardEvent) {
    if (e.key === 'F2') onrename(entry)
    else if (e.key === 'Delete') ondelete(entry)
  }
</script>

<ul>
  {#each entries as entry (entry.path)}
    <li class={{ selected: explorer.selected === entry.path, hidden: entry.hidden }}>
      <button class="main" onclick={(e) => click(entry, e)} ondblclick={() => isAndroid || explorer.open(entry)} onkeydown={(e) => key(entry, e)}>
        <span class={['icon', entry.isDir && 'folder']}><Icon name={entry.isDir ? 'folder' : 'file'} /></span>
        <span class="name">{entry.name}</span>
        <span class="size">{entry.isDir ? '' : size(entry.size)}</span>
        <span class="date">{date(entry.modified)}</span>
      </button>
      <button class="action" title="Rename (F2)" aria-label="Rename {entry.name}" onclick={() => onrename(entry)}><Icon name="rename" /></button>
      <button class="action" title="Delete (Del)" aria-label="Delete {entry.name}" onclick={() => ondelete(entry)}><Icon name="delete" /></button>
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: 4px 8px;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    border-radius: 6px;
  }
  li.selected {
    background: var(--selected);
  }
  li.hidden .main {
    opacity: 0.55;
  }
  button {
    border-color: transparent;
    background: none;
  }
  .main {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 0;
    text-align: left;
  }
  .icon {
    display: grid;
    color: var(--muted);
  }
  .icon.folder {
    color: var(--accent);
  }
  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .size,
  .date {
    flex: none;
    width: 100px;
    color: var(--muted);
    font-size: 12px;
    text-align: right;
  }
  .action {
    display: grid;
    color: var(--muted);
  }
  /* With a mouse the actions show on the row in use; a touch screen has no hover, so there they stay. */
  @media (hover: hover) {
    li:hover {
      background: var(--selected);
    }
    .action {
      opacity: 0;
    }
    li:hover .action,
    li.selected .action,
    .action:focus-visible {
      opacity: 1;
    }
  }
  @media (max-width: 640px) {
    .size,
    .date {
      display: none;
    }
    .main {
      min-height: 44px;
    }
  }
</style>
