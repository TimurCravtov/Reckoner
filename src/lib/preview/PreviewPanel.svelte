<script lang="ts">
  // The panel on the right: the file selected, if it can be shown, or else what is known about it.
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { cubicOut } from 'svelte/easing'
  import { fly } from 'svelte/transition'
  import { fileOnDisk } from '../backend/files'
  import { explorer } from '../explorer/explorer.svelte'
  import { category, date, size, typeName } from '../explorer/format'
  import { settings } from '../settings/settings.svelte'
  import FileIcon from '../ui/FileIcon.svelte'
  import Icon from '../ui/Icon.svelte'
  import { time } from '../ui/motion'
  import HtmlView from './HtmlView.svelte'
  import ImageView from './ImageView.svelte'
  import { isMarkdown, shownAs } from './kinds'
  import MarkdownView from './MarkdownView.svelte'
  import PdfView from './PdfView.svelte'
  import { preview } from './preview.svelte'
  import TextView from './TextView.svelte'
  import VideoView from './VideoView.svelte'

  const entry = $derived(explorer.active?.selection)
  const shown = $derived(entry && !entry.isDir ? shownAs(entry.name) : null)
  const markdown = $derived(shown === 'text' && isMarkdown(entry!.name))
  // With the time it was changed, or the old picture would be shown after an edit.
  let src = $state('')
  /** Where the file is. */
  let disk = $state('')
  let failed = $state('')

  $effect(() => {
    src = disk = failed = ''
    if (!entry || !shown) return
    const { path, modified } = entry
    const show = (path: string) => {
      disk = path
      src = `${convertFileSrc(path)}?${modified ?? 0}`
    }
    if (!explorer.active?.zip) return void show(path)
    let gone = false
    fileOnDisk(path).then((copy) => gone || show(copy), (e) => gone || (failed = String(e)))
    return () => (gone = true)
  })
</script>

<section aria-label="Preview" style:width="{settings.previewWidth}px" in:fly={{ x: 40, duration: time(220), easing: cubicOut }}>
  <!-- Beside the tabs, under the window's own buttons. -->
  <div class="top" data-tauri-drag-region></div>
  <div class="body">
    <header>
      <span title={entry?.name}>{entry?.name ?? 'Preview'}</span>
      {#if markdown}
        <div class="modes" role="group" aria-label="Show Markdown">
          <button aria-pressed={!settings.rawMarkdown} onclick={() => (settings.rawMarkdown = false)}>Rendered</button>
          <button aria-pressed={settings.rawMarkdown} onclick={() => (settings.rawMarkdown = true)}>Raw</button>
        </div>
      {/if}
      <button title="Close preview" aria-label="Close preview" onclick={() => preview.close()}><Icon name="close" size={16} /></button>
    </header>
    {#key src}
      {#if failed}
        <div class="about"><p>{failed}</p></div>
      {:else if shown && !src}
        <div class="about"><p>Loading…</p></div>
      {:else if entry && shown === 'image'}
        <ImageView {src} name={entry.name} />
      {:else if entry && shown === 'pdf'}
        <PdfView {src} />
      {:else if entry && markdown && !settings.rawMarkdown}
        <MarkdownView path={disk} name={entry.name} />
      {:else if entry && shown === 'text'}
        <TextView path={disk} />
      {:else if entry && shown === 'html'}
        <HtmlView path={disk} name={entry.name} />
      {:else if entry && shown === 'video'}
        <VideoView {src} />
      {:else if entry}
        <div class="about">
          <FileIcon kind={entry.isDir ? 'folder' : category(entry.name)} size={72} />
          <p>{typeName(entry.name, entry.isDir)}{entry.isDir ? '' : ` · ${size(entry.size)}`}</p>
          <p>{date(entry.modified)}</p>
        </div>
      {:else}
        <div class="about"><p>Select a picture, video, PDF, web page or text file to see it here.</p></div>
      {/if}
    {/key}
  </div>
</section>

<style>
  section {
    display: flex;
    flex: none;
    flex-direction: column;
    max-width: 60vw;
    min-height: 0;
  }
  .top {
    flex: none;
    height: 38px;
  }
  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--bg);
  }
  header {
    display: flex;
    flex: none;
    align-items: center;
    gap: 8px;
    height: 38px;
    padding: 0 6px 0 14px;
    border-bottom: 1px solid var(--line);
    background: var(--panel);
    font-weight: 600;
  }
  header span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  header button,
  .body :global(.tools button) {
    display: grid;
    flex: none;
    width: 28px;
    height: 28px;
    padding: 0;
    place-items: center;
  }
  .modes {
    display: flex;
    flex: none;
    gap: 2px;
    padding: 2px;
    border: 1px solid var(--line);
    border-radius: 7px;
    background: var(--bg);
  }
  header .modes button {
    width: auto;
    height: 22px;
    padding: 0 9px;
    border: none;
    border-radius: 5px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 400;
  }
  header .modes [aria-pressed='true'] {
    background: var(--selected);
    color: var(--text);
  }
  /* The same row of buttons below a picture and a PDF. */
  .body :global(.tools) {
    display: flex;
    flex: none;
    align-items: center;
    gap: 2px;
    height: 36px;
    padding: 0 6px;
    border-top: 1px solid var(--line);
    background: var(--panel);
  }
  .body :global(.tools .percent) {
    width: 52px;
  }
  .body :global(.tools [aria-pressed='true']) {
    background: var(--selected);
  }
  .body :global(.tools span) {
    margin-left: auto;
    padding-right: 8px;
    color: var(--muted);
  }
  .about {
    display: grid;
    flex: 1;
    align-content: center;
    gap: 10px;
    padding: 24px;
    color: var(--muted);
    justify-items: center;
    text-align: center;
  }
  .about p {
    margin: 0;
  }
</style>
