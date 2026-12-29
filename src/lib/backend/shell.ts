// What Windows itself can do to files (src-tauri/src/shell.rs).
import { invoke } from '@tauri-apps/api/core'

export interface Opener {
  id: string
  name: string
  /** A PNG, or nothing. */
  icon: number[]
}

export type Verb = 'cut' | 'copy' | 'link' | 'properties' | 'runas'

/** The apps that can open a file. */
export const openWithApps = (path: string) => invoke<Opener[]>('open_with_apps', { path })
/** Opens a file in one of them, or, without one, asks the person which. */
export const openWith = (path: string, id: string | null) => invoke<void>('open_with', { path, id })
export const shellDo = (paths: string[], verb: Verb) => invoke<void>('shell_do', { paths, verb })
/** False if there are no files to paste. */
export const shellPaste = (folder: string) => invoke<boolean>('shell_paste', { folder })
/** Windows' own menu at the pointer, for these, or for the folder itself. Comes back when what was chosen is done. */
export const shellMenu = (folder: string, paths: string[]) => invoke<void>('shell_menu', { folder, paths })
