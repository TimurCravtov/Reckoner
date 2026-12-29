// What can be done to files, shared by the command bar, the right-click menus and the keyboard.
import { createFolder, deleteEntry, renameEntry, type Entry } from '../backend/files'
import { follow, isPinned, pin, unpin } from '../home/widgets.svelte'
import { preview } from '../preview/preview.svelte'
import { settings } from '../settings/settings.svelte'
import type { Items } from '../ui/Menu.svelte'
import { crossfade } from '../ui/motion'
import { explorer } from './explorer.svelte'
import { compress, extract, extractChosen, isZip } from './jobs.svelte'
import { act, areReal, canRunAsAdmin, clipboardItems, folderItems, isReal, lastItems, openWithItem, paste, shortcutItem } from './native.svelte'
import { isPage } from './places'
import { parent } from './paths'
import { freeName, type SortKey } from './sort'
import type { View } from './view.svelte'
import { zoomed } from './zoom'

export const actions = $state({
  /** The entries a delete is being confirmed for. */
  deleting: null as Entry[] | null,
  menu: null as { x: number; y: number; items: Items } | null,
})

export function showMenu(at: { x: number; y: number }, items: Items) {
  actions.menu = { x: at.x, y: at.y, items }
}

const select = (view: View, name: string) => {
  const entry = view.entries.find((e) => e.name === name)
  view.selected = entry?.path ?? null
  return entry
}

/** Nothing in a ZIP can be changed. Says so, if this is one. */
function onlyReads(view = explorer.active) {
  if (view?.zip) view.error = 'Files in a ZIP can only be opened or extracted.'
  return !!view?.zip
}

export async function newFolder() {
  const view = explorer.active
  if (!view || isPage(view.path) || onlyReads(view)) return
  const dir = view.path
  const name = freeName('New folder', view.entries.map((e) => e.name))
  if (!(await view.run(() => createFolder(dir, name)))) return
  view.query = ''
  await explorer.refresh()
  view.renaming = select(view, name)?.path ?? null
}

export async function rename(view: View, entry: Entry, name: string) {
  view.renaming = null
  if (!name.trim() || name === entry.name) return
  if (!(await view.run(() => renameEntry(entry.path, name)))) return
  const path = entry.path.slice(0, -entry.name.length) + name
  follow(entry.path, path)
  await explorer.refresh()
  // It may be in another folder than the open one, if a search found it.
  view.selected = path
}

export function askDelete(entries = explorer.active?.chosen) {
  if (entries?.length && !onlyReads()) actions.deleting = entries
}

export async function confirmDelete() {
  const entries = actions.deleting
  const view = explorer.active
  actions.deleting = null
  if (!entries || !view) return
  let failed = ''
  // One that cannot be deleted does not keep the others.
  for (const entry of entries) if (!(await view.run(() => deleteEntry(entry.path)))) failed ||= view.error
  if (failed && entries.length === 1) return
  await explorer.refresh()
  // Reading the folder again clears the message.
  view.error = failed
}

export function startRename(entry = explorer.active?.selection) {
  if (entry && explorer.active && !onlyReads()) explorer.active.renaming = entry.path
}

const COLUMNS: [SortKey, string][] = [['name', 'Name'], ['modified', 'Date modified'], ['type', 'Type'], ['size', 'Size']]

export const sortMenu = (view: View): Items => [
  ...COLUMNS.map(([key, label]) => ({ label, checked: view.sortKey === key, action: () => view.sort(key) })),
  'line',
  { label: 'Ascending', checked: view.ascending, action: () => view.sort(view.sortKey, true) },
  { label: 'Descending', checked: !view.ascending, action: () => view.sort(view.sortKey, false) },
]

/** Bigger (1), smaller (-1), or as it was (0). */
export function zoom(view: View, way: 1 | -1 | 0) {
  settings.zoom[view.layout] = way ? zoomed(view.layout, settings.zoom[view.layout], way) : 1
}

export function turnPreview() {
  settings.preview = !settings.preview
  if (!settings.preview) preview.close()
}

export const turnDark = () => crossfade(() => (settings.theme = settings.theme === 'dark' ? 'light' : 'dark'))

