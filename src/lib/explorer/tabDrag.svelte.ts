// Dragging a tab: along its line, to the line of another pane, or onto a pane, to join it or to stand beside it.
import { explorer } from './explorer.svelte'
import type { Drop } from './panes'

export const tabDrag = $state({
  /** The tab in hand, or 0. */
  id: 0,
  name: '',
  x: 0,
  y: 0,
  /** Where it would go if it were let go now. */
  drop: null as Drop | null,
})

/** How far the pointer goes before a click becomes a drag. */
const SLACK = 6
/** This close to the end of a line that has more tabs, it scrolls. */
const EDGE = 40

function under(x: number, y: number): Drop | null {
  const hit = document.elementFromPoint(x, y)
  const box = hit?.closest<HTMLElement>('[data-pane]')
  if (!hit || !box) return null
  const pane = Number(box.dataset.pane)

  if (hit.closest('.strip')) {
    const line = box.querySelector<HTMLElement>('.tabs')!
    const { left, right } = line.getBoundingClientRect()
    if (x < left + EDGE) line.scrollLeft -= 8
    else if (x > right - EDGE) line.scrollLeft += 8
    const tabs = [...line.querySelectorAll('.tab')].map((tab) => tab.getBoundingClientRect())
    return { pane, at: tabs.filter((tab) => x > tab.left + tab.width / 2).length }
  }

  const { left, width } = box.getBoundingClientRect()
  const along = (x - left) / width
  return { pane, side: along < 0.3 ? 'left' : along > 0.7 ? 'right' : 'into' }
}

export function startTabDrag(down: PointerEvent, id: number, name: string) {
  if (down.button !== 0 || tabDrag.id) return
  let frame = 0

  // Every frame, not every move: a line also scrolls while the pointer rests at its end.
  const look = () => {
    const drop = under(tabDrag.x, tabDrag.y)
    tabDrag.drop = drop && explorer.canDrop(id, drop) ? drop : null
    frame = requestAnimationFrame(look)
  }

  const move = (e: PointerEvent) => {
    if (!tabDrag.id && Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) < SLACK) return
    Object.assign(tabDrag, { id, name, x: e.clientX, y: e.clientY })
    if (!frame) look()
  }

  const end = (drop: Drop | null) => {
    cancelAnimationFrame(frame)
    for (const [event, listener] of listeners) removeEventListener(event, listener as EventListener, true)
    if (!tabDrag.id) return
    // Letting go is no click on the tab under the pointer.
    const swallow = (e: Event) => e.stopPropagation()
    addEventListener('click', swallow, true)
    setTimeout(() => removeEventListener('click', swallow, true))
    Object.assign(tabDrag, { id: 0, drop: null })
    if (drop) explorer.drop(id, drop)
  }

  const listeners: [string, (e: never) => void][] = [
    ['pointermove', move],
    ['pointerup', () => end($state.snapshot(tabDrag.drop) as Drop | null)],
    ['pointercancel', () => end(null)],
    // Of the window only: things in the page lose the focus too, as when the button goes down.
    ['blur', (e: FocusEvent) => e.target === window && end(null)],
    ['keydown', (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || !tabDrag.id) return
      e.stopPropagation()
      end(null)
    }],
  ]
  for (const [event, listener] of listeners) addEventListener(event, listener as EventListener, true)
}
