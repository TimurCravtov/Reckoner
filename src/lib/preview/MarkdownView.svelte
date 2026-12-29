<script lang="ts">
  // Markdown the way it is meant to be read. It may hold any HTML, so it is shown like a web page: see `harmless`.
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { tick, untrack } from 'svelte'
  import { openLink, readStart } from '../backend/files'
  import { settings } from '../settings/settings.svelte'
  import { htmlOf, slug } from './markdown'
  import { folderAddress, harmless, textOf } from './text'

  let { path, name }: { path: string; name: string } = $props()

  /** More would take long to lay out. */
  const MOST = 1024 * 1024
  const COLOURS = ['--bg', '--panel', '--text', '--muted', '--line', '--accent', 'color-scheme']

  let frame = $state<HTMLIFrameElement>()
  let page = $state('')
  let failed = $state('')
  let cut = $state(false)

  const colours = () => {
    const now = getComputedStyle(document.documentElement)
    return COLOURS.map((colour) => [colour, now.getPropertyValue(colour)] as const)
  }

  $effect(() => {
    let gone = false
    const read = async () => {
      const bytes = await readStart(path, MOST + 1)
      if (gone) return
      cut = bytes.length > MOST
      const text = textOf(cut ? bytes.subarray(0, MOST) : bytes, !cut)
      if (text === null) return void (failed = 'This file is not text.')
      const root = colours().map(([colour, value]) => `${colour}: ${value};`).join(' ')
      page = harmless(`<!doctype html><style>:root { ${root} } ${LOOK}</style>${prepared(htmlOf(text))}`, folderAddress(convertFileSrc(''), path))
    }
    read().catch((e) => gone || (failed = String(e)))
    return () => (gone = true)
  })

  // The page keeps its place when the theme changes.
  $effect(() => {
    void settings.theme
    tick().then(paint)
  })

  function paint() {
    const root = frame?.contentDocument?.documentElement
    if (root) for (const [colour, value] of untrack(colours)) root.style.setProperty(colour, value)
  }

  /** Gives headings their names, and says what pictures from the internet are, as they are not loaded. */
  function prepared(html: string): string {
    const { body } = new DOMParser().parseFromString(html, 'text/html')
    const taken = new Map<string, number>()
    for (const heading of body.querySelectorAll('h1, h2, h3, h4, h5, h6')) heading.id ||= slug(heading.textContent ?? '', taken)
    for (const picture of body.querySelectorAll('img')) {
      if (!/^\s*(https?:)?\/\//i.test(picture.getAttribute('src') ?? '')) continue
      const words = document.createElement('span')
      words.className = 'reckoner-picture'
      words.textContent = picture.alt || 'picture'
      words.title = 'Pictures from the internet are not loaded'
      picture.replaceWith(words)
    }
    return body.innerHTML
  }

  /** The frame runs no scripts and goes nowhere, so its links are followed from here. */
  function follow(e: Event) {
    const link = (e.target as Element).closest?.('a[href]')
    if (!link) return
    e.preventDefault()
    const to = link.getAttribute('href')!.trim()
    if (to.startsWith('#')) {
      let id = to.slice(1)
      try {
        id = decodeURIComponent(id)
      } catch {}
      const page = frame!.contentDocument!
      ;(page.getElementById(id) ?? page.getElementsByName(id)[0])?.scrollIntoView({ behavior: settings.animations ? 'smooth' : 'auto' })
    } else if (/^(https?:|mailto:)/i.test(to)) openLink(to).catch((e) => (failed = String(e)))
  }

  function loaded() {
    paint()
    frame?.contentDocument?.addEventListener('click', follow)
  }

  const LOOK = `
    body { max-width: 860px; margin: 0 auto; padding: 16px 20px 32px; background: var(--bg); color: var(--text); font: 14px/1.6 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif; overflow-wrap: anywhere; }
    body > :first-child { margin-top: 0; }
    h1, h2, h3, h4, h5, h6 { margin: 1.5em 0 0.6em; font-weight: 600; line-height: 1.3; }
    h1 { font-size: 1.75em; } h2 { font-size: 1.4em; } h3 { font-size: 1.17em; } h4, h5, h6 { font-size: 1em; }
    h1, h2 { padding-bottom: 0.25em; border-bottom: 1px solid var(--line); }
    p, ul, ol, blockquote, pre, table, details { margin: 0 0 1em; }
    ul, ol { padding-left: 1.8em; } li > ul, li > ol { margin-bottom: 0; } li + li { margin-top: 0.2em; }
    li:has(> input[type=checkbox]), li:has(> p > input[type=checkbox]) { list-style: none; } li input[type=checkbox] { margin: 0 0.5em 0 -1.4em; vertical-align: -1px; }
    a { color: var(--accent); text-decoration: none; } a:hover { text-decoration: underline; }
    code, pre, kbd { font-family: 'Cascadia Mono', Consolas, monospace; font-size: 0.88em; }
    code, kbd { padding: 0.15em 0.4em; border-radius: 4px; background: var(--panel); outline: 1px solid var(--line); }
    pre { padding: 11px 13px; overflow: auto; border: 1px solid var(--line); border-radius: 7px; background: var(--panel); overflow-wrap: normal; }
    pre code { padding: 0; outline: none; background: none; font-size: 1em; }
    blockquote { padding: 0 1em; border-left: 3px solid var(--line); color: var(--muted); } blockquote > :last-child { margin-bottom: 0; }
    table { display: block; overflow: auto; border-collapse: collapse; } th, td { padding: 5px 11px; border: 1px solid var(--line); } th { background: var(--panel); font-weight: 600; }
    img, video, svg { max-width: 100%; height: auto; } hr { height: 1px; margin: 1.6em 0; border: none; background: var(--line); }
    .reckoner-picture { padding: 0 0.45em; border: 1px dashed var(--line); border-radius: 4px; color: var(--muted); font-size: 0.85em; }
  `
</script>

{#if failed}
  <p class="note">{failed}</p>
{:else if page}
  <!-- It is of the same origin, so that its links can be followed; without scripts it can do nothing with that. -->
  <iframe title={name} sandbox="allow-same-origin" srcdoc={page} bind:this={frame} onload={loaded}></iframe>
  {#if cut}<p class="cut">Only the first 1 MB is shown.</p>{/if}
{/if}

<style>
  iframe {
    flex: 1;
    min-height: 0;
    border: none;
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
