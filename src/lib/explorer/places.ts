// The person's usual folders and the drives: how they are called and drawn.
import type { Place } from '../backend/files'
import type { Kind } from '../ui/FileIcon.svelte'
import { crumbs } from './paths.ts'

/** The path of the main page, which is no folder. */
export const HOME = ''
/** The page with the drives. Typed as an address, it leads there too. */
export const PC = 'This PC'
/** What is running on the computer. */
export const TASKS = 'Task manager'
export const SETTINGS = 'Settings'

/** A page of the app's own, with no files to list or change. */
export const isPage = (path: string) => path === HOME || path === PC || path === TASKS || path === SETTINGS

const KINDS: Record<string, Kind> = { Desktop: 'desktop', Documents: 'documents', Downloads: 'downloads', Pictures: 'pictures', Computer: 'computer' }

export const isDrive = (place: Place) => /^[A-Z]:$/.test(place.name)
export const kindOf = (place: Place): Kind =>
  place.cloud ? (place.name.includes('Google Drive') ? 'google' : 'cloud') : isDrive(place) ? 'drive' : (KINDS[place.name] ?? 'folder')

/** The places as they are shown: folders, drives, and what is kept in the cloud. */
export const grouped = (places: Place[]) => ({
  folders: places.filter((p) => !p.cloud && !isDrive(p)),
  drives: places.filter((p) => !p.cloud && isDrive(p)),
  clouds: places.filter((p) => p.cloud),
})

/** The last part of a path, or the page's name. */
export const nameOf = (path: string) => (path === HOME ? 'Home' : isPage(path) ? path : crumbs(path).at(-1)!.name)

/** The icon of a tab. */
export const iconOf = (path: string): Kind => (path === HOME ? 'home' : path === PC ? 'computer' : path === TASKS ? 'tasks' : path === SETTINGS ? 'settings' : /^[A-Z]:\\?$/i.test(path) ? 'drive' : /\.zip$/i.test(path) ? 'archive' : 'folder')

/** The person's own folder goes by its name, as "Home" is the main page. */
export const labelOf = (place: Place) => (isDrive(place) ? `Drive (${place.name})` : place.name === 'Home' ? nameOf(place.path) : place.name)
