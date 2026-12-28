import type { Entry } from '../backend/files'
import { typeName } from './format.ts'

export type SortKey = 'name' | 'modified' | 'type' | 'size'

// "file2" before "file10", and capitals do not matter.
const names = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

const by: Record<SortKey, (a: Entry, b: Entry) => number> = {
  name: () => 0,
  modified: (a, b) => (a.modified ?? 0) - (b.modified ?? 0),
  type: (a, b) => names.compare(typeName(a.name, a.isDir), typeName(b.name, b.isDir)),
  size: (a, b) => a.size - b.size,
}

/** Folders stay first whichever way the list runs. Equal entries go by name. */
export function sortEntries(entries: Entry[], key: SortKey, ascending: boolean): Entry[] {
  const way = ascending ? 1 : -1
  return [...entries].sort((a, b) => Number(b.isDir) - Number(a.isDir) || way * (by[key](a, b) || names.compare(a.name, b.name)))
}

/** `name`, or "name (2)" and so on if it is taken. */
export function freeName(name: string, taken: string[]): string {
  const used = new Set(taken.map((n) => n.toLowerCase()))
  let free = name
  for (let i = 2; used.has(free.toLowerCase()); i++) free = `${name} (${i})`
  return free
}
