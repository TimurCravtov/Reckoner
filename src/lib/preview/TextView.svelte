<script lang="ts">
  // Text and source code, as it is in the file.
  import { readStart } from '../backend/files'
  import { textOf } from './text'

  let { path }: { path: string } = $props()

  /** More would take long to lay out. */
  const MOST = 1024 * 1024

  let text = $state<string | null>(null)
  let failed = $state('')
  let cut = $state(false)

  $effect(() => {
    let gone = false
    const read = async () => {
      const bytes = await readStart(path, MOST + 1)
      if (gone) return
      cut = bytes.length > MOST
      text = textOf(cut ? bytes.subarray(0, MOST) : bytes, !cut)
      if (text === null) failed = 'This file is not text.'
    }
    read().catch((e) => gone || (failed = String(e)))
    return () => (gone = true)
  })
</script>

{#if failed}
  <p class="note">{failed}</p>
{:else if text !== null}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <pre tabindex="0">{text}</pre>
  {#if !text}<p class="note">This file is empty.</p>{/if}
  {#if cut}<p class="cut">Only the first 1 MB is shown.</p>{/if}
{/if}

<style>
  pre {
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: 12px 14px;
    overflow: auto;
    font: 12px/1.55 'Cascadia Mono', Consolas, monospace;
    outline: none;
    overflow-wrap: anywhere;
    tab-size: 4;
    user-select: text;
    white-space: pre-wrap;
    cursor: text;
  }
  .note {
    margin: auto;
    padding: 24px;
    color: var(--muted);
  }
  .cut {
    flex: none;
    margin: 0;
    padding: 8px 14px;
    border-top: 1px solid var(--line);
    background: var(--panel);
    color: var(--muted);
  }
</style>
