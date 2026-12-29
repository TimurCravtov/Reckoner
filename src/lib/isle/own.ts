// Tabs that the person makes. Nothing here knows about the page, so it can be tested on its own.
import { ICONS, type IconId } from './icons.ts'

/** A tab has room for so many squares. */
export const COLUMNS = 4
export const ROWS = 2
/** The most tabs of one's own: with more, their buttons would be too small. */
export const MOST = 4
export const LONGEST = { name: 24, note: 300 }

/** How many squares each takes, across and down. */
export const WIDGETS = {
  clock: { name: 'Clock', size: [2, 1] },
  date: { name: 'Date', size: [1, 1] },
  month: { name: 'Month', size: [2, 2] },
  timer: { name: 'Timer', size: [2, 1] },
  note: { name: 'Note', size: [2, 1] },
  music: { name: 'Music', size: [4, 1] },
  apps: { name: 'Apps', size: [4, 1] },
  scripts: { name: 'Scripts', size: [2, 2] },
  volume: { name: 'Volume', size: [2, 1] },
  brightness: { name: 'Brightness', size: [2, 1] },
  wifi: { name: 'Wi-Fi', size: [1, 1] },
  bluetooth: { name: 'Bluetooth', size: [1, 1] },
  microphone: { name: 'Mic', size: [1, 1] },
  battery: { name: 'Battery', size: [1, 1] },
  cpu: { name: 'CPU', size: [1, 1] },
  memory: { name: 'Memory', size: [1, 1] },
} as const satisfies Record<string, { name: string; size: readonly [number, number] }>

export type Widget = keyof typeof WIDGETS
export const ALL = Object.keys(WIDGETS) as Widget[]

export type OwnId = `own-${string}`

/** A widget and the square of its corner. */
export interface Placed {
  widget: Widget
  x: number
  y: number
}

export interface OwnTab {
  id: OwnId
  name: string
  icon: IconId
  /** Each kind once. */
  widgets: Placed[]
  /** What the note says. */
  note: string
}

export const has = (places: readonly Placed[], widget: Widget) => places.some((placed) => placed.widget === widget)

const squaresOf = ({ widget, x, y }: Placed) => {
  const [width, height] = WIDGETS[widget].size
  return Array.from({ length: width * height }, (_, i) => (y + Math.floor(i / width)) * COLUMNS + x + (i % width))
}

/** All places it can have, line by line. */
function spotsFor(widget: Widget): Placed[] {
  const [width, height] = WIDGETS[widget].size
  const spots: Placed[] = []
  for (let row = 0; row + height <= ROWS; row++) for (let column = 0; column + width <= COLUMNS; column++) spots.push({ widget, x: column, y: row })
  return spots
}

/** The same, those near to where it is first. */
function spotsOf({ widget, x, y }: Placed): Placed[] {
  const far = (spot: Placed) => Math.abs(spot.x - x) + Math.abs(spot.y - y)
  return spotsFor(widget).sort((a, b) => far(a) - far(b))
}

/** One of the places of each, the first that go together. Null if none do. */
function solve(choices: Placed[][]): Placed[] | null {
  const taken = new Set<number>()
  const places: Placed[] = []
  const next = (at: number): boolean => {
    const spots = choices[at]
    if (!spots) return true
    for (const spot of spots) {
      const squares = squaresOf(spot)
      if (squares.some((square) => taken.has(square))) continue
      for (const square of squares) taken.add(square)
      places.push(spot)
      if (next(at + 1)) return true
      places.pop()
      for (const square of squares) taken.delete(square)
    }
    return false
  }
  return next(0) ? places : null
}

/** With another one, where there is room for it. The others only move if there is none otherwise. Null if it does not fit. */
export function add(places: readonly Placed[], widget: Widget): Placed[] | null {
  return has(places, widget) ? null : solve([...places.map(spotsOf), spotsFor(widget)])
}

/** With one of them moved, as near to that square as it can be. Those in its way make room. Null if they cannot. */
export function put(places: readonly Placed[], widget: Widget, x: number, y: number): Placed[] | null {
  const [width, height] = WIDGETS[widget].size
  const to = { widget, x: Math.min(COLUMNS - width, Math.max(0, x)), y: Math.min(ROWS - height, Math.max(0, y)) }
  const under = new Set(squaresOf(to))
  const others = places.filter((placed) => placed.widget !== widget)
  const inWay = (placed: Placed) => squaresOf(placed).some((square) => under.has(square))
  const found = solve([[to], ...[...others.filter((placed) => !inWay(placed)), ...others.filter(inWay)].map(spotsOf)])
  // In the order in which they were.
  return found && places.map((placed) => found.find((each) => each.widget === placed.widget)!)
}

/** The tabs that were saved, without all that makes no sense. */
export function ownFrom(saved: unknown): OwnTab[] {
  const tabs: OwnTab[] = []
  for (const from of Array.isArray(saved) ? saved : []) {
    const { id, name, icon, widgets, note } = (from ?? {}) as Record<string, unknown>
    if (tabs.length === MOST || typeof id !== 'string' || !/^own-\w+$/.test(id) || tabs.some((tab) => tab.id === id)) continue
    let kept: Placed[] = []
    for (const each of Array.isArray(widgets) ? widgets : []) {
      // At first only their names were saved.
      const { widget, x, y } = (typeof each === 'string' ? { widget: each } : (each ?? {})) as Placed
      if (!ALL.includes(widget)) continue
      const more = add(kept, widget)
      if (more) kept = (Number.isInteger(x) && Number.isInteger(y) && put(more, widget, x, y)) || more
    }
    tabs.push({
      id: id as OwnId,
      name: typeof name === 'string' ? name.slice(0, LONGEST.name) : '',
      icon: typeof icon === 'string' && Object.hasOwn(ICONS, icon) ? (icon as IconId) : 'star',
      widgets: kept,
      note: typeof note === 'string' ? note.slice(0, LONGEST.note) : '',
    })
  }
  return tabs
}
