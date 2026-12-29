// The tabs, and the panes they are in.
import type { Place } from '../backend/files'
import { folderSizes } from './folderSizes.svelte'
import * as screen from './panes'
import { parent } from './paths'
import { HOME } from './places'
import { View } from './view.svelte'

class Explorer {
  places = $state.raw<Place[]>([])
  #views = $state.raw<View[]>([])
  #screen = $state.raw<screen.Screen>(screen.EMPTY)
  #ids = 0

  /** What is on screen, left to right. */
  panes = $derived(
    this.#screen.panes.map((pane) => ({
      key: pane.key,
      tabs: pane.open.map((id) => this.#view(id)),
      view: this.#view(pane.shown),
      active: pane.shown === this.#screen.active,
    })),
  )
  /** The tab in use: the one the sidebar and the keys are for. */
  active = $derived(this.#views.find((v) => v.id === this.#screen.active))

  #view(id: number) {
    return this.#views.find((v) => v.id === id)!
  }

  /** Puts another arrangement on screen; what comes into view is read again. */
  #show(next: screen.Screen) {
    const before = this.#screen.panes.map((p) => p.shown)
    this.#screen = next
    for (const { shown } of next.panes) if (!before.includes(shown)) this.#view(shown).load()
  }

  openTab(path = HOME) {
    const view = new View(++this.#ids, path)
    this.#views = [...this.#views, view]
    this.#show(screen.add(this.#screen, view.id))
  }

  /** Shows the folder a file is in, with the file selected. */
  reveal(path: string) {
    const folder = parent(path)
    if (!folder) return this.openTab(path)
    // The main page makes way for it; anything else stays as it is.
    if (this.active?.path !== HOME && this.active?.path !== folder) this.openTab()
    const view = this.active!
    view.go(folder)
    // The list comes later, and finds it selected.
    view.query = ''
    view.selected = path
  }

  openBeside(path: string) {
    this.openTab(path)
    this.#show(screen.split(this.#screen, this.#ids))
  }

  pick(id: number) {
    this.#show(screen.pick(this.#screen, id))
  }

  /** Alt + click on a tab. The only tab there is gets a second one of its folder beside it. */
  toggleSplit(id: number) {
    if (this.#views.length === 1) this.openBeside(this.#view(id).path)
    else this.#show(screen.toggleSplit(this.#screen, id))
  }

  closeTab(id: number) {
    // The last one makes way for the main page. That one stays.
    if (this.#views.length === 1) {
      if (this.#view(id).path === HOME) return
      this.openTab()
    }
    this.#show(screen.close(this.#screen, id))
    this.#views = this.#views.filter((v) => v.id !== id)
  }

  drop(id: number, to: screen.Drop) {
    this.#show(screen.drop(this.#screen, id, to))
  }

  /** Whether letting a tab go there does anything. A place in a line always takes it. */
  canDrop(id: number, to: screen.Drop) {
    return 'at' in to || screen.drop(this.#screen, id, to) !== this.#screen
  }

  /** Ctrl + Tab. */
  step(by: number) {
    this.#show(screen.step(this.#screen, by))
  }

  /** Reads every folder on screen again, as a change may show in more than one. */
  refresh(recount = true) {
    if (recount) folderSizes.recount()
    return Promise.all(this.panes.map((pane) => pane.view.load()))
  }
}

export const explorer = new Explorer()
