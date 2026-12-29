<script lang="ts">
  // A web page from a file: only to look at, see `harmless`.
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { readStart } from '../backend/files'
  import { folderAddress, harmless, textOf } from './text'

  let { path, name }: { path: string; name: string } = $props()

  const MOST = 16 * 1024 * 1024

  let page = $state('')
  let failed = $state('')

  $effect(() => {
    let gone = false
    const read = async () => {
      const text = textOf(await readStart(path, MOST), false)
      if (gone) return
      if (text === null) failed = 'This file is not a web page.'
      else page = harmless(text, folderAddress(convertFileSrc(''), path))
    }
    read().catch((e) => gone || (failed = String(e)))
    return () => (gone = true)
  })
</script>

{#if failed}
  <p>{failed}</p>
{:else if page}
  <iframe title={name} sandbox="" srcdoc={page}></iframe>
{/if}

<style>
  iframe {
    flex: 1;
    min-height: 0;
    border: none;
    /* Pages count on white paper. */
    background: white;
    color-scheme: light;
  }
  p {
    margin: auto;
    padding: 24px;
    color: var(--muted);
  }
</style>
