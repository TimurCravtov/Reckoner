// The person's usual folders and the drives: how they are called and drawn.
import type { Place } from '../backend/files'
import type { Kind } from '../ui/FileIcon.svelte'
import { crumbs } from './paths.ts'

/** The path of the main page, which is no folder. */
export const HOME = ''

const KINDS: Record<string, Kind> = { Desktop: 'desktop', Documents: 'documents', Downloads: 'downloads', Pictures: 'pictures', Computer: 'computer' }

export const isDrive = (place: Place) => /^[A-Z]:$/.test(place.name)
export const kindOf = (place: Place): Kind => (isDrive(place) ? 'drive' : (KINDS[place.name] ?? 'folder'))

/** The last part of a path, or the main page's name. */
export const nameOf = (path: string) => (path === HOME ? 'Home' : crumbs(path).at(-1)!.name)

/** The person's own folder goes by its name, as "Home" is the main page. */
export const labelOf = (place: Place) => (isDrive(place) ? `Drive (${place.name})` : place.name === 'Home' ? nameOf(place.path) : place.name)
