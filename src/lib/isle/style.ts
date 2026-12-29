// How the person wants the island to look. Nothing here knows about the page, so it can be tested on its own.

import { ownFrom, type OwnId, type OwnTab } from './own.ts'

/** Those that are always there; the person can make others. */
export const TABS = ['home', 'controls', 'calendar', 'scripts'] as const
export type Tab = (typeof TABS)[number] | OwnId

export interface Style {
  /** All of them, in their order. It opens with the first that is not hidden. */
  tabs: Tab[]
  hidden: Tab[]
  own: OwnTab[]
  /** As in "#000000". Its text is dark on a light one. */
  background: string
  /** How much of what is behind it shows through, in percent. */
  transparency: number
  /** How strongly the cover of what plays colours it while it is open, in percent. */
  cover: number
  /** How much a bright cover is darkened for that, in percent: at 0 not at all, at 100 it is black. */
  darken: number
  /** As in "#b8d0e9". */
  accent: string
  /** The most apps it shows in its line. */
  apps: number
  /** In percent of its usual size. */
  size: number
  /** What it shows while it is closed. */
  date: boolean
  music: boolean
  /** Whether it grows for a moment when another song begins. */
  songs: boolean
  /** Whether it splashes when it lands on a side or is removed. */
  splash: boolean
}

export const USUAL: Style = { tabs: [...TABS], hidden: [], own: [], background: '#000000', transparency: 0, cover: 35, darken: 80, accent: '#b8d0e9', apps: 6, size: 100, date: true, music: true, songs: true, splash: true }

/** From, to, and in steps of. With more, its text could not be read on a window, or with a cover, of the same colour. */
export const LIMITS = { transparency: [0, 70, 5], cover: [0, 50, 5], darken: [0, 100, 5], apps: [0, 10, 1], size: [80, 140, 5] } as const

/** What was saved, with the usual for all that is missing or makes no sense. */
export function styleFrom(saved: unknown): Style {
  const from = (saved && typeof saved === 'object' ? saved : {}) as Record<string, unknown>
  const style: Style = { ...USUAL }
  for (const key of ['transparency', 'cover', 'darken', 'apps', 'size'] as const) {
    const value = from[key]
    if (typeof value === 'number' && Number.isFinite(value)) style[key] = Math.min(LIMITS[key][1], Math.max(LIMITS[key][0], Math.round(value)))
  }
  for (const key of ['date', 'music', 'songs', 'splash'] as const) if (typeof from[key] === 'boolean') style[key] = from[key]
  for (const key of ['background', 'accent'] as const) {
    const colour = from[key]
    if (typeof colour === 'string' && /^#[0-9a-f]{6}$/i.test(colour)) style[key] = colour.toLowerCase()
  }
  style.own = ownFrom(from.own)
  const all: Tab[] = [...TABS, ...style.own.map((tab) => tab.id)]
  const listed = (value: unknown) => (Array.isArray(value) ? all.filter((tab) => value.includes(tab)).sort((a, b) => value.indexOf(a) - value.indexOf(b)) : [])
  // One that is newer than what was saved comes last.
  const tabs = listed(from.tabs)
  style.tabs = [...tabs, ...all.filter((tab) => !tabs.includes(tab))]
  const hidden = listed(from.hidden)
  // One always stays.
  if (hidden.length < all.length) style.hidden = hidden
  return style
}

/** The tabs it shows. */
export const tabsOf = ({ tabs, hidden }: Pick<Style, 'tabs' | 'hidden'>) => tabs.filter((tab) => !hidden.includes(tab))

/** Red, green and blue, from 0 to 1. */
export const partsOf = (colour: string) => [1, 3, 5].map((at) => parseInt(colour.slice(at, at + 2), 16) / 255) as [number, number, number]

/** What can be read on this colour: nearly black, or white. */
export function inkOn(colour: string): '#141414' | '#ffffff' {
  const [red, green, blue] = partsOf(colour).map((part) => part ** 2.2) as [number, number, number]
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue > 0.18 ? '#141414' : '#ffffff'
}

/** How bright a picture is, from 0 to 1. Takes its pixels, as RGBA. */
export function brightnessOf(pixels: ArrayLike<number>): number {
  let sum = 0
  for (let i = 0; i + 3 < pixels.length; i += 4) sum += 0.299 * pixels[i]! + 0.587 * pixels[i + 1]! + 0.114 * pixels[i + 2]!
  return sum / (pixels.length / 4) / 255
}

/** What to multiply a cover's brightness by, so that it is no brighter than `darken` allows. A darker one stays as it is. */
export function dimFor(brightness: number, darken: number): number {
  const most = 1 - darken / 100
  return brightness > most ? most / brightness : 1
}
