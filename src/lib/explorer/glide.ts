// Zooming the list smoothly. The list is laid out in its new size at once, which is quick however long it is. What is on
// screen then moves there from where it was, and grows or shrinks on the way.
import { time } from '../ui/motion'

const ROWS = '.rows > [role=row]'
/** What is in a row: its icon, and its words. */
const PARTS = ':scope > .icon, :scope > span.name, :scope > .note, .cell > *, .cell:not(.name)'
const EASE = 'cubic-bezier(0.2, 0.8, 0.2, 1)'

interface Look {
  box: DOMRect
  /** The size of its text as it is seen, which is another while it still moves. */
  text: number
}

const look = (node: HTMLElement): Look => {
  const box = node.getBoundingClientRect()
  return { box, text: parseFloat(getComputedStyle(node).fontSize) * (node.offsetHeight ? box.height / node.offsetHeight : 1) }
}

const parts = (row: HTMLElement) => [...row.querySelectorAll<HTMLElement>(PARTS)]

export class Glide {
  #running: Animation[] = []

  /** Remembers how the list looks now. What it gives back is called when the list has its new size and place. */
  from(list: HTMLElement): () => void {
    const duration = time(260)
    if (!duration) return () => {}
    const view = list.getBoundingClientRect()
    const rows = new Map<HTMLElement, DOMRect>()
    const looks = new Map<HTMLElement, Look>()
    for (const row of list.querySelectorAll<HTMLElement>(ROWS)) {
      const box = row.getBoundingClientRect()
      // Those near by may come into sight.
      if (box.bottom < view.top - view.height || box.top > view.bottom + view.height) continue
      rows.set(row, box)
      for (const part of parts(row)) looks.set(part, look(part))
    }
    const heads = new Map([...list.querySelectorAll<HTMLElement>('.head > *')].map((head) => [head, head.getBoundingClientRect().left]))
    return () => this.#go(list, duration, rows, looks, heads)
  }

  /** What still moves is put where it belongs, so that it can be measured. */
  stop() {
    for (const animation of this.#running) animation.cancel()
    this.#running = []
  }

  #go(list: HTMLElement, duration: number, rows: Map<HTMLElement, DOMRect>, looks: Map<HTMLElement, Look>, heads: Map<HTMLElement, number>) {
    const view = list.getBoundingClientRect()
    const moves: [HTMLElement, Keyframe, string][] = []

    // All is measured before anything moves.
    for (const row of list.querySelectorAll<HTMLElement>(ROWS)) {
      const now = row.getBoundingClientRect()
      const was = rows.get(row)
      if (was ? Math.min(now.top, was.top) > view.bottom || Math.max(now.bottom, was.bottom) < view.top : now.top > view.bottom || now.bottom < view.top) continue
      if (!was) {
        moves.push([row, { opacity: 0 }, '0 0'])
        continue
      }
      const grid = row.parentElement!.parentElement!.classList.contains('grid')
      // A line of the details stays as wide, so it only moves; what is in it grows.
      const scale = grid ? was.width / now.width : 1
      const [x, y] = [was.left, grid ? was.top : (was.top + was.bottom - now.height) / 2]
      moves.push([row, { transform: `translate(${x - now.left}px, ${y - now.top}px) scale(${scale})` }, '0 0'])
      for (const part of parts(row)) {
        const old = looks.get(part)
        if (!old) continue
        const { box, text } = look(part)
        if (!box.width || !old.box.width) continue
        const icon = part.classList.contains('icon')
        const size = (icon ? old.box.width / box.width : old.text / text) / scale
        // Text keeps to the side that it is set to.
        const across = icon || grid ? 0.5 : part.classList.contains('size') ? 1 : 0
        const at = (part: DOMRect, row: number) => part.left + part.width * across - row
        const move = [at(old.box, x) / scale - at(box, now.left), (old.box.top - y) / scale - (box.top - now.top)]
        moves.push([part, { transform: `translate(${move[0]}px, ${move[1]}px) scale(${size})` }, `${across * 100}% 0`])
      }
    }
    for (const [head, left] of heads) if (head.isConnected) moves.push([head, { transform: `translateX(${left - head.getBoundingClientRect().left}px)` }, '0 0'])

    this.#running = moves.map(([node, start, transformOrigin]) =>
      node.animate([{ transformOrigin, ...start }, { transformOrigin, ...('opacity' in start ? { opacity: getComputedStyle(node).opacity } : { transform: 'none' }) }], { duration, easing: EASE }),
    )
  }
}
