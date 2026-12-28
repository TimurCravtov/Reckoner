<script lang="ts">
  // The name of an entry while it is being changed, in the list itself.
  import type { Entry } from '../backend/files'
  import { rename } from './actions.svelte'
  import type { View } from './view.svelte'

  let { view, entry }: { view: View; entry: Entry } = $props()

  // svelte-ignore state_referenced_locally
  let name = $state(entry.name)

  function done() {
    // Enter and Escape also take the field away, which blurs it: only the first of them counts.
    if (view.renaming === entry.path) rename(view, entry, name)
  }

  function key(e: KeyboardEvent) {
    e.stopPropagation()
    if (e.key === 'Enter') done()
    if (e.key === 'Escape') view.renaming = null
  }

  function focused(node: HTMLInputElement) {
    node.focus()
    // The name without its ending, as that is what gets changed.
    const dot = entry.isDir ? -1 : entry.name.lastIndexOf('.')
    node.setSelectionRange(0, dot > 0 ? dot : entry.name.length)
  }
</script>

<input
  aria-label="Name"
  spellcheck="false"
  bind:value={name}
  {@attach focused}
  onkeydown={key}
  onblur={done}
  onclick={(e) => e.stopPropagation()}
  ondblclick={(e) => e.stopPropagation()}
/>

<style>
  input {
    width: 100%;
    min-width: 0;
    height: 22px;
    padding: 0 4px;
    border: 1px solid var(--accent);
    border-radius: 3px;
    background: var(--field);
    outline: none;
  }
</style>
