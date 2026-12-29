import { ICONS } from './icons'
import { WIDGETS, type OwnTab } from './own'
import type { Tab, TABS } from './style'

interface About {
  name: string
  note: string
  icon: string
}

const TAB: Record<(typeof TABS)[number], About> = {
  home: { name: 'Music and apps', note: 'What plays, or the time, and your apps', icon: 'M9 17.5V6l10-2v11.5M9 17.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM19 15.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z' },
  controls: { name: 'Controls', note: 'Wi-Fi, Bluetooth, microphone, sound and brightness', icon: 'M4 8h8M18 8h2M4 16h2M12 16h8M15 5.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6zM9 13.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6z' },
  calendar: { name: 'Calendar', note: 'The month, and how far away a day is', icon: 'M7 5.5h10a3 3 0 0 1 3 3V17a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V8.5a3 3 0 0 1 3-3zM4 10.5h16M8.5 3.5v3.5M15.5 3.5v3.5' },
  scripts: { name: 'Scripts', note: 'Your own Go, Python and Bash scripts', icon: 'M5 7l5 5-5 5M12.5 17.5H19' },
}

/** What a tab is called, and its icon. */
export function about(tab: Tab, own: OwnTab[]): About {
  const mine = own.find(({ id }) => id === tab)
  if (mine) return { name: mine.name.trim() || 'My tab', note: mine.widgets.map(({ widget }) => WIDGETS[widget].name).join(', ') || 'Nothing in it yet', icon: ICONS[mine.icon] }
  return TAB[tab as keyof typeof TAB]
}
