<script lang="ts">
  import Icon from '../ui/Icon.svelte'
  import { folderSizes } from './folderSizes.svelte'
  import { size } from './format'
  import type { View } from './view.svelte'

  let { view }: { view: View } = $props()

  const count = $derived(view.shown.length)
  const selected = $derived(view.selection)
  const folder = $derived(selected?.isDir ? folderSizes.known.get(selected.path) : undefined)

  $effect(() => {
    if (selected?.isDir) return folderSizes.want(selected.path)
  })

  function details() {
    if (!selected) return ''
    if (!selected.isDir) return size(selected.size)
    if (!folder) return 'counting…'
    return `${folderSizes.text(selected.path)} · ${folder.files.toLocaleString()} ${folder.files === 1 ? 'file' : 'files'}`
  }
</script>

<footer>
  <span>{view.loading ? 'Loading…' : `${count} ${count === 1 ? 'item' : 'items'}`}</span>
  {#if selected}
    <span class="line"></span>
    <span title={folder?.skipped ? `At least: ${folder.skipped} folders inside could not be read` : undefined}>1 item selected · {details()}</span>
  {/if}
  <span class="space"></span>
  <button title="Details" aria-label="Details view" aria-pressed={view.layout === 'details'} onclick={() => view.show('details')}><Icon name="view" size={14} /></button>
  <button title="Large icons" aria-label="Large icons view" aria-pressed={view.layout === 'grid'} onclick={() => view.show('grid')}><Icon name="grid" size={14} /></button>
</footer>

<style>
  footer {
    display: flex;
    flex: none;
    align-items: center;
    gap: 10px;
    height: 26px;
    padding: 0 8px 0 14px;
    border-top: 1px solid var(--line);
    white-space: nowrap;
    color: var(--muted);
  }
  .line {
    width: 1px;
    height: 12px;
    background: var(--line);
  }
  .space {
    flex: 1;
  }
  button {
    display: grid;
    place-items: center;
    width: 24px;
    height: 20px;
    padding: 0;
  }
  button[aria-pressed='true'] {
    border-color: var(--line);
    background: var(--selected);
    color: var(--text);
  }
</style>
