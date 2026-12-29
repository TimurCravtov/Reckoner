// How busy the computer is, looked at only while a widget shows it.
import { lookAtLoad } from '../backend/tasks'

/** Seconds between two looks, and how many are kept: two minutes. */
export const EVERY = 2
export const KEPT = 60

export const load = $state({ cpu: [] as number[], memory: [] as number[], total: 0 })

let users = 0
let timer = 0
let run = 0

async function look(mine: number) {
  // Nobody is looking while the window is minimized.
  const now = document.hidden ? null : await lookAtLoad().catch(() => null)
  if (mine !== run) return
  if (now) {
    // The first look only starts the count: there is nothing before it to tell from.
    if (load.total) load.cpu = [...load.cpu, now.cpu / 100].slice(-KEPT)
    load.memory = [...load.memory, now.memory / now.memory_total].slice(-KEPT)
  }
  const first = !!now && !load.total
  if (now) load.total = now.memory_total
  timer = window.setTimeout(look, first ? 500 : EVERY * 1000, mine)
}

export function watchLoad() {
  if (!users++) {
    Object.assign(load, { cpu: [], memory: [], total: 0 })
    look(++run)
  }
  return () => {
    if (--users) return
    run++
    clearTimeout(timer)
  }
}
