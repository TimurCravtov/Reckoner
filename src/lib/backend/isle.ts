// What the island asks of the backend (src-tauri/src/isle.rs).
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

export interface Music {
  title: string
  artist: string
  /** What Windows calls the app that plays it. */
  app: string
  playing: boolean
  /** Both in seconds. A length of 0: it has none, as with a radio. */
  position: number
  length: number
  next: boolean
  previous: boolean
  seek: boolean
}

export interface Shortcut {
  name: string
  path: string
}

export interface Rect {
  x: number
  y: number
  width: number
  height: number
}

/** The part of a screen that is free for windows. */
export interface Area {
  /** What Windows calls the screen. */
  screen: string
  width: number
  height: number
  /** Where the pointer is, from the corner of the area. */
  pointer: [number, number]
}

/** Of the screen of that name, or the main one if it is not there; without a name, of the one the pointer is on. */
export const readArea = (name: string | null) => invoke<Area | null>('isle_area', { name })
/** Which part of that screen the island's window is there for, measured from the corner of its area. */
export const makeRoom = (name: string, room: Rect) => invoke<void>('isle_room', { name, room })
export const look = () => invoke<Music | null>('isle_look')
export const cover = () => invoke<ArrayBuffer>('isle_cover')
export const control = (what: 'toggle' | 'next' | 'previous' | 'seek', to?: number) => invoke<void>('isle_music', { what, to })
export const shortcuts = () => invoke<{ pinned: Shortcut[]; all: Shortcut[] }>('isle_apps')
export const openReckoner = () => invoke<void>('isle_reckoner')
/** Opens the window with the island's settings. */
export const openIsleSettings = () => invoke<void>('isle_settings')
export const turnIsle = (on: boolean) => invoke<void>('isle_turn', { on })
export const isleIsOn = () => invoke<boolean>('isle_is_on')
/** Tells when it is shown or removed, wherever that is done. */
export const onIsle = (tell: (on: boolean) => void) => listen<boolean>('isle', (e) => tell(e.payload))
