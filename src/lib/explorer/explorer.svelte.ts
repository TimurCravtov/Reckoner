// The folder that is open. The browser's history holds the way here, so Back (and the phone's back gesture) works.
import { listDir, openFile, type Entry } from '../backend/files'

interface Step {
  path: string
  index: number
}

class Explorer {
  path = $state('')
  entries = $state.raw<Entry[]>([])
  selected = $state<string | null>(null)
  error = $state('')
  loading = $state(false)
  index = $state(0)
  last = $state(0)

  #request = 0

  constructor() {
    addEventListener('popstate', (e) => {
      const step = e.state as Step | null
      if (!step) return
      this.index = step.index
      this.#load(step.path)
    })
  }

  /** The first folder: it replaces the page's own history entry. */
  start(path: string) {
    history.replaceState({ path, index: 0 } satisfies Step, '')
    return this.#load(path)
  }

  go(path: string) {
    if (path === this.path) return this.refresh()
    this.index = this.last = this.index + 1
    history.pushState({ path, index: this.index } satisfies Step, '')
    return this.#load(path)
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
    if (path !== this.path) {
      this.path = path
      this.entries = []
      this.selected = null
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
