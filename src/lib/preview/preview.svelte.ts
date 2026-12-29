// The panel on the right that shows the file selected.
import { tick } from 'svelte'
import type { Entry } from '../backend/files'
import { isWindows } from '../platform/platform'
import { settings } from '../settings/settings.svelte'
import { shownAs } from './kinds'

/** How a file can be shown on this computer. */
export function shownHere(name: string) {
  const shown = shownAs(name)
  return shown === 'office' && !isWindows ? null : shown
}

/** The list gets narrower when the panel opens, so it waits out a double click, whose second half would miss. */
const PATIENCE = 300

class Preview {
  open = $state(false)
  #timer = 0

  /** A file was clicked. */
  ask(entry: Entry) {
    this.cancel()
    if (this.open || !settings.preview || entry.isDir || !shownHere(entry.name)) return
    this.#timer = window.setTimeout(async () => {
      this.open = true
      await tick()
      document.querySelector('.pane.active .row.selected')?.scrollIntoView({ block: 'nearest' })
    }, PATIENCE)
  }

  cancel() {
    clearTimeout(this.#timer)
  }

  close() {
    this.cancel()
    this.open = false
  }
}

export const preview = new Preview()
