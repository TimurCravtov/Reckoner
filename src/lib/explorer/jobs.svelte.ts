// Work that takes a while, shown as cards in the corner: packing and unpacking.
import { compressFiles, extractZip, stopWork, workId, type Entry } from '../backend/files'
import { explorer } from './explorer.svelte'
import { nameOf } from './places'
import { parent } from './paths'
import type { View } from './view.svelte'

export interface Job {
  id: number
  title: string
  percent: number
  state: 'running' | 'done' | 'failed'
  error: string
  /** What there is now that was not there before. */
  made: string[]
}

/** How long a finished card stays. One about a failure stays until it is closed. */
const LINGER = 6000

export const jobs = $state<Job[]>([])

export function dismiss(id: number) {
  const at = jobs.findIndex((job) => job.id === id)
  if (at >= 0) jobs.splice(at, 1)
}

export const cancel = (job: Job) => stopWork(job.id)

/** Goes to what a job made. */
export async function reveal(job: Job) {
  const dir = parent(job.made[0]!)
  const view = explorer.active
  if (!view || dir === null) return
  dismiss(job.id)
  if (view.path === dir) await view.load()
  else await view.go(dir)
  view.pick(job.made)
}

async function run(title: string, done: string, work: (id: number, tell: (percent: number) => void) => Promise<string[] | null>) {
  const id = workId()
  jobs.push({ id, title, percent: 0, state: 'running', error: '', made: [] })
  // The one in the list, which the page watches.
  const job = jobs.at(-1)!
  try {
    const made = await work(id, (percent) => (job.percent = percent))
    if (!made) return dismiss(id)
    Object.assign(job, { made, title: `${done} ${made.length === 1 ? nameOf(made[0]!) : `${made.length} items`}`, state: 'done' })
    setTimeout(() => dismiss(id), LINGER)
    await explorer.refresh()
  } catch (e) {
    Object.assign(job, { error: String(e), state: 'failed' })
  }
}

export const isZip = (entry: Entry) => !entry.isDir && /\.zip$/i.test(entry.name)

/** All of a ZIP: into a folder of its own, or loose beside it. */
export const extract = (zip: string, ownFolder: boolean) =>
  run(`Extracting ${nameOf(zip)}`, 'Extracted', (id, tell) => extractZip(id, zip, [], ownFolder, tell))

/** Some of the ZIP that is open, to the folder the ZIP is in. */
export function extractChosen(view: View) {
  const { zip, chosen } = view
  if (!zip || !chosen.length) return
  const what = chosen.length === 1 ? chosen[0]!.name : `${chosen.length} items`
  run(`Extracting ${what}`, 'Extracted', (id, tell) => extractZip(id, zip, chosen.map((e) => e.path), false, tell))
}

export function compress(entries: Entry[]) {
  const what = entries.length === 1 ? entries[0]!.name : `${entries.length} items`
  run(`Compressing ${what}`, 'Made', (id, tell) => compressFiles(id, entries.map((e) => e.path), tell))
}
