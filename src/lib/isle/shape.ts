// How big the island is, where it sticks, and how it says things. Nothing here knows about the page, so it can be
// tested on its own. Places are measured from the corner of the part of the screen that is free for windows.

export interface Size {
  width: number
  height: number
}

export type Side = 'top' | 'bottom' | 'left' | 'right'

/** Where it sticks: `at` is how far along that side its middle is, from 0 to 1. */
export interface Spot {
  side: Side
  at: number
}

/** What it shows while it is open: one of its tabs, or a list to choose from. */
export type Page = 'home' | 'controls' | 'scripts' | 'apps' | 'outputs'

export interface Mood {
  open: boolean
  page: Page
  /** A new song has just begun. */
  peeking: boolean
  music: boolean
  /** Whether the brightness can be set, which takes a line of its own. */
  dims: boolean
  /** How many outputs there are to choose from. */
  outputs: number
  scripts: number
}

const OPEN = 336
const TALLEST = 280
/** Across the drop it turns into while it is dragged. */
export const DROP = 64

export const lies = (side: Side) => side === 'top' || side === 'bottom'

export function shapeOf({ open, page, peeking, music, dims, outputs, scripts }: Mood, side: Side): Size {
  if (open) {
    const height = { home: music ? 170 : 128, controls: dims ? 196 : 162, scripts: 88 + 30 * Math.min(4, scripts), apps: TALLEST, outputs: Math.min(TALLEST, 56 + 30 * outputs) }
    return { width: OPEN, height: height[page] }
  }
  if (peeking && music) return { width: 330, height: 52 }
  if (!lies(side)) return music ? { width: 36, height: 82 } : { width: 38, height: 122 }
  return music ? { width: 216, height: 34 } : { width: 204, height: 32 }
}

/** The window needs more: the shape runs out along the edge, swings past its size, and throws a shadow once it is big. */
export function roomFor({ width, height }: Size, side: Side): Size {
  const big = width > 220
  const [along, away] = big ? [64, 44] : [38, 10]
  return lies(side) ? { width: width + along, height: height + away } : { width: width + away, height: height + along }
}

const between = (value: number, least: number, most: number) => (most < least ? (least + most) / 2 : Math.min(most, Math.max(least, value)))

/** How far along its side the middle is. Not so near a corner that it could not open there. */
export function along({ side, at }: Spot, area: Size): number {
  const [length, most] = lies(side) ? [area.width, OPEN] : [area.height, TALLEST]
  return between(at * length, most / 2 + 32, length - most / 2 - 32)
}

/** The part of the screen the window is there for, so that a shape of this size sits on its spot, in the middle of its side. */
export function windowFor(spot: Spot, shape: Size, area: Size) {
  const { width, height } = roomFor(shape, spot.side)
  const middle = along(spot, area)
  const x = lies(spot.side) ? middle - width / 2 : spot.side === 'left' ? 0 : area.width - width
  const y = lies(spot.side) ? (spot.side === 'top' ? 0 : area.height - height) : middle - height / 2
  return { x, y, width, height }
}

/** How far a point is from each side, the nearest first. */
export function sides(x: number, y: number, area: Size): [Side, number][] {
  const far: [Side, number][] = [['top', y], ['bottom', area.height - y], ['left', x], ['right', area.width - x]]
  return far.sort((a, b) => a[1] - b[1])
}

/** The spot nearest to a point. */
export function spotAt(x: number, y: number, area: Size): Spot {
  const side = sides(x, y, area)[0]![0]
  const spot = { side, at: lies(side) ? x / area.width : y / area.height }
  return { side, at: along(spot, area) / (lies(side) ? area.width : area.height) }
}

/** The middle of a drop that just touches its spot. */
export function touching(spot: Spot, area: Size): { x: number; y: number } {
  const middle = along(spot, area)
  const off = DROP / 2
  if (spot.side === 'top') return { x: middle, y: off }
  if (spot.side === 'bottom') return { x: middle, y: area.height - off }
  return { x: spot.side === 'left' ? off : area.width - off, y: middle }
}

/** 187 becomes "3:07". */
export function clock(seconds: number): string {
  const all = Math.max(0, Math.floor(seconds))
  const [hours, minutes, rest] = [Math.floor(all / 3600), Math.floor(all / 60) % 60, String(all % 60).padStart(2, '0')]
  return hours ? `${hours}:${String(minutes).padStart(2, '0')}:${rest}` : `${minutes}:${rest}`
}

/** "Spotify.exe" becomes "Spotify". Some apps go by a number or a long code, which says nothing to anybody. */
export function appName(id: string): string {
  const name = /([^\\/!]+)\.exe$/i.exec(id)?.[1] ?? /^[^!_]*?([A-Za-z]+)_[a-z0-9]+!/.exec(id)?.[1] ?? ''
  return name && name[0]!.toUpperCase() + name.slice(1)
}
