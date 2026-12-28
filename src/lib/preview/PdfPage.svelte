<script lang="ts">
  // One page. It is drawn only while it is near what is on screen, as a long document would fill the memory.
  import type { PDFDocumentProxy } from 'pdfjs-dist'
  import type { Dest } from './pdf'
  import type { Size } from './panZoom'

  interface Props {
    doc: PDFDocumentProxy
    number: number
    size: Size
    scale: number
    /** The size it turned out to have. */
    onsize: (size: Size) => void
    ongo: (dest: Dest) => void
    onlink: (url: string) => void
  }

  let { doc, number, size, scale, onsize, ongo, onlink }: Props = $props()

  /** More than this takes too much memory; past it, a page gets softer instead. */
  const MOST_PIXELS = 16e6

  interface Link {
    left: number
    top: number
    width: number
    height: number
    dest: Dest
    url: string | null
  }

  let links = $state.raw<Link[]>([])
  let near = $state(false)
  let paper: HTMLElement

  $effect(() => {
    const eye = new IntersectionObserver(([seen]) => (near = seen!.isIntersecting), { root: paper.closest('.pages'), rootMargin: '60% 0px' })
    eye.observe(paper)
    return () => eye.disconnect()
  })

  $effect(() => {
    if (!near) return paper.querySelector('canvas')?.remove()
    let gone = false
    let stop = () => {}
    const draw = async (scale: number) => {
      const page = await doc.getPage(number)
      if (gone) return
      const plain = page.getViewport({ scale: 1 })
      if (plain.width !== size.width || plain.height !== size.height) onsize({ width: plain.width, height: plain.height })
      const sharp = Math.min(scale * devicePixelRatio, Math.sqrt(MOST_PIXELS / (plain.width * plain.height)))
      const viewport = page.getViewport({ scale: sharp })
      const canvas = document.createElement('canvas')
      canvas.width = Math.ceil(viewport.width)
      canvas.height = Math.ceil(viewport.height)
      const task = page.render({ canvas, viewport })
      stop = () => task.cancel()
      await task.promise
      if (gone) return
      // The old one stays, stretched, until the new one is ready.
      paper.querySelector('canvas')?.remove()
      paper.prepend(canvas)

      const found = await page.getAnnotations()
      if (gone) return
      links = found
        .filter((a) => a.subtype === 'Link' && (a.dest || a.url))
        .map((a) => {
          const [ax, ay] = plain.convertToViewportPoint(a.rect[0], a.rect[1]) as [number, number]
          const [bx, by] = plain.convertToViewportPoint(a.rect[2], a.rect[3]) as [number, number]
          const part = (from: number, to: number, all: number) => [(Math.min(from, to) / all) * 100, (Math.abs(to - from) / all) * 100] as const
          const [left, width] = part(ax, bx, plain.width)
          const [top, height] = part(ay, by, plain.height)
          return { left, top, width, height, dest: a.dest ?? null, url: a.url ?? null }
        })
    }
    // Drawing is called off on purpose when the page goes away or is zoomed.
    draw(scale).catch((e) => gone || console.warn(`Page ${number}:`, e))
    return () => {
      gone = true
      stop()
    }
  })
</script>

<div class="paper" data-page={number} bind:this={paper} style:width="{size.width * scale}px" style:height="{size.height * scale}px">
  {#each links as { left, top, width, height, dest, url }, i (i)}
    <button
      title={url ?? undefined}
      aria-label={url ?? 'Go to section'}
      style:left="{left}%"
      style:top="{top}%"
      style:width="{width}%"
      style:height="{height}%"
      onclick={() => (url ? onlink(url) : ongo(dest))}
    ></button>
  {/each}
</div>

<style>
  .paper {
    position: relative;
    flex: none;
    background: #fff;
    box-shadow: 0 1px 6px rgb(0 0 0 / 0.35);
  }
  .paper :global(canvas) {
    display: block;
    width: 100%;
    height: 100%;
  }
  button {
    position: absolute;
    min-width: 0;
    padding: 0;
    border: none;
    border-radius: 2px;
    background: none;
    cursor: pointer;
  }
  button:enabled:hover {
    background: rgb(0 95 184 / 0.18);
  }
</style>
