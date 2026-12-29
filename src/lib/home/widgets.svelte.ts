// The widgets on the main page: which ones there are, and what they hold.
import { settings } from '../settings/settings.svelte'
import type { Size } from './spots'

export type Kind = 'clock' | 'cpu' | 'memory' | 'speed' | 'note' | 'pin'

export interface Widget {
  id: string
  kind: Kind
  size: Size
  /** Of a pin: what it opens. */
  path?: string
  isDir?: boolean
  /** Of a note. */
  text?: string
}

/** Those there can be one of. */
export const SINGLE: [Kind, string][] = [['clock', 'Clock'], ['cpu', 'CPU'], ['memory', 'Memory'], ['speed', 'Speed test']]

const SIZES: Record<Kind, Size> = { clock: [3, 2], cpu: [3, 2], memory: [3, 2], speed: [3, 2], note: [3, 2], pin: [3, 1] }

export const has = (kind: Kind) => settings.widgets.some((w) => w.kind === kind)

export function add(kind: Kind, holds: Pick<Widget, 'path' | 'isDir' | 'text'> = {}) {
  const last = Math.max(0, ...settings.widgets.map((w) => Number(w.id.slice(1))))
  settings.widgets.push({ id: `w${last + 1}`, kind, size: [...SIZES[kind]], ...holds })
}

export function remove(gone: (widget: Widget) => boolean) {
  const ids = settings.widgets.filter(gone).map((w) => w.id)
  settings.widgets = settings.widgets.filter((w) => !ids.includes(w.id))
  // Their numbers may be given out again.
  for (const spots of Object.values(settings.widgetSpots)) for (const id of ids) delete spots[id]
}

export function write(id: string, text: string) {
  const note = settings.widgets.find((w) => w.id === id)
  if (note) note.text = text
}

export const isPinned = (path: string) => settings.widgets.some((w) => w.path === path)
export const pin = (path: string, isDir: boolean) => void (isPinned(path) || add('pin', { path, isDir }))
export const unpin = (path: string) => remove((w) => w.path === path)

/** Something was renamed: pins of it, and of what is inside it, go along. */
export function follow(from: string, to: string) {
  for (const w of settings.widgets) if (w.path === from || w.path?.startsWith(from + '\\') || w.path?.startsWith(from + '/')) w.path = to + w.path.slice(from.length)
}
