// The things in the right-click menus that Windows does itself.
import type { Entry } from '../backend/files'
import { openWith, openWithApps, shellDo, shellMenu, shellPaste, type Opener, type Verb } from '../backend/shell'
import { isWindows } from '../platform/platform'
import type { Item, Items } from '../ui/Menu.svelte'
import { explorer } from './explorer.svelte'
import { ending } from './format'
import { isPage } from './places'
import { parent } from './paths'
import type { View } from './view.svelte'

/** Files in a ZIP are not real ones, and a page has none. */
export const isReal = (view: View) => isWindows && !view.zip && !isPage(view.path)
/** The same for what is chosen, which a search on Home finds too. */
export const areReal = (view: View) => isWindows && !view.zip && view.chosen.length > 0

const paths = (view: View) => view.chosen.map((e) => e.path)

export const act = (view: View, verb: Verb, of = paths(view)) => view.run(() => shellDo(of, verb))

export async function paste(view: View, folder = view.path) {
  const before = new Set(view.entries.map((e) => e.path))
  let any = true
  const done = await view.run(async () => (any = await shellPaste(folder)))
  if (!any) return void (view.error = 'There are no files to paste. Copy or cut some first.')
  const { error } = view
  await explorer.refresh()
  // Reading the folder again clears the message.
  if (!done) view.error = error
  const made = view.entries.filter((e) => !before.has(e.path)).map((e) => e.path)
  if (made.length && view.path === folder) view.pick(made)
}

const copyPaths = (view: View) => view.run(() => navigator.clipboard.writeText(paths(view).map((path) => `"${path}"`).join('\n')))

async function allOptions(view: View, of: string[]) {
  const done = await view.run(() => shellMenu(view.path, of))
  const { error } = view
  await explorer.refresh()
  if (!done) view.error = error
}

const icons = new Map<string, string>()

function picture({ id, icon }: Opener) {
  if (!icons.has(id) && icon.length) icons.set(id, URL.createObjectURL(new Blob([new Uint8Array(icon)], { type: 'image/png' })))
  return icons.get(id)
}

/** The apps for a file or a folder. They are looked up at once, so that they are there when the menu is. */
export function openWithItem(view: View, path: string, isDir: boolean): Item {
  const open = (id: string | null) => () => view.run(() => openWith(path, id))
  const found = openWithApps(path).catch(() => [])
  return {
    label: 'Open with',
    items: async () => {
      const apps = (await found).map((app) => ({ label: app.name, icon: picture(app), action: open(app.id) }))
      // Windows can only ask about files.
      if (isDir) return apps.length ? apps : [{ label: 'No apps for folders found', disabled: true }]
      return [...apps, ...(apps.length ? (['line'] as const) : []), { label: 'Choose another app…', action: open(null) }]
    },
  }
}

export const canRunAsAdmin = (entry: Entry) => !entry.isDir && ['exe', 'msi', 'bat', 'cmd'].includes(ending(entry.name))

/** What the clipboard does to what is chosen. */
export const clipboardItems = (view: View): Items => [
  { label: 'Cut', hint: 'Ctrl+X', action: () => act(view, 'cut') },
  { label: 'Copy', hint: 'Ctrl+C', action: () => act(view, 'copy') },
  { label: view.chosen.length > 1 ? 'Copy as paths' : 'Copy as path', hint: 'Ctrl+Shift+C', action: () => copyPaths(view) },
]

export { copyPaths }

/** Windows has a menu, properties and shortcuts only for things in one folder. A search may find them in many. */
export const together = (view: View) => new Set(view.chosen.map((e) => parent(e.path))).size === 1

export const shortcutItem = (view: View): Item => ({
  label: view.chosen.length > 1 ? 'Create shortcuts' : 'Create shortcut',
  disabled: !together(view),
  action: async () => (await act(view, 'link')) && explorer.refresh(),
})

/** At the end of a menu for what is chosen. */
export const lastItems = (view: View): Items => [
  'line',
  { label: 'Properties', hint: 'Alt+Enter', disabled: !together(view), action: () => act(view, 'properties') },
  { label: 'Show more options', hint: 'Shift+F10', disabled: !together(view), action: () => allOptions(view, paths(view)) },
]

/** The same for the folder that is open. */
export const folderItems = (view: View): Items => [
  'line',
  { label: 'Properties', hint: 'Alt+Enter', action: () => act(view, 'properties', [view.path]) },
  { label: 'Show more options', hint: 'Shift+F10', action: () => allOptions(view, []) },
]

export function showAll(view: View) {
  if (view.chosen.length ? areReal(view) && together(view) : isReal(view)) return allOptions(view, paths(view))
}

export function showProperties(view: View) {
  if (view.chosen.length) return areReal(view) && together(view) ? act(view, 'properties') : undefined
  if (isReal(view)) return act(view, 'properties', [view.path])
}
