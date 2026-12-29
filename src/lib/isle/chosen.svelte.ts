// The island's look as it is now. The island and the window with its settings both have this, and tell each other.
import type { OwnId, OwnTab } from './own'
import { styleFrom, USUAL, type Style, type Tab } from './style'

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

export const changeOwn = (id: OwnId, to: Partial<OwnTab>) => restyle({ own: style.own.map((tab) => (tab.id === id ? { ...tab, ...to } : tab)) })

const EDITING = 'isle-settings'

/** Held for as long as the window with the settings is there: the browser lets go of it, however that window ends. */
export const holdEditing = () =>
  void navigator.locks.request(EDITING, () => {
    new BroadcastChannel(EDITING).postMessage('here')
    return new Promise<never>(() => {})
  })

/** Tells the island when that window comes and goes. */
export function onEditing(tell: (on: boolean) => void) {
  const channel = new BroadcastChannel(EDITING)
  const stop = new AbortController()
  const begin = () => {
    tell(true)
    // Its turn comes when the window has gone.
    navigator.locks.request(EDITING, { signal: stop.signal }, () => tell(false)).catch(() => {})
  }
  channel.onmessage = begin
  // It may be there already, as when the island was removed and brought back.
  navigator.locks.query().then(({ held }) => held?.some((lock) => lock.name === EDITING) && !stop.signal.aborted && begin(), () => {})
  return () => {
    stop.abort()
    channel.close()
  }
}

const SHOW = 'isle-show'

/** Asks the island to turn to a tab. */
export function showTab(tab: Tab) {
  const channel = new BroadcastChannel(SHOW)
  channel.postMessage(tab)
  channel.close()
}

export function onShow(tell: (tab: Tab) => void) {
  const channel = new BroadcastChannel(SHOW)
  channel.onmessage = (e) => tell(e.data)
  return () => channel.close()
}

// This only comes from other windows.
addEventListener('storage', (e) => {
  if (e.key === KEY) Object.assign(style, read())
})
