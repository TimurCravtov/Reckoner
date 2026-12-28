// What the person has arranged, kept between runs.
import type { SortKey } from '../explorer/sort'

export type Column = SortKey

const defaults = {
  theme: (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light') as 'light' | 'dark',
  showHidden: false,
  view: 'details' as 'details' | 'grid',
  sortKey: 'name' as SortKey,
  ascending: true,
  columns: ['name', 'modified', 'type', 'size'] as Column[],
  navWidth: 200,
}

function load(): Partial<typeof defaults> {
  try {
    return JSON.parse(localStorage.getItem('settings') ?? '{}')
  } catch {
    return {}
  }
}

export const settings = $state({ ...defaults, ...load() })

/** The column already sorted by turns round; another starts ascending. */
export function sortBy(key: SortKey) {
  settings.ascending = settings.sortKey === key ? !settings.ascending : true
  settings.sortKey = key
}

$effect.root(() => {
  $effect(() => {
    document.documentElement.dataset.theme = settings.theme
    localStorage.setItem('settings', JSON.stringify(settings))
  })
})
