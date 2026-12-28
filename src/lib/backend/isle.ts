// What the island asks of the backend (src-tauri/src/isle.rs).
import { invoke } from '@tauri-apps/api/core'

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

export const makeRoom = (width: number, height: number) => invoke<void>('isle_room', { width, height })
export const look = () => invoke<Music | null>('isle_look')
export const cover = () => invoke<ArrayBuffer>('isle_cover')
export const control = (what: 'toggle' | 'next' | 'previous' | 'seek', to?: number) => invoke<void>('isle_music', { what, to })
export const shortcuts = () => invoke<{ pinned: Shortcut[]; all: Shortcut[] }>('isle_apps')
export const openReckoner = () => invoke<void>('isle_reckoner')
export const turnOff = () => invoke<void>('isle_off')
