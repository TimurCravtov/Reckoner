// One tab: where it has been, and the folder it shows.
import { listDir, openFile, searchFiles, stopWork, workId, type Entry } from '../backend/files'
import { settings } from '../settings/settings.svelte'
import { folderSizes } from './folderSizes.svelte'
import { parent } from './paths'
import { span, toggled } from './picking'
import { HOME, isPage, PC, SETTINGS, TASKS } from './places'
import { sortEntries, type SortKey } from './sort'

export class View {
  readonly id: number
  history = $state<string[]>([])
  at = $state(0)
  entries = $state.raw<Entry[]>([])
  /** The paths of all that is selected. */
  picked = $state.raw<ReadonlySet<string>>(new Set())
  /** The one selected last, which the arrow keys go on from. */
  #lead = $state<string | null>(null)
  /** Where a range made with Shift starts. */
  #anchor: string | null = null
  /** The ZIP file the folder is in, if it is in one. */
  zip = $state<string | null>(null)
  renaming = $state<string | null>(null)
  query = $state('')
  error = $state('')
  loading = $state(false)
  /** What the search has found so far, in all the folders it goes through. */
  found = $state.raw<Entry[]>([])
  searching = $state(false)
  /** Counts the folders that have come up, and says from which side the last one did. */
  arrivals = $state(0)
  from = $state<'right' | 'left' | 'below'>('below')
  /** The address while it is being typed. */
  typed = $state<string | null>(null)
  layout = $state(settings.view)
  sortKey = $state(settings.sortKey)
  ascending = $state(settings.ascending)

  path = $derived(this.history[this.at] ?? '')

  /** Whether the list is what a search finds, also in the folders inside. In a ZIP only the open folder is filtered. */
  finding = $derived(!this.zip && this.path !== TASKS && this.path !== SETTINGS && this.query.trim() !== '')

  /** What the list shows: filtered and in order. */
  shown = $derived.by(() => {
    const words = this.query.toLowerCase().split(/\s+/)
    // What is in the open folder is there at once; the search comes across it again.
    const all = this.finding ? [...new Map([...this.entries, ...this.found].map((e) => [e.path, e])).values()] : this.entries
    const entries = all.filter((e) => (settings.showHidden || !e.hidden) && words.every((word) => e.name.toLowerCase().includes(word)))
    if (this.sortKey !== 'size') return sortEntries(entries, this.sortKey, this.ascending)
    // Folders have a size to go by once they are counted.
    const sized = entries.map((e) => (e.isDir ? { ...e, size: folderSizes.known.get(e.path)?.bytes ?? 0 } : e))
    return sortEntries(sized, 'size', this.ascending)
  })

  /** What is selected and in sight, so that nothing is done to a file nobody sees. */
  chosen = $derived(this.shown.filter((e) => this.picked.has(e.path)))
  /** The entry selected, if it is the only one. */
  selection = $derived(this.chosen.length === 1 ? this.chosen[0] : undefined)

  get selected() {
    return this.#lead
  }

  /** Selects this one alone, or nothing. */
  set selected(path: string | null) {
    this.picked = new Set(path === null ? [] : [path])
    this.#lead = this.#anchor = path
  }

  /** Selects just these. */
  pick(paths: Iterable<string>) {
    this.picked = new Set(paths)
    this.#lead = null
    this.#anchor = this.chosen[0]?.path ?? null
  }

  pickAll() {
    this.pick(this.shown.map((e) => e.path))
  }

  /** Ctrl + click: one more, or one less. */
  toggle(path: string) {
    this.picked = toggled(this.picked, path)
    this.#lead = this.#anchor = path
  }

  /** Shift + click: all from where the selection began. */
  extend(path: string) {
    this.picked = new Set(span(this.shown.map((e) => e.path), this.#anchor, path))
    this.#anchor ??= path
    this.#lead = path
  }

  #request = 0
  #search = 0
  #sought = ''
  #wait = 0
  #roots: string[][] = []
  #loaded = ''

  constructor(id: number, path: string) {
    this.id = id
    this.history = [path]
  }

  // Each tab has its own order and layout; the last choice is also what a new tab starts with.
  sort(key: SortKey, ascending = this.ascending) {
    settings.sortKey = this.sortKey = key
    settings.ascending = this.ascending = ascending
  }

  /** A click on a column: the one already sorted by turns round, another starts ascending. */
  sortBy(key: SortKey) {
    this.sort(key, this.sortKey === key ? !this.ascending : true)
  }

  show(layout: typeof settings.view) {
    settings.view = this.layout = layout
  }

  go(path: string) {
    if (path === this.path) return this.load()
    this.history = [...this.history.slice(0, this.at + 1), path]
    this.at++
    this.from = 'right'
    return this.load()
  }

  back() {
    if (!this.at) return
    this.at--
    this.from = 'left'
    return this.load()
  }

  forward() {
    if (this.at >= this.history.length - 1) return
    this.at++
    this.from = 'right'
    return this.load()
  }

  /** The folder this one is in; from a drive, the page with all of them; then the main page; from there, nothing. */
  above = $derived(this.path === HOME ? null : isPage(this.path) ? HOME : (parent(this.path) ?? (/^[a-z]:/i.test(this.path) ? PC : HOME)))

  up() {
    if (this.above !== null) return this.go(this.above)
  }

  async open(entry: Entry) {
    const zip = /\.zip$/i.test(entry.name)
    if (entry.isDir || (zip && !this.zip)) return this.go(entry.path)
    if (zip) {
      this.error = 'Extract this ZIP first to look inside it.'
      return
    }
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

  /** Searches these folders for what is typed, one group after the other, unless that is what the list already shows. */
  find(roots: string[][], again = false) {
    const query = this.finding ? this.query.trim() : ''
    const sought = JSON.stringify([query, roots, settings.showHidden])
    if (sought === this.#sought && !again) return
    this.#sought = sought
    this.#roots = roots
    clearTimeout(this.#wait)
    if (this.#search) stopWork(this.#search)
    this.#search = 0
    this.searching = !!query
    if (!query) {
      this.found = []
      return
    }
    // Not at every key.
    this.#wait = window.setTimeout(async () => {
      const id = (this.#search = workId())
      let found: Entry[] = []
      const show = () => {
        if (id === this.#search) this.found = found
      }
      try {
        await searchFiles(id, roots, query, settings.showHidden, (more) => {
          found = [...found, ...more]
          show()
        })
        // Also when nothing was found, as what an earlier search found is still there.
        show()
      } catch (e) {
        if (id === this.#search) this.error = String(e)
      }
      if (id === this.#search) {
        this.#search = 0
        this.searching = false
      }
    }, 200)
  }

  /** Reads the folder, anew if it is the one already shown. */
  async load() {
    const path = this.path
    const request = ++this.#request
    const another = path !== this.#loaded
    if (another) {
      this.#loaded = path
      this.entries = []
      this.selected = this.renaming = null
      this.query = ''
    }
    this.error = ''
    this.loading = !isPage(path)
    if (isPage(path)) {
      this.zip = null
      this.find(this.#roots, true)
      return
    }
    try {
      const { entries, zip } = await listDir(path)
      // A slow folder may answer after the next one was opened.
      if (request !== this.#request) return
      this.entries = entries
      this.zip = zip
      if (!another) return this.find(this.#roots, true)
      this.arrivals++
      if (zip) return
      settings.recent = [path, ...settings.recent.filter((p) => p !== path)].slice(0, 8)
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
