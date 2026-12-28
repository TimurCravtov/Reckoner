// The tabs, in one pane or in up to four side by side. Each pane has tabs of its own and shows one of them.
// A tab is known by its id. Nothing here changes what it is given.

export interface Pane {
  /** Stays the same for as long as the pane is there. */
  key: number
  open: number[]
  shown: number
}

export interface Screen {
  panes: Pane[]
  /** The shown tab of the pane in use. */
  active: number
}

export const MOST_PANES = 4
export const EMPTY: Screen = { panes: [], active: 0 }

/** The pane a tab is in, or -1. */
export const paneOf = (s: Screen, id: number) => s.panes.findIndex((p) => p.open.includes(id))

const put = (list: number[], at: number, id: number) => [...list.slice(0, at), id, ...list.slice(at)]
const setPane = (s: Screen, at: number, pane: Pane) => s.panes.map((p, i) => (i === at ? pane : p))

/** The panes without a tab: its neighbour shows instead, and a pane left empty goes. */
function without(panes: Pane[], id: number): Pane[] {
  return panes.flatMap((p) => {
    if (!p.open.includes(id)) return [p]
    const open = p.open.filter((o) => o !== id)
    if (!open.length) return []
    return [{ ...p, open, shown: p.shown === id ? open[Math.min(p.open.indexOf(id), open.length - 1)]! : p.shown }]
  })
}

/** A new tab, next to the one in use. It shows. */
export function add(s: Screen, id: number): Screen {
  const at = paneOf(s, s.active)
  const pane = s.panes[at]
  if (!pane) return { panes: [{ key: 1, open: [id], shown: id }], active: id }
  return { panes: setPane(s, at, { ...pane, open: put(pane.open, pane.open.indexOf(pane.shown) + 1, id), shown: id }), active: id }
}

/** Shows a tab in the pane it is in. */
export function pick(s: Screen, id: number): Screen {
  const at = paneOf(s, id)
  return at < 0 ? s : { panes: setPane(s, at, { ...s.panes[at]!, shown: id }), active: id }
}

/** Puts a tab in a pane of its own, left or right of pane `to`. As it was, if that changes nothing or there is no room. */
export function beside(s: Screen, id: number, to: number, side: 'left' | 'right'): Screen {
  const from = paneOf(s, id)
  if (from < 0 || !s.panes[to]) return s
  const alone = s.panes[from]!.open.length === 1
  if (alone ? from === to : s.panes.length >= MOST_PANES) return s
  // A tab that is alone brings its pane along.
  const key = alone ? s.panes[from]!.key : Math.max(...s.panes.map((p) => p.key)) + 1
  const own = { key, open: [id], shown: id }
  const panes = s.panes.flatMap((p, i) => {
    const rest = without([p], id)
    if (i !== to) return rest
    return side === 'left' ? [own, ...rest] : [...rest, own]
  })
  return { panes, active: id }
}

/** Moves a tab to a pane of its own, right of the one it is in. */
export const split = (s: Screen, id: number) => beside(s, id, paneOf(s, id), 'right')

/** Takes a pane away. Its tabs go to the one before it (those of the first, to the next). */
export function join(s: Screen, at: number): Screen {
  const gone = s.panes[at]
  if (!gone || s.panes.length < 2) return s
  const to = at ? at - 1 : 1
  const pane = s.panes[to]!
  const open = at ? [...pane.open, ...gone.open] : [...gone.open, ...pane.open]
  return { panes: setPane(s, to, { ...pane, open, shown: gone.shown }).filter((_, i) => i !== at), active: gone.shown }
}

/** Alt + click: out to a pane of its own, or back in from one. */
export function toggleSplit(s: Screen, id: number): Screen {
  const at = paneOf(s, id)
  return s.panes[at]?.open.length === 1 ? join(s, at) : split(s, id)
}

/** Puts a tab at a place in a pane's line. Its own place is counted among those it moves past. */
export function place(s: Screen, id: number, to: number, at: number): Screen {
  const from = paneOf(s, id)
  const pane = s.panes[to]
  if (from < 0 || !pane) return s
  const rest = pane.open.filter((o) => o !== id)
  const own = pane.open.indexOf(id)
  const open = put(rest, own >= 0 && at > own ? at - 1 : at, id)
  const panes = s.panes.flatMap((p, i) => (i === to ? [{ ...p, open, shown: id }] : without([p], id)))
  return { panes, active: id }
}

/** Where a dragged tab is let go: at a place in a pane's line, or on the pane, to join it or to stand beside it. */
export type Drop = { pane: number; at: number } | { pane: number; side: 'left' | 'right' | 'into' }

export function drop(s: Screen, id: number, to: Drop): Screen {
  if ('at' in to) return place(s, id, to.pane, to.at)
  if (to.side !== 'into') return beside(s, id, to.pane, to.side)
  return paneOf(s, id) === to.pane ? s : place(s, id, to.pane, Infinity)
}

/** Closes a tab. */
export function close(s: Screen, id: number): Screen {
  const at = paneOf(s, id)
  if (at < 0) return s
  const panes = without(s.panes, id)
  const stays = panes.some((p) => p.shown === s.active)
  return { panes, active: stays ? s.active : (panes[Math.min(at, panes.length - 1)]?.shown ?? 0) }
}

/** The next tab of the pane in use, going round; from a pane with one tab, the next pane. */
export function step(s: Screen, by: number): Screen {
  const at = paneOf(s, s.active)
  const round = (list: number[], now: number) => list[(now + by + list.length) % list.length]!
  const pane = s.panes[at]
  if (!pane) return s
  if (pane.open.length > 1) return pick(s, round(pane.open, pane.open.indexOf(pane.shown)))
  return { ...s, active: round(s.panes.map((p) => p.shown), at) }
}
