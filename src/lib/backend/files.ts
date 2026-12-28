// The Rust commands (src-tauri/src), and the one thing Android does itself.
import { invoke } from '@tauri-apps/api/core'
import { android } from '../platform/android'

export interface Entry {
  name: string
  path: string
  isDir: boolean
  hidden: boolean
  size: number
  modified: number | null
}

export interface Place {
  name: string
  path: string
  /** Kept in step with a service such as Google Drive. */
  cloud: boolean
}

export const listDir = (path: string) => invoke<Entry[]>('list_dir', { path })
export const createFolder = (dir: string, name: string) => invoke<void>('create_folder', { dir, name })
export const renameEntry = (path: string, name: string) => invoke<void>('rename_entry', { path, name })
/** The app that opens files with this ending, and its icon as a PNG. */
export const defaultApp = (ending: string) => invoke<{ name: string; icon: number[] } | null>('default_app', { ending })
/** Opens a web link in the browser. */
export const openLink = (url: string) => invoke<void>('open_link', { url })
export const deleteEntry = (path: string) => invoke<void>('delete_entry', { path })
export interface FolderSize {
  bytes: number
  files: number
  /** Folders inside that could not be read. */
  skipped: number
}

/** Null if it was called off, with the same number. */
export const folderSize = (id: number, path: string) => invoke<FolderSize | null>('folder_size', { id, path })
export const stopFolderSize = (id: number) => invoke<void>('stop_folder_size', { id })

export interface Space {
  total: number
  free: number
}

export const driveSpace = (path: string) => invoke<Space>('drive_space', { path })
export const places = () => invoke<Place[]>('places')

export async function openFile(path: string) {
  if (!android) return invoke<void>('open_file', { path })
  const problem = android.open(path)
  if (problem) throw problem
}
