<script lang="ts">
  // The squares of a tab with its widgets, which can be dragged to others. Those in the way move aside.
  import type { Snippet } from 'svelte'
  import { COLUMNS, put, ROWS, WIDGETS, type Placed, type Widget } from './own'

  interface Props {
    places: Placed[]
    /** Between the squares, in pixels. */
    gap?: number
    /** Whether the squares show all the time, and not only while something is dragged. */
    squares?: boolean
    onmove: (places: Placed[]) => void
    item: Snippet<[Widget]>
  }

  let { places, gap = 8, squares = false, onmove, item }: Props = $props()

  let board: HTMLDivElement
  /** What is in the hand, and how far from its place, in percent of its own size. */
  let held = $state<{ widget: Widget; x: number; y: number } | null>(null)
  /** How it would be if it were let go now. */
  let next = $state.raw<Placed[] | null>(null)
  /** A click also comes when a button was dragged. */
  let dragged = false

  const now = (placed: Placed) => (held?.widget === placed.widget ? placed : (next?.find((each) => each.widget === placed.widget) ?? placed))
  const target = $derived(held && (next ?? places).find((placed) => placed.widget === held!.widget))

  function box({ widget, x, y }: Placed) {
    const [width, height] = WIDGETS[widget].size
    const along = (from: number, squares: number, of: number) => [`calc((100% + ${gap}px) * ${from / of})`, `calc((100% + ${gap}px) * ${squares / of} - ${gap}px)`]
    const [left, wide] = along(x, width, COLUMNS)
    const [top, high] = along(y, height, ROWS)
    return `left: ${left}; top: ${top}; width: ${wide}; height: ${high}`
  }

  function press(down: PointerEvent, placed: Placed) {
    if (down.button !== 0 || (down.target as Element).closest('input')) return
    // The island itself is not dragged by its widgets.
    down.stopPropagation()
    const node = down.currentTarget as HTMLElement
    const [mine, all] = [node.getBoundingClientRect(), board.getBoundingClientRect()]
    const [width, height] = WIDGETS[placed.widget].size
    /** From one square to the next, on the screen. One as wide as the board has nowhere to go. */
    const step = {
      x: width < COLUMNS ? (all.width - mine.width) / (COLUMNS - width) : Infinity,
      y: height < ROWS ? (all.height - mine.height) / (ROWS - height) : Infinity,
    }
    let at = `${placed.x} ${placed.y}`
    const stop = new AbortController()

    const move = (e: PointerEvent) => {
      const [x, y] = [e.clientX - down.clientX, e.clientY - down.clientY]
      if (!held) {
        if (Math.hypot(x, y) < 5) return
        node.setPointerCapture(down.pointerId)
      }
      held = { widget: placed.widget, x: (x / mine.width) * 100, y: (y / mine.height) * 100 }
      const to = { x: placed.x + Math.round(x / step.x), y: placed.y + Math.round(y / step.y) }
      if (at === `${to.x} ${to.y}`) return
      at = `${to.x} ${to.y}`
      // Where it cannot be, it keeps the last place where it could.
      next = put(places, placed.widget, to.x, to.y) ?? next
    }
    const release = (e: PointerEvent) => {
      stop.abort()
      if (!held) return
      dragged = true
      setTimeout(() => (dragged = false))
      if (next && e.type === 'pointerup') onmove(next)
      held = next = null
    }
    addEventListener('pointermove', move, { signal: stop.signal })
    addEventListener('pointerup', release, { signal: stop.signal })
    addEventListener('pointercancel', release, { signal: stop.signal })
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={['board', { squares: squares || held }]} bind:this={board} onclickcapture={(e) => dragged && (e.stopPropagation(), e.preventDefault())}>
  {#each { length: COLUMNS * ROWS }, i}<i style={box({ widget: 'date', x: i % COLUMNS, y: Math.floor(i / COLUMNS) })}></i>{/each}
  {#if target}<i class="target" style={box(target)}></i>{/if}
  {#each places as placed (placed.widget)}
    {const mine = $derived(held?.widget === placed.widget ? held : null)}
    <div
      class={['place', { held: mine }]}
      data-widget={placed.widget}
      style={box(now(placed))}
      style:translate={mine ? `${mine.x}% ${mine.y}%` : undefined}
      onpointerdown={(e) => press(e, placed)}
      ondragstart={(e) => e.preventDefault()}
    >
      {@render item(placed.widget)}
    </div>
  {/each}
</div>

<style>
  .board {
    position: relative;
    flex: 1;
    min-height: 0;
    height: 100%;
  }
  i {
    position: absolute;
    border: 1px dashed color-mix(in srgb, currentColor 22%, transparent);
    border-radius: 9px;
    opacity: 0;
    pointer-events: none;
    transition: opacity 160ms ease;
  }
  .squares i {
    opacity: 1;
  }
  .squares .target {
    border: 2px solid var(--tint, var(--accent));
    opacity: 0.8;
    transition: left 200ms cubic-bezier(0.2, 0.9, 0.3, 1), top 200ms cubic-bezier(0.2, 0.9, 0.3, 1);
  }
  .place {
    position: absolute;
    display: flex;
    cursor: grab;
    touch-action: none;
    --move: 280ms cubic-bezier(0.3, 1.25, 0.5, 1);
    transition: left var(--move), top var(--move), translate var(--move), scale 200ms ease;
  }
  .place > :global(*) {
    flex: 1;
    min-width: 0;
  }
  .held {
    z-index: 1;
    cursor: grabbing;
    filter: drop-shadow(0 4px 10px rgb(0 0 0 / 0.45));
    scale: 1.05;
    transition: scale 200ms ease;
  }
</style>
