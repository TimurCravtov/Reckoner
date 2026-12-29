// How the person wants the island to look. Nothing here knows about the page, so it can be tested on its own.

export interface Style {
  /** How much of what is behind it shows through, in percent. */
  transparency: number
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

export const USUAL: Style = { transparency: 0, accent: '#b8d0e9', apps: 6, size: 100, date: true, music: true, songs: true, splash: true }

/** From, to, and in steps of. More transparent, its white text could not be read on a white window. */
export const LIMITS = { transparency: [0, 70, 5], apps: [0, 10, 1], size: [80, 140, 5] } as const

/** What was saved, with the usual for all that is missing or makes no sense. */
export function styleFrom(saved: unknown): Style {
  const from = (saved && typeof saved === 'object' ? saved : {}) as Record<string, unknown>
  const style: Style = { ...USUAL }
  for (const key of ['transparency', 'apps', 'size'] as const) {
    const value = from[key]
    if (typeof value === 'number' && Number.isFinite(value)) style[key] = Math.min(LIMITS[key][1], Math.max(LIMITS[key][0], Math.round(value)))
  }
  for (const key of ['date', 'music', 'songs', 'splash'] as const) if (typeof from[key] === 'boolean') style[key] = from[key]
  if (typeof from.accent === 'string' && /^#[0-9a-f]{6}$/i.test(from.accent)) style.accent = from.accent.toLowerCase()
  return style
}

/** What can be read on this colour: nearly black, or white. */
export function inkOn(colour: string): string {
  const [red = 0, green = 0, blue = 0] = [1, 3, 5].map((at) => (parseInt(colour.slice(at, at + 2), 16) / 255) ** 2.2)
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue > 0.18 ? '#141414' : '#ffffff'
}
