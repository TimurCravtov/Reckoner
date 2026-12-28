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
}

export const listDir = (path: string) => invoke<Entry[]>('list_dir', { path })
export const createFolder = (dir: string, name: string) => invoke<void>('create_folder', { dir, name })
export const renameEntry = (path: string, name: string) => invoke<void>('rename_entry', { path, name })
export const deleteEntry = (path: string) => invoke<void>('delete_entry', { path })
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
