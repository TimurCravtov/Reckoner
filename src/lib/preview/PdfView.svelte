<script lang="ts">
  // A PDF: its pages below each other, and its sections to jump to.
  import type { PDFDocumentProxy } from 'pdfjs-dist'
  import { tick } from 'svelte'
  import { openLink } from '../backend/files'
  import Icon from '../ui/Icon.svelte'
  import type { Size } from './panZoom'
  import { find, openPdf, sections as readSections, type Dest, type Section, type Spot } from './pdf'
  import PdfPage from './PdfPage.svelte'

  let { src }: { src: string } = $props()

  const MOST = 6
  const LEAST = 0.5
  /** Around the pages. */
  const EDGE = 12

  let doc = $state.raw<PDFDocumentProxy | null>(null)
  let sizes = $state<Size[]>([])
  let sections = $state.raw<Section[]>([])
  let listed = $state(true)
  let failed = $state('')
  let zoom = $state(1)
  let page = $state(1)
  let width = $state(0)
  let pages: HTMLElement

  const scale = $derived(sizes[0] && width ? (Math.max(80, width - 2 * EDGE) / sizes[0].width) * zoom : 0)
  /** The section being read: the last one that starts on this page or before it. */
  const current = $derived(sections.reduce((last, s, i) => (s.spot && s.spot.page <= page ? i : last), -1))

  $effect(() => {
    let gone = false
    let close = () => {}
    const open = async () => {
      const task = await openPdf(src)
      close = () => void task.destroy()
      if (gone) return close()
      const opened = await task.promise
      const first = (await opened.getPage(1)).getViewport({ scale: 1 })
      if (gone) return
      // All like the first, until one is drawn and turns out different.
      sizes = Array.from({ length: opened.numPages }, () => ({ width: first.width, height: first.height }))
      doc = opened
      const found = await readSections(opened)
      if (!gone) sections = found
    }
    open().catch((e) => {
      if (!gone) failed = e?.name === 'PasswordException' ? 'This PDF is locked with a password.' : 'This PDF cannot be shown.'
    })
    return () => {
      gone = true
      close()
    }
  })

  const paper = (number: number) => pages.querySelector<HTMLElement>(`[data-page="${number}"]`)

  function show(spot: Spot | null) {
    const to = spot && paper(spot.page)
    if (to) pages.scrollTo({ top: to.offsetTop + spot.y * scale - EDGE })
  }

  async function go(dest: Dest) {
    if (doc) show(await find(doc, dest))
  }

  const link = (url: string) => openLink(url).catch((e) => console.warn(e))

  function scrolled() {
    const line = pages.scrollTop + pages.clientHeight / 3
    let at = 1
    for (const node of pages.querySelectorAll<HTMLElement>('[data-page]')) {
      if (node.offsetTop > line) break
      at = Number(node.dataset.page)
    }
    page = at
  }

  /** With the point `(px, py)` of the view staying where it is. */
  async function zoomBy(factor: number, px = pages.clientWidth / 2, py = pages.clientHeight / 3) {
    const next = Math.min(MOST, Math.max(LEAST, zoom * factor))
    const by = next / zoom
    const node = paper(page)
    if (by === 1 || !node) return
    const x = pages.scrollLeft + px - node.offsetLeft
    const y = pages.scrollTop + py - node.offsetTop
    zoom = next
    await tick()
    pages.scrollTo({ left: node.offsetLeft + x * by - px, top: node.offsetTop + y * by - py })
  }

  function wheel(e: WheelEvent) {
    if (!e.ctrlKey) return
    e.preventDefault()
    const box = pages.getBoundingClientRect()
    const turned = Math.min(120, Math.max(-120, e.deltaY))
    zoomBy(Math.exp(-turned * (Math.abs(turned) < 40 ? 0.01 : 0.002)), e.clientX - box.left, e.clientY - box.top)
  }
</script>

{#if sections.length && listed}
  <nav aria-label="Sections">
    {#each sections as section, i (i)}
      <button
        class={{ current: i === current }}
        style:padding-left="{10 + Math.min(section.depth, 5) * 14}px"
        title={section.title}
        disabled={!section.spot && !section.url}
        onclick={() => (section.spot ? show(section.spot) : link(section.url!))}
      >
        <span class="title">{section.title}</span>
        {#if section.spot}<span class="at">{section.spot.page}</span>{/if}
      </button>
    {/each}
  </nav>
{/if}

<div class="pages" bind:this={pages} bind:clientWidth={width} onscroll={scrolled} onwheel={wheel}>
  {#if failed}
    <p>{failed}</p>
  {:else if !doc}
    <p>Loading…</p>
  {:else if scale}
    {#each sizes as size, i (i)}
      <PdfPage {doc} number={i + 1} {size} {scale} onsize={(real) => (sizes[i] = real)} ongo={go} onlink={link} />
    {/each}
  {/if}
</div>

{#if doc}
  <div class="tools">
    {#if sections.length}
      <button title="Sections" aria-label="Sections" aria-pressed={listed} onclick={() => (listed = !listed)}><Icon name="view" size={16} /></button>
    {/if}
    <button title="Zoom out" aria-label="Zoom out" disabled={zoom <= LEAST} onclick={() => zoomBy(1 / 1.25)}><Icon name="minus" size={16} /></button>
    <button class="percent" title="Fit the width" onclick={() => zoomBy(1 / zoom)}>{Math.round(zoom * 100)}%</button>
    <button title="Zoom in" aria-label="Zoom in" disabled={zoom >= MOST} onclick={() => zoomBy(1.25)}><Icon name="plus" size={16} /></button>
    <span>{page} / {sizes.length}</span>
  </div>
{/if}

<style>
  nav {
    flex: 0 1 auto;
    max-height: 32%;
    padding: 6px;
    overflow: auto;
    border-bottom: 1px solid var(--line);
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 26px;
    padding-right: 10px;
    text-align: left;
  }
  nav .current {
    background: var(--selected);
  }
  .title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .at {
    color: var(--muted);
    font-size: 11px;
  }
  .pages {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    /* "safe", or the left of a page wider than the panel could not be scrolled to. */
    align-items: safe center;
    gap: 12px;
    min-height: 0;
    padding: 12px;
    overflow: auto;
    /* Always there: a bar that came and went would change the width, and with it the pages. */
    scrollbar-gutter: stable;
    background: var(--hover);
  }
  p {
    margin: 24px;
    color: var(--muted);
    text-align: center;
  }
</style>