export const viewMenu = (view: View): Items => [
  { label: 'Details', checked: view.layout === 'details', action: () => view.show('details') },
  { label: 'Large icons', checked: view.layout === 'grid', action: () => view.show('grid') },
  'line',
  { label: 'Zoom in', hint: 'Ctrl++', action: () => zoom(view, 1) },
  { label: 'Zoom out', hint: 'Ctrl+-', action: () => zoom(view, -1) },
  { label: 'Normal size', hint: 'Ctrl+0', action: () => zoom(view, 0) },
  'line',
  { label: 'Hidden items', checked: settings.showHidden, action: () => (settings.showHidden = !settings.showHidden) },
  { label: 'Folder sizes', checked: settings.folderSizes, action: () => (settings.folderSizes = !settings.folderSizes) },
  { label: 'Preview on click', checked: settings.preview, action: turnPreview },
  { label: 'Dark mode', checked: settings.theme === 'dark', action: turnDark },
  { label: 'Animations', checked: settings.animations, action: () => (settings.animations = !settings.animations) },
]

/** What a ZIP can do. In one, everything but opening is taking things out. */
const zipMenu = (view: View): Items =>
  view.zip
    ? [
        { label: view.chosen.length > 1 ? `Extract ${view.chosen.length} items` : 'Extract', action: () => extractChosen(view) },
        { label: 'Extract all', action: () => extract(view.zip!, true) },
      ]
    : [
        ...(view.selection && isZip(view.selection)
          ? [
              { label: `Extract to "${view.selection.name.replace(/\.zip$/i, '')}"`, action: () => extract(view.selection!.path, true) },
              { label: 'Extract here', action: () => extract(view.selection!.path, false) },
            ]
          : []),
        { label: 'Compress to ZIP', action: () => compress(view.chosen) },
      ]

/** Goes to the folder something is in, with it selected. */
async function locate(view: View, entry: Entry) {
  await view.go(parent(entry.path) ?? entry.path)
  view.query = ''
  view.selected = entry.path
}

export const entryMenu = (view: View, entry: Entry): Items => [
  { label: 'Open', hint: 'Enter', action: () => explorer.active?.open(entry) },
  ...(areReal(view) ? [openWithItem(view, entry.path, entry.isDir)] : []),
  ...(areReal(view) && canRunAsAdmin(entry) ? [{ label: 'Run as administrator', action: () => act(view, 'runas') }] : []),
  ...(view.finding ? [{ label: 'Show in its folder', action: () => locate(view, entry) }] : []),
  { label: 'Open in new tab', disabled: !entry.isDir && (!isZip(entry) || !!view.zip), action: () => explorer.openTab(entry.path) },
  { label: 'Open in split view', disabled: !entry.isDir && (!isZip(entry) || !!view.zip), action: () => explorer.openBeside(entry.path) },
  'line',
  ...(areReal(view) ? [...clipboardItems(view), ...(entry.isDir ? [{ label: 'Paste into this folder', action: () => paste(view, entry.path) }] : []), 'line' as const] : []),
  ...zipMenu(view),
  ...(view.zip
    ? []
    : ([
        isPinned(entry.path) ? { label: 'Unpin from Home', action: () => unpin(entry.path) } : { label: 'Pin to Home', action: () => pin(entry.path, entry.isDir) },
        ...(areReal(view) ? [shortcutItem(view)] : []),
        'line',
        { label: 'Rename', hint: 'F2', action: () => startRename(entry) },
        { label: 'Delete', hint: 'Del', action: () => askDelete([entry]) },
        ...(areReal(view) ? lastItems(view) : []),
      ] satisfies Items)),
]

const selectAll = (view: View): Items[number] => ({ label: 'Select all', hint: 'Ctrl+A', disabled: !view.shown.length, action: () => view.pickAll() })

/** For several entries at once. */
export const chosenMenu = (view: View): Items => [
  ...(areReal(view) ? [...clipboardItems(view), 'line' as const] : []),
  ...zipMenu(view),
  ...(areReal(view) ? [shortcutItem(view)] : []),
  'line',
  { label: `Delete ${view.chosen.length} items`, hint: 'Del', disabled: !!view.zip, action: () => askDelete() },
  'line',
  selectAll(view),
  ...(areReal(view) ? lastItems(view) : []),
]

export const folderMenu = (view: View): Items => [
  ...(view.zip ? [{ label: 'Extract all', action: () => extract(view.zip!, true) }] : [{ label: 'New folder', hint: 'Ctrl+Shift+N', disabled: isPage(view.path), action: newFolder }]),
  ...(isReal(view) ? [{ label: 'Paste', hint: 'Ctrl+V', action: () => paste(view) }, openWithItem(view, view.path, true)] : []),
  'line',
  { label: 'View', items: viewMenu(view) },
  { label: 'Sort by', items: sortMenu(view) },
  selectAll(view),
  { label: 'Refresh', hint: 'F5', action: () => explorer.refresh() },
  ...(isReal(view) ? folderItems(view) : []),
]
