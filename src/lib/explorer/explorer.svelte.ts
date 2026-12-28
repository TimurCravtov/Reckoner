// The tabs, and the folder the current one shows.
import { getCurrentWindow } from '@tauri-apps/api/window'
import { listDir, openFile, type Entry } from '../backend/files'
import { settings } from '../settings/settings.svelte'
import { moved } from '../ui/reorder'
import { sortEntries } from './sort'

export interface Tab {
  id: number
  history: string[]
  at: number
}

class Explorer {
  tabs = $state<Tab[]>([])
  current = $state(0)
  entries = $state.raw<Entry[]>([])
  selected = $state<string | null>(null)
  renaming = $state<string | null>(null)
  query = $state('')
  error = $state('')
  loading = $state(false)

  tab = $derived(this.tabs.find((t) => t.id === this.current))
  path = $derived(this.tab?.history[this.tab.at] ?? '')

  /** What the list shows: filtered and in order. */
  shown = $derived.by(() => {
    const query = this.query.trim().toLowerCase()
    const entries = this.entries.filter((e) => (settings.showHidden || !e.hidden) && e.name.toLowerCase().includes(query))
    return sortEntries(entries, settings.sortKey, settings.ascending)
  })

  selection = $derived(this.shown.find((e) => e.path === this.selected))

  #request = 0
  #loaded = ''
  #ids = 0

  openTab(path: string) {
    const id = ++this.#ids
    this.tabs.push({ id, history: [path], at: 0 })
    return this.switchTab(id)
  }

  switchTab(id: number) {
    this.current = id
    return this.#load(this.path)
  }

  closeTab(id: number) {
    if (this.tabs.length === 1) return getCurrentWindow().close()
    const at = this.tabs.findIndex((t) => t.id === id)
    this.tabs.splice(at, 1)
    if (id === this.current) return this.switchTab(this.tabs[Math.min(at, this.tabs.length - 1)]!.id)
  }

  moveTab(from: number, to: number) {
    this.tabs = moved(this.tabs, from, to)
  }

  go(path: string) {
    const tab = this.tab
    if (!tab) return this.openTab(path)
    if (path === this.path) return this.refresh()
    tab.history = [...tab.history.slice(0, tab.at + 1), path]
    tab.at++
    return this.#load(path)
  }

  back() {
    if (!this.tab?.at) return
    this.tab.at--
    return this.#load(this.path)
  }

  forward() {
    if (!this.tab || this.tab.at >= this.tab.history.length - 1) return
    this.tab.at++
    return this.#load(this.path)
  }

  refresh() {
    return this.#load(this.path)
  }

  async open(entry: Entry) {
    if (entry.isDir) return this.go(entry.path)
    await this.run(() => openFile(entry.path))
  }

  /** Does something to the files and shows what went wrong, if anything did. */
  async run(action: () => Promise<unknown>) {
    this.error = ''
    try {
      await action()
      return true
    } catch (e) {
      this.error = String(e)
      return false
    }
  }

  async #load(path: string) {
    const request = ++this.#request
    if (path !== this.#loaded) {
      this.#loaded = path
      this.entries = []
      this.selected = this.renaming = null
      this.query = ''
    }
    this.error = ''
    this.loading = true
    try {
      const entries = await listDir(path)
      // A slow folder may answer after the next one was opened.
      if (request === this.#request) this.entries = entries
    } catch (e) {
      if (request === this.#request) {
        this.entries = []
        this.error = String(e)
      }
    } finally {
      if (request === this.#request) this.loading = false
    }
  }
}

export const explorer = new Explorer()
