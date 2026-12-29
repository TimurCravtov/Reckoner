// The Rust commands (src-tauri/src), and the one thing Android does itself.
import { Channel, invoke } from '@tauri-apps/api/core'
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

export interface Listing {
  entries: Entry[]
  /** The ZIP file this folder is in, where files can only be read. */
  zip: string | null
}

let works = 0
/** A number for something that can be called off with `stopWork`. */
export const workId = () => ++works
export const stopWork = (id: number) => invoke<void>('stop_work', { id })

const channel = <T>(tell: (what: T) => void) => {
  const progress = new Channel<T>()
  progress.onmessage = tell
  return progress
}

/** Unpacks all of a ZIP, or what is picked in it, next to it. Gives back what it made, or null if it was called off. */
export const extractZip = (id: number, zip: string, picked: string[], ownFolder: boolean, tell: (percent: number) => void) =>
  invoke<string[] | null>('extract_zip', { id, zip, picked, ownFolder, progress: channel(tell) })
export const compressFiles = (id: number, paths: string[], tell: (percent: number) => void) =>
  invoke<string[] | null>('compress_files', { id, paths, progress: channel(tell) })
/** Looks for files by name in these folders and all inside them, one group after the other, and tells what it finds as it goes. */
export const searchFiles = (id: number, groups: string[][], query: string, hidden: boolean, tell: (found: Entry[]) => void) =>
  invoke<void>('search_files', { id, groups, query, hidden, found: channel(tell) })
/** Where the file can be read: a copy, if it is in a ZIP. */
export const fileOnDisk = (path: string) => invoke<string>('file_on_disk', { path })

/** The first bytes of a file. */
export const readStart = async (path: string, most: number) => new Uint8Array(await invoke<ArrayBuffer>('read_start', { path, most }))

export const listDir = (path: string) => invoke<Listing>('list_dir', { path })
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
