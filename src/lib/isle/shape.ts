// How big the island is, where it sticks, and how it says things. Nothing here knows about the page, so it can be
// tested on its own. Places are measured from the corner of the part of the screen that is free for windows.

import type { Tab } from './style'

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
export type Page = Tab | 'apps' | 'outputs'

export interface Mood {
  open: boolean
  /** A new song has just begun. */
  peeking: boolean
  music: boolean
}

/** What the person's settings do to its size. */
export interface Build {
  /** 1 is the usual size. */
  scale: number
  /** How many apps there is room for. */
  apps: number
  /** Whether the date is beside the time. */
  date: boolean
}

export const USUAL_BUILD: Build = { scale: 1, apps: 6, date: true }

const times = ({ width, height }: Size, by: number): Size => ({ width: Math.round(width * by), height: Math.round(height * by) })

/** Open, before it is scaled, it is as big whatever it shows: what does not fit scrolls. Only more apps make it wider. */
export const openSize = ({ apps }: Build): Size => ({ width: 336 + Math.max(0, apps - 6) * 38, height: 196 })
/** Across the drop it turns into while it is dragged. */
export const DROP = 64

export const lies = (side: Side) => side === 'top' || side === 'bottom'

export function shapeOf({ open, peeking, music }: Mood, side: Side, build = USUAL_BUILD): Size {
  const usual = () => {
    if (open) return openSize(build)
    if (peeking && music) return { width: 330, height: 52 }
    if (!lies(side)) return music ? { width: 36, height: 82 } : { width: 38, height: build.date ? 122 : 84 }
    return music ? { width: 216, height: 34 } : { width: build.date ? 204 : 132, height: 32 }
  }
  return times(usual(), build.scale)
}

/** The window needs more: the shape runs out along the edge, swings past its size, and throws a shadow once it is big. */
export function roomFor({ width, height }: Size, side: Side): Size {
  const big = width > 220
  const [along, away] = big ? [64, 44] : [38, 10]
  return lies(side) ? { width: width + along, height: height + away } : { width: width + away, height: height + along }
}

const between = (value: number, least: number, most: number) => (most < least ? (least + most) / 2 : Math.min(most, Math.max(least, value)))

/** How far along its side the middle is. Not so near a corner that it could not open there. */
export function along({ side, at }: Spot, area: Size, build = USUAL_BUILD): number {
  const open = times(openSize(build), build.scale)
  const [length, most] = lies(side) ? [area.width, open.width] : [area.height, open.height]
  return between(at * length, most / 2 + 32, length - most / 2 - 32)
}

/** The part of the screen the window is there for, so that a shape of this size sits on its spot, in the middle of its side. */
export function windowFor(spot: Spot, shape: Size, area: Size, build = USUAL_BUILD) {
  const { width, height } = roomFor(shape, spot.side)
  const middle = along(spot, area, build)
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
export function spotAt(x: number, y: number, area: Size, build = USUAL_BUILD): Spot {
  const side = sides(x, y, area)[0]![0]
  const spot = { side, at: lies(side) ? x / area.width : y / area.height }
  return { side, at: along(spot, area, build) / (lies(side) ? area.width : area.height) }
}

/** The middle of the side nearest to a point. */
export const middleAt = (x: number, y: number, area: Size): Spot => ({ side: sides(x, y, area)[0]![0], at: 0.5 })

/** The middle of a drop that just touches its spot. */
export function touching(spot: Spot, area: Size, build = USUAL_BUILD): { x: number; y: number } {
  const middle = along(spot, area, build)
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
