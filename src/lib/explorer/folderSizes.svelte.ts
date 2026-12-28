// How much room folders take. They are counted when something on screen wants to know, a few at a time.
import { SvelteMap } from 'svelte/reactivity'
import { folderSize, stopFolderSize, type FolderSize } from '../backend/files'
import { size } from './format'

const AT_ONCE = 2

class FolderSizes {
  /** What is known. A folder being counted for the first time is not in here yet. */
  known = new SvelteMap<string, FolderSize>()
  /** Counted before a refresh: shown until the new count is there. */
  #old = new Set<string>()
  #wanted = new Map<string, number>()
  #running = new Map<string, number>()
  #ids = 0

  /** Asks for a folder's size. Call what it gives back when it is of no use any more. */
  want(path: string) {
    this.#wanted.set(path, (this.#wanted.get(path) ?? 0) + 1)
    this.#next()
    return () => {
      const left = this.#wanted.get(path)! - 1
      if (left) this.#wanted.set(path, left)
      else this.#wanted.delete(path)
      // Not at once: it may be asked for again right away, as when the list is only sorted anew.
      setTimeout(() => {
        const id = this.#running.get(path)
        if (id && !this.#wanted.has(path)) stopFolderSize(id)
      })
    }
  }

  /** After a refresh or a change, everything is counted again when it is next wanted. */
  recount() {
    for (const path of this.known.keys()) this.#old.add(path)
  }

  /** "1.2 GB", with a + if some of it could not be read; nothing if it is not known. */
  text(path: string) {
    const known = this.known.get(path)
    return known ? size(known.bytes) + (known.skipped ? '+' : '') : ''
  }

  #next() {
    for (const path of this.#wanted.keys()) {
      if (this.#running.size >= AT_ONCE) return
      const done = this.known.has(path) && !this.#old.has(path)
      if (!done && !this.#running.has(path)) this.#count(path)
    }
  }

  async #count(path: string) {
    const id = ++this.#ids
    this.#running.set(path, id)
    this.#old.delete(path)
    try {
      const counted = await folderSize(id, path)
      if (counted) this.known.set(path, counted)
    } catch {
      this.known.set(path, { bytes: 0, files: 0, skipped: 1 })
    } finally {
      this.#running.delete(path)
      this.#next()
    }
  }
}

export const folderSizes = new FolderSizes()
