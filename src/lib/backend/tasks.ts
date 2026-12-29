// What the backend knows about running programs (src-tauri/src/tasks.rs).
import { invoke } from '@tauri-apps/api/core'

export interface Task {
  pid: number
  start: number
  name: string
  path: string | null
  /** Percent of the whole computer. */
  cpu: number
  memory: number
  /** Bytes read and written each second. */
  disk: number
}

export interface Tasks {
  cpu: number
  memory: number
  memory_total: number
  tasks: Task[]
}

/** The computer as a whole. How busy it is, is since the last look. */
export const lookAtLoad = () => invoke<Omit<Tasks, 'tasks'>>('load')
export const lookAtTasks = () => invoke<Tasks>('tasks')
export const endTasks = (which: Pick<Task, 'pid' | 'start'>[]) => invoke<void>('end_tasks', { which: which.map(({ pid, start }) => ({ pid, start })) })
export const program = (path: string) => invoke<{ name: string; icon: number[] } | null>('program', { path })
