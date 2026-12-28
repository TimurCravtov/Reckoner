import { ending } from '../explorer/format.ts'

export type Shown = 'image' | 'pdf'

const IMAGES = ['png', 'apng', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'bmp', 'ico', 'svg']

/** How a file can be shown, if it can. */
export function shownAs(name: string): Shown | null {
  const end = ending(name)
  return end === 'pdf' ? 'pdf' : IMAGES.includes(end) ? 'image' : null
}
