// The sets of icons for places, folders and files. Nothing here knows about the page, so it can be tested on its own.
import type { Category } from '../explorer/format'

export type Kind = 'folder' | 'drive' | 'home' | 'desktop' | 'documents' | 'downloads' | 'pictures' | 'computer' | 'cloud' | 'google' | 'tasks' | 'settings' | Category

export const SETS = { classic: 'Classic', bright: 'Bright', duotone: 'Two-tone', outline: 'Outline', solid: 'Solid', tiles: 'Tiles' } as const
export type SetId = keyof typeof SETS

/** What can have a set of its own, and the icons in it. */
export const GROUPS = {
  home: { name: 'Home', kinds: ['home'] },
  folders: { name: 'Folders', kinds: ['folder'] },
  places: { name: 'Desktop, Documents and others', kinds: ['desktop', 'documents', 'downloads', 'pictures', 'cloud', 'google'] },
  drives: { name: 'This PC and drives', kinds: ['computer', 'drive'] },
  pages: { name: 'Task manager and Settings', kinds: ['tasks', 'settings'] },
  files: { name: 'Files', kinds: ['image', 'text', 'code', 'audio', 'video', 'archive', 'pdf', 'app', 'other'] },
} as const satisfies Record<string, { name: string; kinds: readonly Kind[] }>
export type GroupId = keyof typeof GROUPS

const GROUP_OF = Object.fromEntries(Object.entries(GROUPS).flatMap(([id, { kinds }]) => kinds.map((kind) => [kind, id]))) as Record<Kind, GroupId>

export interface Choice {
  set: SetId
  /** Those that differ from it. */
  mix: Partial<Record<GroupId, SetId>>
}

/** The set that this icon is from. */
export function setOf(kind: Kind, { set, mix }: Choice): SetId {
  const id = mix?.[GROUP_OF[kind]] ?? set
  return Object.hasOwn(SETS, id) ? id : 'classic'
}

/** On 16 by 16. */
interface Glyph {
  colour: string
  /** Its closed shape. */
  body: string
  /** Lines on it. */
  detail?: string
  /** Lines beside it. */
  line?: string
}

const PAGE = 'M4.2 1.8h5.3L12.8 5v8a1.2 1.2 0 0 1-1.2 1.2H4.4A1.2 1.2 0 0 1 3.2 13V2.8a1 1 0 0 1 1-1z'
const SCREEN = 'M2.7 2.8h10.6A1.2 1.2 0 0 1 14.5 4v8a1.2 1.2 0 0 1-1.2 1.2H2.7A1.2 1.2 0 0 1 1.5 12V4a1.2 1.2 0 0 1 1.2-1.2z'
const page = (colour: string, detail?: string): Glyph => ({ colour, body: PAGE, detail })

