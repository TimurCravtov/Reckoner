// The tabs, in one pane or in up to four side by side. Each pane has tabs of its own and shows one of them.
// A tab is known by its id. Nothing here changes what it is given.

export interface Pane {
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
    return [{ open, shown: p.shown === id ? open[Math.min(p.open.indexOf(id), open.length - 1)]! : p.shown }]
  })
}

/** A new tab, next to the one in use. It shows. */
export function add(s: Screen, id: number): Screen {
  const at = paneOf(s, s.active)
  const pane = s.panes[at]
  if (!pane) return { panes: [{ open: [id], shown: id }], active: id }
  return { panes: setPane(s, at, { open: put(pane.open, pane.open.indexOf(pane.shown) + 1, id), shown: id }), active: id }
}

/** Shows a tab in the pane it is in. */
export function pick(s: Screen, id: number): Screen {
  const at = paneOf(s, id)
  return at < 0 ? s : { panes: setPane(s, at, { ...s.panes[at]!, shown: id }), active: id }
}

/** Moves a tab to a pane of its own, right of the one it is in. As it was, if it has one or there is no room. */
export function split(s: Screen, id: number): Screen {
  const at = paneOf(s, id)
  if (at < 0 || s.panes[at]!.open.length < 2 || s.panes.length >= MOST_PANES) return s
  const panes = without(s.panes, id)
  panes.splice(at + 1, 0, { open: [id], shown: id })
  return { panes, active: id }
}

/** Takes a pane away. Its tabs go to the one before it (those of the first, to the next). */
export function join(s: Screen, at: number): Screen {
  const gone = s.panes[at]
  if (!gone || s.panes.length < 2) return s
  const to = at ? at - 1 : 1
  const pane = s.panes[to]!
  const open = at ? [...pane.open, ...gone.open] : [...gone.open, ...pane.open]
  return { panes: setPane(s, to, { open, shown: gone.shown }).filter((_, i) => i !== at), active: gone.shown }
}

/** Alt + click: out to a pane of its own, or back in from one. */
export function toggleSplit(s: Screen, id: number): Screen {
  const at = paneOf(s, id)
  return s.panes[at]?.open.length === 1 ? join(s, at) : split(s, id)
}

/** Puts a tab where another one is, in the same pane or a different one. */
export function move(s: Screen, id: number, target: number): Screen {
  if (id === target || paneOf(s, id) < 0 || paneOf(s, target) < 0) return s
  const from = s.panes[paneOf(s, id)]!.open
  const past = from.includes(target) && from.indexOf(id) < from.indexOf(target)
  const panes = without(s.panes, id).map((p) => {
    if (!p.open.includes(target)) return p
    return { open: put(p.open, p.open.indexOf(target) + (past ? 1 : 0), id), shown: id }
  })
  return { panes, active: id }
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
