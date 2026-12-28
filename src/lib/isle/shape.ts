// How big the island is, and how it says things. Nothing here knows about the page, so it can be tested on its own.

export interface Size {
  width: number
  height: number
}

export interface Mood {
  open: boolean
  /** Choosing apps. */
  choosing: boolean
  /** A new song has just begun. */
  peeking: boolean
  music: boolean
}

export function shapeOf({ open, choosing, peeking, music }: Mood): Size {
  if (open) return { width: 384, height: choosing ? 340 : music ? 208 : 156 }
  if (peeking && music) return { width: 330, height: 52 }
  return music ? { width: 216, height: 34 } : { width: 124, height: 30 }
}

/** The window needs more: the shape stands off the edge, swings past its size, and throws a shadow once it is open. */
export function roomFor({ width, height }: Size): Size {
  const big = height > 60
  return { width: width + (big ? 60 : 16), height: height + (big ? 46 : 14) }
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
