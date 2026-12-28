// Working out which entries are selected. Nothing here knows about the page, so it can be tested on its own.

export interface Box {
  left: number
  top: number
  right: number
  bottom: number
}

/** The box between two corners, whichever way it was drawn. */
export const boxBetween = (ax: number, ay: number, bx: number, by: number): Box => ({
  left: Math.min(ax, bx),
  top: Math.min(ay, by),
  right: Math.max(ax, bx),
  bottom: Math.max(ay, by),
})

/** Touching is enough: an entry need not be all inside. */
export const touches = (a: Box, b: Box) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom

/** Everything from one entry to another, both included. If the first is gone, only the second. */
export function span(paths: string[], from: string | null, to: string): string[] {
  const a = from === null ? -1 : paths.indexOf(from)
  const b = paths.indexOf(to)
  return a < 0 ? [to] : paths.slice(Math.min(a, b), Math.max(a, b) + 1)
}

/** The set with this one added, or taken out if it was in. */
export function toggled(picked: ReadonlySet<string>, path: string): Set<string> {
  const next = new Set(picked)
  if (!next.delete(path)) next.add(path)
  return next
}

export const same = (a: ReadonlySet<string>, b: ReadonlySet<string>) => a.size === b.size && [...a].every((path) => b.has(path))
