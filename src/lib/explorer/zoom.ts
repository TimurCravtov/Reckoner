// How big the list is drawn. Each layout has its own steps: large icons can grow a lot, lines of text cannot.

export const LEVELS = {
  details: [0.8, 0.9, 1, 1.15, 1.3, 1.5, 1.75, 2],
  grid: [0.6, 0.8, 1, 1.25, 1.5, 2, 2.5, 3.5, 5],
}

export type Layout = keyof typeof LEVELS

/** The next level up (1) or down (-1); at the end it stays. */
export function zoomed(layout: Layout, zoom: number, way: 1 | -1): number {
  const beyond = LEVELS[layout].filter((level) => (level - zoom) * way > 0)
  return beyond.length ? (way > 0 ? Math.min(...beyond) : Math.max(...beyond)) : zoom
}

/** Names grow far less than the icons above them. */
export const textSize = (layout: Layout, zoom: number) =>
  layout === 'details' ? Math.max(10, 12 * zoom) : Math.min(16, Math.max(11, 12 + (zoom - 1) * 1.5))
