// How things move. Short, and slowing down at the end. All of it stops with View > Animations.
import { tick } from 'svelte'
import { cubicOut } from 'svelte/easing'
import { settings } from '../settings/settings.svelte'

/** A duration, or none when animations are off. */
export const time = (ms: number) => (settings.animations ? ms : 0)

/** A menu or a dialog: comes up from slightly smaller. */
export const pop = (_: Element, { duration = 140 } = {}) => ({
  duration: time(duration),
  easing: cubicOut,
  css: (t: number) => `opacity: ${t}; transform: scale(${0.95 + 0.05 * t})`,
})

/** Takes its room little by little, in a line of things that share it. */
export const grow = (_: Element, { basis = 0, least = 0 } = {}) => ({
  duration: time(200),
  easing: cubicOut,
  css: (t: number) => `opacity: ${t}; ${basis ? `flex-basis: ${t * basis}px` : `flex-grow: ${t}`}; min-width: ${t * least}px; overflow: hidden`,
})

/** Changes the whole look at once, from one picture to the next. */
export function crossfade(change: () => void) {
  if (!settings.animations || !document.startViewTransition) return change()
  document.startViewTransition(() => {
    change()
    return tick()
  })
}