export const GLYPHS: Record<Kind, Glyph> = {
  folder: { colour: '#e2a93a', body: 'M3 2.8h3.2L7.8 4.6H13A1.2 1.2 0 0 1 14.2 5.8V12a1.2 1.2 0 0 1-1.2 1.2H3A1.2 1.2 0 0 1 1.8 12V4A1.2 1.2 0 0 1 3 2.8z', detail: 'M1.8 7.2h12.4' },
  home: { colour: '#e07b3c', body: 'M2.2 7.1L8 2.2l5.8 4.9V13a.8.8 0 0 1-.8.8H3a.8.8 0 0 1-.8-.8z', detail: 'M6.3 13.8V9.5h3.4v4.3' },
  drive: { colour: '#8a8a8a', body: 'M2.7 4.5h10.6a1.2 1.2 0 0 1 1.2 1.2v4.6a1.2 1.2 0 0 1-1.2 1.2H2.7a1.2 1.2 0 0 1-1.2-1.2V5.7a1.2 1.2 0 0 1 1.2-1.2z', detail: 'M4 9h4M11.9 9h.1' },
  desktop: { colour: '#9474cf', body: 'M2.7 2.4h10.6a1.2 1.2 0 0 1 1.2 1.2v5.8a1.2 1.2 0 0 1-1.2 1.2H2.7a1.2 1.2 0 0 1-1.2-1.2V3.6a1.2 1.2 0 0 1 1.2-1.2z', detail: 'M5.5 8.3h5', line: 'M8 10.6v2.9M5.3 13.5h5.4' },
  documents: { colour: '#cf6b57', body: PAGE, detail: 'M5.6 7.5h4.8M5.6 10.3h3.4' },
  downloads: { colour: '#3da56b', body: 'M8 1.7a6.3 6.3 0 1 0 0 12.6A6.3 6.3 0 0 0 8 1.7z', detail: 'M8 4.9v5.7M5.5 8.2L8 10.7l2.5-2.5' },
  pictures: { colour: '#2f9d8a', body: SCREEN, detail: 'M3.3 11.2l3-3.9 2.6 3 1.5-1.7 2.3 2.6M11 5.5h.1' },
  computer: { colour: '#7d7d7d', body: 'M3.7 3.2h8.6a1 1 0 0 1 1 1v5.9H2.7V4.2a1 1 0 0 1 1-1z', line: 'M1.4 12.6h13.2' },
  cloud: { colour: '#969696', body: 'M4.4 12.8a3.1 3.1 0 0 1-.5-6.2A4.3 4.3 0 0 1 12.1 7.2a2.8 2.8 0 0 1-.1 5.6z' },
  google: { colour: '#2f9d58', body: 'M5.7 2.4h4.6l4.2 7.3-2.2 3.9H3.7L1.5 9.7z', detail: 'M5.7 2.4l4.2 7.3h4.6M8 6.4l-4.3 7.2' },
  tasks: { colour: '#cc4f48', body: SCREEN, detail: 'M3.4 8.3h2l1.4-3 2.2 5.6 1.4-2.6h2.2' },
  settings: {
    colour: '#747474',
    body: 'M6.69 3.28L6.9 1.59L9.1 1.59L9.31 3.28L10.42 3.74L11.75 2.69L13.31 4.25L12.26 5.58L12.72 6.69L14.41 6.9L14.41 9.1L12.72 9.31L12.26 10.42L13.31 11.75L11.75 13.31L10.42 12.26L9.31 12.72L9.1 14.41L6.9 14.41L6.69 12.72L5.58 12.26L4.25 13.31L2.69 11.75L3.74 10.42L3.28 9.31L1.59 9.1L1.59 6.9L3.28 6.69L3.74 5.58L2.69 4.25L4.25 2.69L5.58 3.74z',
    detail: 'M8 6a2 2 0 1 0 0 4 2 2 0 0 0 0-4z',
  },
  text: page('#858585', 'M5.6 7.5h4.8M5.6 10.3h4.8'),
  code: page('#7a9b3a', 'M6.7 7.4L4.9 9.4l1.8 2M9.3 7.4l1.8 2-1.8 2'),
  image: page('#2f9d8a', 'M4.9 11.5l2-2.7 1.6 1.8 1-1 1.6 1.9M10 7.1h.1'),
  audio: page('#d9467a', 'M6.8 11.3V7.6l3.2-.8v3.9M6.8 11.3h-.9M10 10.7h-.9'),
  video: page('#8a4fd0', 'M6.6 7.2l3.8 2.3-3.8 2.3z'),
  archive: page('#c0841a', 'M8 3.8v1.4M8 7v1.4M8 10.2v1.8'),
  pdf: page('#d13438', 'M5 11.9c3.7-1.8 3.7-7.3 2.3-5.5s.9 4.6 3.8 4.1'),
  app: page('#7d7d7d', 'M5.3 7.3h5.4v4.3H5.3zM5.3 9h5.4'),
  other: page('#969696'),
}
