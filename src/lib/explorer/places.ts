// The person's usual folders and the drives: how they are called and drawn.
import type { Place } from '../backend/files'
import type { Kind } from '../ui/FileIcon.svelte'
import { crumbs } from './paths.ts'

/** The path of the main page, which is no folder. */
export const HOME = ''
/** The page with the drives. Typed as an address, it leads there too. */
export const PC = 'This PC'

/** A page of the app's own, with no files to list or change. */
export const isPage = (path: string) => path === HOME || path === PC

const KINDS: Record<string, Kind> = { Desktop: 'desktop', Documents: 'documents', Downloads: 'downloads', Pictures: 'pictures', Computer: 'computer' }

export const isDrive = (place: Place) => /^[A-Z]:$/.test(place.name)
export const kindOf = (place: Place): Kind => (isDrive(place) ? 'drive' : (KINDS[place.name] ?? 'folder'))

/** The last part of a path, or the page's name. */
export const nameOf = (path: string) => (path === HOME ? 'Home' : path === PC ? PC : crumbs(path).at(-1)!.name)

/** The icon of a tab. */
export const iconOf = (path: string): Kind => (path === HOME ? 'home' : path === PC ? 'computer' : /^[A-Z]:\\?$/i.test(path) ? 'drive' : 'folder')

/** The person's own folder goes by its name, as "Home" is the main page. */
export const labelOf = (place: Place) => (isDrive(place) ? `Drive (${place.name})` : place.name === 'Home' ? nameOf(place.path) : place.name)
