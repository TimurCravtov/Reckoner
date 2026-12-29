<script lang="ts">
  // The top of the main page. Widgets are dragged to any place in the grid (spots.ts), and resized by their corner.
  import { tick, untrack } from 'svelte'
  import { scale } from 'svelte/transition'
  import { pick } from '../backend/pick'
  import { showMenu } from '../explorer/actions.svelte'
  import { explorer } from '../explorer/explorer.svelte'
  import { TASKS } from '../explorer/places'
  import type { View } from '../explorer/view.svelte'
  import { isAndroid } from '../platform/platform'
  import { settings } from '../settings/settings.svelte'
  import Icon from '../ui/Icon.svelte'
  import type { Items } from '../ui/Menu.svelte'
  import { time } from '../ui/motion'
  import Clock from './Clock.svelte'
  import LoadGraph from './LoadGraph.svelte'
  import Note from './Note.svelte'
  import Pin from './Pin.svelte'
  import SpeedTest from './SpeedTest.svelte'
  import { closeRows, layOut, moveTo, pushIn, settle, settleNear, type Size, type Sizes, type Spot, type Spots } from './spots'
  import { add, has, pin, remove, SINGLE, type Widget } from './widgets.svelte'

  let { view }: { view: View } = $props()

  // As in the styles below.
  const [GAP, ROW, COLUMN] = [10, 76, 70]
  const LEAST: Size = [2, 1]
  const MOST_ROWS = 6
  const NAMED: [string, Size][] = [['Small', [3, 1]], ['Medium', [3, 2]], ['Wide', [6, 2]], ['Large', [6, 4]]]
  const SMOOTH = 'cubic-bezier(0.2, 0.8, 0.2, 1)'
  /** A little past the end, and back. */
  const BOUNCE = 'cubic-bezier(0.3, 1.5, 0.45, 1)'

  let grid = $state<HTMLElement>()
  let width = $state(0)
  /** A multiple of three, which is how wide most widgets are, so that they fill the row. */
  const columns = $derived(Math.max(1, Math.floor((width + GAP) / (COLUMN + GAP) / 3)) * 3)
  const unit = $derived((width + GAP) / columns)

  /** What is held, to move it or, by its corner, to resize it. It is a drag once `on`, and no longer a click. */
  interface Drag {
    id: string
    on: boolean
    /** Where the pointer went down in the grid, and how far that is from the widget's corner. */
    from: { x: number; y: number }
    grip: { x: number; y: number }
    /** How far the card is from its place, when it is moved. */
    by: { x: number; y: number }
    /** Degrees it leans by while it is moved sideways. */
    lean: number
    /** The size it will have, and has under the pointer, when it is resized. */
    size?: Size
    w: number
    h: number
  }
  let drag = $state<Drag | null>(null)
  /** The places while one is dragged. They are kept when it is let go. */
  let trying = $state.raw<Spots | null>(null)
  /** Where they were when it was taken hold of: each time it moves on, the others get their places back first. */
  let before: Spots = {}
  /** What is under the pointer when it is let go was not clicked. */
  let dropped = false
  let still = 0
  /** Where the pointer was last, for when the page scrolls under it. */
  let last: PointerEvent

  const sizeOf = (w: Widget): Size => {
    const [across, down] = drag?.id === w.id && drag.size ? drag.size : w.size
    return [Math.min(across, columns), down]
  }
  const sizes = $derived<Sizes>(Object.fromEntries(settings.widgets.map((w) => [w.id, sizeOf(w)])))
  const laidOut = $derived(layOut(settings.widgets.map((w) => w.id), sizes, columns, settings.widgetSpots[columns] ?? {}))
  const spots = $derived(trying ?? tidy(laidOut, sizes))

  /** Without gaps, or at least without empty rows. */
  function tidy(at: Spots, of: Sizes) {
    return (settings.widgetsPacked ? settle : closeRows)(at, of)
  }
  /** With `id` of another size: what it then covers moves along, or aside. */
  const grown = (id: string, at: Spots, of: Sizes) => (settings.widgetsPacked && pushIn(id, at[id]!, at, of, columns)) || moveTo(id, at[id]!, at, of, columns)

  const slots = () => [...(grid?.querySelectorAll<HTMLElement>('.slot') ?? [])]
  const slotOf = (id: string) => slots().find((slot) => slot.dataset.widget === id)!

  /** Changes something, and lets each widget glide from where it was, also in the middle of an earlier glide. */
  async function glide(change: () => void) {
    const place = (slot: HTMLElement) => {
      const [{ x, y, width, height }, { left, top }] = [slot.getBoundingClientRect(), grid!.getBoundingClientRect()]
      return { x: x - left, y: y - top, width, height }
    }
    const was = new Map(slots().map((slot) => [slot.dataset.widget!, place(slot)]))
    change()
    await tick()
    const duration = time(340)
    if (!duration || !grid) return
    for (const slot of slots()) {
      const id = slot.dataset.widget!
      // Removed, and on its way out.
      if (!sizes[id]) continue
      for (const animation of slot.getAnimations()) animation.cancel()
      const [a, b] = [was.get(id), place(slot)]
      if (!a) slot.animate([{ opacity: 0, scale: 0.7 }, { opacity: 1, scale: 1 }], { duration: time(380), easing: BOUNCE })
      else if (Math.abs(a.x - b.x) > 1 || Math.abs(a.y - b.y) > 1 || Math.abs(a.width - b.width) > 1 || Math.abs(a.height - b.height) > 1) {
        // Of the one that is held, only the outline goes: the card itself is under the pointer.
        const goes = drag?.on && drag.id === id ? slot.querySelector('.ghost') : slot
        goes?.animate([{ translate: `${a.x - b.x}px ${a.y - b.y}px`, width: `${a.width}px`, height: `${a.height}px` }, { translate: '0 0', width: `${b.width}px`, height: `${b.height}px` }], { duration, easing: BOUNCE })
      }
    }
  }

  // With more or less room, they glide to their places for it.
  $effect.pre(() => {
    void columns
    untrack(() => slots().length && void glide(() => {}))
  })

  const keep = (at: Spots, of: Sizes) => (settings.widgetSpots[columns] = tidy(at, of))

  const inGrid = (e: PointerEvent) => {
    const { left, top } = grid!.getBoundingClientRect()
    return { x: e.clientX - left, y: e.clientY - top }
  }

  function hold(e: PointerEvent, { id }: Widget, corner = false) {
    // A finger scrolls the page.
    if (e.button || drag || e.pointerType === 'touch') return
    if (corner) e.preventDefault()
    else if ((e.target as Element).closest('textarea, .corner')) return
    const slot = slotOf(id)
    const from = inGrid(e)
    before = spots
    drag = {
      id, on: false, from, by: { x: 0, y: 0 }, lean: 0, size: corner ? sizes[id] : undefined, w: slot.offsetWidth, h: slot.offsetHeight,
      grip: { x: from.x - slot.offsetLeft - (corner ? slot.offsetWidth : 0), y: from.y - slot.offsetTop - (corner ? slot.offsetHeight : 0) },
    }
  }

  const between = (least: number, value: number, most: number) => Math.min(most, Math.max(least, value))

  // Heard by the window, as the pointer gets ahead of the card.
  async function move(e: PointerEvent) {
    if (!drag) return
    // It was let go outside the window.
    if (!e.buttons) return letGo(true)
    const at = inGrid(e)
    if (!drag.on) {
      if (Math.hypot(at.x - drag.from.x, at.y - drag.from.y) < 6) return
      drag.on = true
      last = e
      requestAnimationFrame(scroll)
    }
    last = e
    const { id, grip } = drag
    const [column, row] = spots[id]!
    if (drag.size) {
      const [w, h] = [at.x - grip.x - column * unit, at.y - grip.y - row * (ROW + GAP)]
      const most = columns - column
      drag.w = between(LEAST[0] * unit - GAP, w, most * unit - GAP)
      drag.h = between(ROW, h, MOST_ROWS * (ROW + GAP) - GAP)
      const size: Size = [between(LEAST[0], Math.round((w + GAP) / unit), most), between(LEAST[1], Math.round((h + GAP) / (ROW + GAP)), MOST_ROWS)]
      if (size[0] === drag.size[0] && size[1] === drag.size[1]) return
      return glide(() => {
        drag!.size = size
        trying = grown(id, before, sizes)
      })
    }
    const to: Spot = [Math.round((at.x - grip.x) / unit), Math.round((at.y - grip.y) / (ROW + GAP))]
    const next = (settings.widgetsPacked ? settleNear : moveTo)(id, to, before, sizes, columns)
    if (next[id]![0] !== column || next[id]![1] !== row) await glide(() => (trying = next))
    // The card stays under the pointer, wherever its place is now.
    if (!drag) return
    if (time(1)) drag.lean = between(-5, e.movementX * 0.6, 5)
    clearTimeout(still)
    still = window.setTimeout(() => drag && (drag.lean = 0), 90)
    drag.by = { x: at.x - grip.x - spots[id]![0] * unit, y: at.y - grip.y - spots[id]![1] * (ROW + GAP) }
  }

  /** Held near the top or the bottom of the page, it scrolls on. */
  function scroll() {
    const page = grid?.closest('.page')
    if (!drag?.on || !page) return
    const { top, bottom } = page.getBoundingClientRect()
    const EDGE = 44
    const step = last.clientY < top + EDGE ? last.clientY - top - EDGE : last.clientY > bottom - EDGE ? last.clientY - bottom + EDGE : 0
    const was = page.scrollTop
    page.scrollTop += Math.sign(step) * Math.min(12, Math.ceil(Math.abs(step) / 4))
    if (page.scrollTop !== was) void move(last)
    requestAnimationFrame(scroll)
  }

  /** Put down, it goes from under the pointer to its place, or, not kept, all go back to where they were. */
  async function letGo(kept: boolean) {
    if (!drag) return
    const { id, on, size, by, w, h, lean } = drag
    if (on) {
      dropped = true
      setTimeout(() => (dropped = false))
    }
    await glide(() => {
      if (kept && trying) keep(trying, sizes)
      if (kept && size) settings.widgets.find((w) => w.id === id)!.size = size
      drag = trying = null
    })
    const slot = slotOf(id)
    if (!on || !slot || !time(1)) return
    const from = size ? { width: `${w}px`, height: `${h}px` } : { translate: `${by.x}px ${by.y}px`, rotate: `${lean}deg`, scale: 1.04 }
    const to = size ? { width: `${slot.offsetWidth}px`, height: `${slot.offsetHeight}px` } : { translate: '0 0', rotate: '0deg', scale: 1 }
    // Above the others until it is there.
    slot.animate([{ zIndex: 2 }, { zIndex: 2 }], { duration: time(420) })
    slot.querySelector('.card')!.animate([from, to], { duration: time(420), easing: BOUNCE })
  }

  function resize(widget: Widget, size: Size) {
    const now = { ...sizes, [widget.id]: size }
    void glide(() => {
      keep(grown(widget.id, spots, now), now)
      widget.size = size
    })
  }

  /** Turned off, they stay where they are then. */
  const turnPacked = () =>
    void glide(() => {
      settings.widgetSpots[columns] = spots
      settings.widgetsPacked = !settings.widgetsPacked
    })

  async function choose(what: 'files' | 'folders') {
    await view.run(async () => {
      const paths = await pick(what)
      await glide(() => paths.forEach((path) => pin(path, what === 'folders')))
    })
  }

  const addMenu = (): Items => [
    ...SINGLE.map(([kind, label]) => ({ label, checked: has(kind), action: () => void glide(() => (has(kind) ? remove((w) => w.kind === kind) : add(kind))) })),
    'line',
    { label: 'New note', action: () => void glide(() => add('note', { text: '' })) },
    // On a phone, and anywhere else, a right click on a file or folder pins it too.
    ...(isAndroid ? [] : ([{ label: 'Pin files…', action: () => choose('files') }, { label: 'Pin folders…', action: () => choose('folders') }] satisfies Items)),
    'line',
    { label: 'Close gaps automatically', checked: settings.widgetsPacked, action: turnPacked },
  ]

  function menu(e: MouseEvent, widget?: Widget) {
    // A note has the menu to copy and paste with.
    if (e.target instanceof HTMLTextAreaElement) return e.stopPropagation()
    e.preventDefault()
    e.stopPropagation()
    if (!widget) return showMenu(e, addMenu())
    const { id, kind, path, isDir } = widget
    showMenu(e, [
      ...(path
        ? ([
            ...(isDir ? [{ label: 'Open in new tab', action: () => explorer.openTab(path) }, { label: 'Open in split view', action: () => explorer.openBeside(path) }] : []),
            { label: 'Show in its folder', action: () => explorer.reveal(path) },
            'line',
          ] satisfies Items)
        : []),
      ...(kind === 'cpu' || kind === 'memory' ? ([{ label: 'Open Task manager', action: () => view.go(TASKS) }, 'line'] satisfies Items) : []),
      ...NAMED.map(([label, size]) => ({
        label, checked: widget.size.join() === size.join(), disabled: size[0] > columns, action: () => resize(widget, [...size]),
      })),
      'line',
      { label: path ? 'Unpin' : 'Remove', action: () => void glide(() => remove((w) => w.id === id)) },
    ])
  }

  function below(e: MouseEvent) {
    const { left, bottom } = (e.currentTarget as Element).getBoundingClientRect()
    showMenu({ x: left, y: bottom + 4 }, addMenu())
  }

  function escape(e: KeyboardEvent) {
    if (e.key === 'Escape') letGo(false)
  }
