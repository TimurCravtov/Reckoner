// The computer's own controls (src-tauri/src/device.rs).
import { invoke } from '@tauri-apps/api/core'

export interface Output {
  id: string
  name: string
  current: boolean
}

/** Null for what this computer does not have. Levels are from 0 to 100. */
export interface Device {
  /** With the name of the network, if it is connected to one. */
  wifi: { on: boolean; name: string } | null
  bluetooth: { on: boolean; name: string } | null
  volume: number | null
  muted: boolean
  /** Where sound can come out. */
  outputs: Output[]
  /** Whether it hears anything. */
  microphone: boolean | null
  brightness: number | null
  battery: number | null
  charging: boolean
}

/** Switches are 0 or 1. */
export type Control = 'wifi' | 'bluetooth' | 'microphone' | 'muted' | 'volume' | 'brightness'

export const lookAtDevice = () => invoke<Device>('device_look')
export const setDevice = (what: Control, to: number) => invoke<void>('device_set', { what, to })
export const useOutput = (id: string) => invoke<void>('device_output', { id })
/** Opens Windows' own page for it. */
export const openSettings = (what: 'wifi' | 'bluetooth' | 'sound') => invoke<void>('device_settings', { what })
