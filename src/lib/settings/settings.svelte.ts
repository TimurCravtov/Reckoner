// What the person has arranged, kept between runs.
import type { SortKey } from '../explorer/sort'

export type Column = SortKey

const defaults = {
  theme: (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light') as 'light' | 'dark',
  animations: !matchMedia('(prefers-reduced-motion: reduce)').matches,
  /** Whether the island splashes when it lands on a side or is removed. */
  islandSplash: true,
  showHidden: false,
  /** Count every folder in the list, not only the one selected. */
  folderSizes: false,
  view: 'details' as 'details' | 'grid',
  zoom: { details: 1, grid: 1 },
  sortKey: 'name' as SortKey,
  ascending: true,
  columns: ['name', 'modified', 'type', 'size'] as Column[],
  navWidth: 200,
  /** Whether a click on a picture or a PDF shows it on the right. */
  preview: true,
  previewWidth: 380,
  /** The folders opened last, the newest first. */
  recent: [] as string[],
}

function load(): Partial<typeof defaults> {
  try {
    return JSON.parse(localStorage.getItem('settings') ?? '{}')
  } catch {
    return {}
  }
}

export const settings = $state({ ...defaults, ...load() })

$effect.root(() => {
  $effect(() => {
    document.documentElement.dataset.theme = settings.theme
    document.documentElement.classList.toggle('still', !settings.animations)
    localStorage.setItem('settings', JSON.stringify(settings))
  })
})
