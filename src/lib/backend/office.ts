// Word, PowerPoint and Excel files, drawn over the page by those apps (src-tauri/src/office.rs).
import { invoke } from '@tauri-apps/api/core'

/** In pixels of the screen, from the corner of the window. */
export interface Spot {
  x: number
  y: number
  width: number
  height: number
}

let last = 0
/** Higher than all before it, also than those before the page was loaded again. */
export const officeId = () => (last = Math.max(Date.now(), last + 1))

/** False if something newer came first. `back` is the colour around it: red, green, blue. */
export const officeShow = (id: number, path: string, spot: Spot | null, back: number[]) => invoke<boolean>('office_show', { id, path, spot, back })
/** Null hides it. */
export const officePlace = (id: number, spot: Spot | null) => invoke<void>('office_place', { id, spot })
export const officeClose = (id: number) => invoke<void>('office_close', { id })