</script>

<svelte:window onpointermove={move} onpointerup={() => letGo(true)} onpointercancel={() => letGo(false)} onblur={() => letGo(false)} onkeydown={escape} />

<h2>Widgets <button class="add" onclick={below}><Icon name="plus" size={14} /> Add</button></h2>
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events (it only stops the click at the end of a drag) -->
<div
  class={['widgets', { moving: drag?.on && !drag.size, sizing: drag?.size }]}
  style:--columns={columns}
  bind:this={grid}
  bind:clientWidth={width}
  oncontextmenu={(e) => menu(e)}
  onclickcapture={(e) => dropped && (e.preventDefault(), e.stopPropagation())}
>
  {#if width}
    {#each settings.widgets as widget, i (widget.id)}
      {const { id, kind } = $derived(widget)}
      {const [w, h] = $derived(sizes[id] ?? [1, 1])}
      {const [x, y] = $derived(spots[id] ?? [0, 0])}
      {const mine = $derived(drag?.on && drag.id === id ? drag : null)}
      <!-- svelte-ignore a11y_no_static_element_interactions (the menu has the sizes too) -->
      <div class={['slot', { held: mine }]} data-widget={id} style:grid-area="{y + 1} / {x + 1} / span {h} / span {w}" style:--i={i} out:scale={{ start: 0.7, duration: time(200) }} oncontextmenu={(e) => menu(e, widget)}>
        {#if mine}<span class="ghost"></span>{/if}
        <div
          class="card"
          style:width={mine?.size && `${mine.w}px`}
          style:height={mine?.size && `${mine.h}px`}
          style:translate={mine && !mine.size ? `${mine.by.x}px ${mine.by.y}px` : undefined}
          style:rotate={mine && !mine.size ? `${mine.lean}deg` : undefined}
          onpointerdown={(e) => hold(e, widget)}
        >
          {#if kind === 'clock'}
            <Clock />
          {:else if kind === 'speed'}
            <SpeedTest />
          {:else if kind === 'note'}
            <Note {id} text={widget.text ?? ''} />
          {:else if kind === 'pin'}
            <Pin {view} path={widget.path!} isDir={!!widget.isDir} />
          {:else}
            <LoadGraph of={kind} />
          {/if}
          <span class="corner" title="Drag to resize" aria-hidden="true" onpointerdown={(e) => hold(e, widget, true)}></span>
        </div>
      </div>
    {/each}
  {/if}
</div>

<style>
  h2 {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    margin: 14px 0 6px;
    font-size: 14px;
    font-weight: 600;
  }
  .add {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 400;
  }
  .add :global(svg) {
    transition: rotate 240ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .add:hover :global(svg) {
    rotate: 90deg;
  }
  .widgets {
    position: relative;
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    grid-auto-rows: 76px;
    gap: 10px;
  }
  .slot {
    position: relative;
    min-width: 0;
  }
  .card {
    position: relative;
    width: 100%;
    height: 100%;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--panel);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
    container-type: size;
    animation: arrive 320ms cubic-bezier(0.2, 0.8, 0.2, 1) calc(min(var(--i, 0), 14) * 28ms) backwards;
    transition: scale 200ms cubic-bezier(0.3, 1.5, 0.45, 1), rotate 180ms ease-out, box-shadow 200ms ease, border-color 160ms ease;
  }
  .slot:hover .card {
    border-color: var(--selected-line);
  }
  .moving .held .card {
    scale: 1.04;
  }
  .held {
    z-index: 2;
  }
  .slot.held .card {
    border-color: var(--accent);
    box-shadow: 0 10px 28px rgb(0 0 0 / 0.35);
  }
  .moving,
  .moving :global(button) {
    cursor: grabbing;
  }
  .sizing,
  .sizing :global(button) {
    cursor: nwse-resize;
  }
  /* The place it will take. */
  .ghost {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    border: 2px dashed var(--muted);
    border-radius: 10px;
    opacity: 0.6;
  }
  .corner {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 20px;
    height: 20px;
    cursor: nwse-resize;
  }
  .corner::after {
    position: absolute;
    right: 5px;
    bottom: 5px;
    width: 8px;
    height: 8px;
    border: solid var(--muted);
    border-width: 0 2px 2px 0;
    border-radius: 0 0 4px;
    content: '';
    opacity: 0;
    transition: opacity 120ms ease;
  }
  .slot:hover .corner::after {
    opacity: 1;
  }
</style>
