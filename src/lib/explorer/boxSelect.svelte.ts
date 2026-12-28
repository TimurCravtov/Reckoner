// Dragging over the list draws a box and selects what it touches. With Ctrl or Shift that is added to what was selected.
import { boxBetween, same, touches, type Box } from './picking'
import type { View } from './view.svelte'

/** How far the pointer goes before a click becomes a drag. */
const SLACK = 5
/** This close to the top or bottom, the list scrolls: the closer, the faster. */
const EDGE = 30

export class BoxSelect {
  /** The box on screen, measured from the start of the list's content, so that it scrolls along. */
  box = $state.raw<Box | null>(null)

  start(down: PointerEvent, list: HTMLElement, view: View) {
    // A finger scrolls. The column heads and the field for a new name have their own use for a drag.
    if (down.button !== 0 || down.pointerType === 'touch' || (down.target as Element).closest('.head, input')) return
    const frameOf = () => {
      const { left, top } = list.getBoundingClientRect()
      return { left: left + list.clientLeft, top: top + list.clientTop }
    }
    const corner = frameOf()
    // On the scroll bar.
    if (down.clientX >= corner.left + list.clientWidth || down.clientY >= corner.top + list.clientHeight) return

    const fromX = down.clientX - corner.left + list.scrollLeft
    const fromY = down.clientY - corner.top + list.scrollTop
    const before = view.picked
    const kept = down.ctrlKey || down.shiftKey ? before : new Set<string>()
    const { path } = view
    let { clientX: x, clientY: y } = down
    let frame = 0
    let measured: typeof view.shown | null = null
    let places: Box[] = []

    // Where the entries belong, not where an animation has them just now.
    const measure = () => {
      measured = view.shown
      places = [...list.querySelectorAll<HTMLElement>('.rows > [role=row]')].map((row) => {
        const parent = row.offsetParent as HTMLElement | null
        const [px, py] = parent && parent !== list ? [parent.offsetLeft, parent.offsetTop] : [0, 0]
        const left = px + row.offsetLeft
        const top = py + row.offsetTop
        return { left, top, right: left + row.offsetWidth, bottom: top + row.offsetHeight }
      })
    }

    // Every frame, not every move: the list also scrolls while the pointer rests at its edge.
    const look = () => {
      if (view.path !== path) return end()
      frame = requestAnimationFrame(look)
      if (measured !== view.shown) measure()
      const { left, top } = frameOf()
      const above = top + EDGE - y
      const below = y - (top + list.clientHeight - EDGE)
      if (above > 0) list.scrollTop -= Math.min(24, above / 2)
      else if (below > 0) list.scrollTop += Math.min(24, below / 2)

      // No further than the content, or the box itself would make the list longer.
      const toX = Math.min(list.scrollWidth, Math.max(0, x - left + list.scrollLeft))
      const toY = Math.min(list.scrollHeight, Math.max(0, y - top + list.scrollTop))
      this.box = boxBetween(fromX, fromY, toX, toY)
      const picked = new Set(kept)
      view.shown.forEach((entry, i) => places[i] && touches(this.box!, places[i]) && picked.add(entry.path))
      if (!same(picked, view.picked)) view.pick(picked)
    }

    const end = () => {
      cancelAnimationFrame(frame)
      for (const [event, listener] of listeners) removeEventListener(event, listener as EventListener, true)
      if (!frame) return
      this.box = null
      // Letting go is no click on what is under the pointer.
      const swallow = (e: Event) => e.stopPropagation()
      addEventListener('click', swallow, true)
      setTimeout(() => removeEventListener('click', swallow, true))
    }

    const listeners: [string, (e: never) => void][] = [
      ['pointermove', (e: PointerEvent) => {
        ;({ clientX: x, clientY: y } = e)
        if (!frame && Math.hypot(x - down.clientX, y - down.clientY) >= SLACK) look()
      }],
      ['pointerup', end],
      ['pointercancel', end],
      // Of the window only: things in the page lose the focus too, as when the button goes down.
      ['blur', (e: FocusEvent) => e.target === window && end()],
      ['keydown', (e: KeyboardEvent) => {
        if (e.key !== 'Escape' || !frame) return
        e.stopPropagation()
        end()
        view.pick(before)
      }],
    ]
    for (const [event, listener] of listeners) addEventListener(event, listener as EventListener, true)
  }
}
