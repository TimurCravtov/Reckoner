// The tasks as they are listed: those of one program together, as a browser alone can have dozens.
import type { Task } from '../backend/tasks'

export type SortKey = 'name' | 'cpu' | 'memory' | 'disk'

export interface Group {
  /** Stays the same from one look to the next. */
  key: string
  path: string | null
  name: string
  cpu: number
  memory: number
  disk: number
  /** The one that takes the most memory first. */
  tasks: Task[]
}

export function grouped(tasks: Task[]): Group[] {
  const groups = new Map<string, Group>()
  for (const task of tasks) {
    const key = (task.path ?? task.name).toLowerCase()
    const group = groups.get(key)
    if (group) {
      group.cpu += task.cpu
      group.memory += task.memory
      group.disk += task.disk
      group.tasks.push(task)
    } else groups.set(key, { key, path: task.path, name: task.name, cpu: task.cpu, memory: task.memory, disk: task.disk, tasks: [task] })
  }
  for (const { tasks } of groups.values()) tasks.sort((a, b) => b.memory - a.memory || a.pid - b.pid)
  return [...groups.values()]
}

const names = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

/** `nameOf` gives what a group is called on screen. Equal ones go by name, so that idle ones keep still. */
export function sorted(groups: Group[], key: SortKey, ascending: boolean, nameOf: (group: Group) => string): Group[] {
  const way = ascending ? 1 : -1
  const byName = (a: Group, b: Group) => names.compare(nameOf(a), nameOf(b))
  // To a tenth, as shown: what looks equal should not change places.
  const value = (group: Group) => (key === 'cpu' ? Math.round(group.cpu * 10) : key === 'name' ? 0 : group[key])
  return [...groups].sort((a, b) => (key === 'name' ? way * byName(a, b) : way * (value(a) - value(b)) || byName(a, b)))
}
