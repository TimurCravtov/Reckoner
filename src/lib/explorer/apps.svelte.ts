// The app that opens each kind of file. Asked once for every ending, when a file with it is first on screen.
import { SvelteMap } from 'svelte/reactivity'
import { defaultApp } from '../backend/files'
import { ending } from './format'

export interface App {
  name: string
  /** The address of its icon. */
  icon: string
}

/** These are apps themselves, so nothing opens them. */
const PROGRAMS = ['exe', 'msi', 'lnk', 'com', 'bat', 'cmd']

class Apps {
  #known = new SvelteMap<string, App>()
  #asked = new Set<string>()

  of(name: string) {
    return this.#known.get(ending(name))
  }

  async want(name: string) {
    const end = ending(name)
    if (!end || this.#asked.has(end) || PROGRAMS.includes(end)) return
    this.#asked.add(end)
    try {
      const app = await defaultApp(end)
      if (app) this.#known.set(end, { name: app.name, icon: URL.createObjectURL(new Blob([new Uint8Array(app.icon)], { type: 'image/png' })) })
    } catch (e) {
      console.warn(`The app for .${end}:`, e)
    }
  }
}

export const apps = new Apps()
