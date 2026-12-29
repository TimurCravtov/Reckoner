<script lang="ts">
  import Icon from '../ui/Icon.svelte'
  import { folderSizes } from './folderSizes.svelte'
  import { size } from './format'
  import type { View } from './view.svelte'

  let { view }: { view: View } = $props()

  /** Where a search ends (search.rs). */
  const MOST = 1000

  const count = $derived(view.shown.length)
  const chosen = $derived(view.chosen)
  const folders = $derived(chosen.filter((e) => e.isDir))

  $effect(() => {
    const stops = folders.map((e) => folderSizes.want(e.path))
    return () => stops.forEach((stop) => stop())
  })

  const total = $derived.by(() => {
    const sum = { bytes: 0, files: 0, skipped: 0 }
    for (const entry of chosen) {
      const counted = entry.isDir ? folderSizes.known.get(entry.path) : { bytes: entry.size, files: 1, skipped: 0 }
      if (!counted) return null
      sum.bytes += counted.bytes
      sum.files += counted.files
      sum.skipped += counted.skipped
    }
    return sum
  })

  const details = $derived.by(() => {
    if (!total) return 'counting…'
    const room = size(total.bytes) + (total.skipped ? '+' : '')
    return folders.length ? `${room} · ${total.files.toLocaleString()} ${total.files === 1 ? 'file' : 'files'}` : room
  })
</script>

<footer>
  <span>{view.searching ? `Searching… ${count} found` : view.loading ? 'Loading…' : view.finding && view.found.length >= MOST ? `The first ${count.toLocaleString()} found. Type more to narrow it down.` : `${count} ${count === 1 ? 'item' : 'items'}`}</span>
  {#if chosen.length}
    <span class="line"></span>
    <span title={total?.skipped ? `At least: ${total.skipped} folders inside could not be read` : undefined}>{chosen.length} {chosen.length === 1 ? 'item' : 'items'} selected · {details}</span>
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
