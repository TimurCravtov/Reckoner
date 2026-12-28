<script lang="ts">
  import { settings } from '../settings/settings.svelte'
  import Icon from '../ui/Icon.svelte'
  import { explorer } from './explorer.svelte'
  import { size } from './format'

  const count = $derived(explorer.shown.length)
  const selected = $derived(explorer.selection)
</script>

<footer>
  <span>{explorer.loading ? 'Loading…' : `${count} ${count === 1 ? 'item' : 'items'}`}</span>
  {#if selected}
    <span class="line"></span>
    <span>1 item selected{selected.isDir ? '' : ` · ${size(selected.size)}`}</span>
  {/if}
  <span class="space"></span>
  <button title="Details" aria-label="Details view" aria-pressed={settings.view === 'details'} onclick={() => (settings.view = 'details')}><Icon name="view" size={14} /></button>
  <button title="Large icons" aria-label="Large icons view" aria-pressed={settings.view === 'grid'} onclick={() => (settings.view = 'grid')}><Icon name="grid" size={14} /></button>
</footer>

<style>
  footer {
    display: flex;
    flex: none;
    align-items: center;
    gap: 10px;
    height: 26px;
    padding: 0 8px 0 14px;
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
