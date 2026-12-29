// The island's look as it is now. The island and the window with its settings both have this, and tell each other.
import { styleFrom, USUAL, type Style } from './style'

const KEY = 'isle-style'

function read(): Style {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? 'null')
    // The splash used to be among Reckoner's own settings.
    return styleFrom(saved ?? { splash: JSON.parse(localStorage.getItem('settings') ?? '{}').islandSplash })
  } catch {
    return { ...USUAL }
  }
}

export const style = $state(read())

export function restyle(change: Partial<Style>) {
  Object.assign(style, change)
  localStorage.setItem(KEY, JSON.stringify(style))
}

// This only comes from other windows.
addEventListener('storage', (e) => {
  if (e.key === KEY) Object.assign(style, read())
})
