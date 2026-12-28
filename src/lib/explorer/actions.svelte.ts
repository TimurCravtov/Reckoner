// What can be done to files, shared by the command bar, the right-click menus and the keyboard.
import { createFolder, deleteEntry, renameEntry, type Entry } from '../backend/files'
import { settings, sortBy } from '../settings/settings.svelte'
import type { Items } from '../ui/Menu.svelte'
import { explorer } from './explorer.svelte'
import { freeName, type SortKey } from './sort'

export const actions = $state({
  /** The entry a delete is being confirmed for. */
  deleting: null as Entry | null,
  menu: null as { x: number; y: number; items: Items } | null,
})

export function showMenu(at: { x: number; y: number }, items: Items) {
  actions.menu = { x: at.x, y: at.y, items }
}

const select = (name: string) => {
  const entry = explorer.entries.find((e) => e.name === name)
  explorer.selected = entry?.path ?? null
  return entry
}

export async function newFolder() {
  const dir = explorer.path
  const name = freeName('New folder', explorer.entries.map((e) => e.name))
  if (!(await explorer.run(() => createFolder(dir, name)))) return
  explorer.query = ''
  await explorer.refresh()
  explorer.renaming = select(name)?.path ?? null
}

export async function rename(entry: Entry, name: string) {
  explorer.renaming = null
  if (!name.trim() || name === entry.name) return
  if (!(await explorer.run(() => renameEntry(entry.path, name)))) return
  await explorer.refresh()
  select(name)
}

export function askDelete(entry = explorer.selection) {
  if (entry) actions.deleting = entry
}

export async function confirmDelete() {
  const entry = actions.deleting
  actions.deleting = null
  if (entry && (await explorer.run(() => deleteEntry(entry.path)))) await explorer.refresh()
}

export function startRename(entry = explorer.selection) {
  if (entry) explorer.renaming = entry.path
}

const COLUMNS: [SortKey, string][] = [['name', 'Name'], ['modified', 'Date modified'], ['type', 'Type'], ['size', 'Size']]

export const sortMenu = (): Items => [
  ...COLUMNS.map(([key, label]) => ({ label, checked: settings.sortKey === key, action: () => sortBy(key) })),
  'line',
  { label: 'Ascending', checked: settings.ascending, action: () => (settings.ascending = true) },
  { label: 'Descending', checked: !settings.ascending, action: () => (settings.ascending = false) },
]

export const viewMenu = (): Items => [
  { label: 'Details', checked: settings.view === 'details', action: () => (settings.view = 'details') },
  { label: 'Large icons', checked: settings.view === 'grid', action: () => (settings.view = 'grid') },
  'line',
  { label: 'Hidden items', checked: settings.showHidden, action: () => (settings.showHidden = !settings.showHidden) },
  { label: 'Dark mode', checked: settings.theme === 'dark', action: () => (settings.theme = settings.theme === 'dark' ? 'light' : 'dark') },
]

export const entryMenu = (entry: Entry): Items => [
  { label: 'Open', hint: 'Enter', action: () => explorer.open(entry) },
  { label: 'Open in new tab', disabled: !entry.isDir, action: () => explorer.openTab(entry.path) },
  'line',
  { label: 'Rename', hint: 'F2', action: () => startRename(entry) },
  { label: 'Delete', hint: 'Del', action: () => askDelete(entry) },
]

export const folderMenu = (): Items => [
  { label: 'New folder', hint: 'Ctrl+Shift+N', action: newFolder },
  { label: 'Refresh', hint: 'F5', action: () => explorer.refresh() },
  'line',
  ...viewMenu(),
]
