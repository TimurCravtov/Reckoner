// What the person has arranged, kept between runs.
import type { SortKey } from '../explorer/sort'
import type { Speed } from '../home/speed'
import type { Spots } from '../home/spots'
import type { Widget } from '../home/widgets.svelte'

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
  /** The widgets on the main page. */
  widgets: [
    { id: 'w1', kind: 'clock', size: [3, 2] },
    { id: 'w2', kind: 'cpu', size: [3, 2] },
    { id: 'w3', kind: 'memory', size: [3, 2] },
    { id: 'w4', kind: 'speed', size: [3, 2] },
  ] as Widget[],
  /** Where each is, for each number of columns they were put in place for. */
  widgetSpots: {} as Record<string, Spots>,
  /** They close up towards the upper left corner by themselves. */
  widgetsPacked: true,
  /** What the last speed test found, and when. */
  speed: null as (Speed & { at: number }) | null,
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
