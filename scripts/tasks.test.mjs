import assert from 'node:assert/strict'
import test from 'node:test'
import { grouped, sorted } from '../src/lib/tasks/groups.ts'

const task = (pid, name, cpu, memory, path = `C:\\${name}`) => ({ pid, start: 1, name, path, cpu, memory, disk: 1 })
const tasks = [task(1, 'b.exe', 1, 10), task(2, 'a.exe', 0.01, 50), task(3, 'B.exe', 2, 30, 'C:\\B.EXE'), task(4, 'c.exe', 0.02, 5), task(5, 'b.exe', 0, 1, null)]

test('tasks of one program are one group with their sums', () => {
  const groups = grouped(tasks)
  assert.deepEqual(groups.map((g) => [g.name, g.cpu, g.memory, g.disk, g.tasks.map((t) => t.pid)]), [
    ['b.exe', 3, 40, 2, [3, 1]],
    ['a.exe', 0.01, 50, 1, [2]],
    ['c.exe', 0.02, 5, 1, [4]],
    ['b.exe', 0, 1, 1, [5]],
  ])
})

test('groups sort by what is asked, and those that look equal by name', () => {
  const order = (key, ascending) => sorted(grouped(tasks), key, ascending, (g) => g.name).map((g) => g.name)
  assert.deepEqual(order('cpu', false), ['b.exe', 'a.exe', 'b.exe', 'c.exe'])
  assert.deepEqual(order('memory', false), ['a.exe', 'b.exe', 'c.exe', 'b.exe'])
  assert.deepEqual(order('name', true), ['a.exe', 'b.exe', 'b.exe', 'c.exe'])
})
