import assert from 'node:assert/strict'
import { test } from 'node:test'
import { add, close, EMPTY, move, pick, step, toggleSplit } from '../src/lib/explorer/panes.ts'

const one = { panes: [{ open: [1, 2, 3], shown: 1 }], active: 1 }
const two = { panes: [{ open: [1, 3], shown: 1 }, { open: [2], shown: 2 }], active: 2 }

test('a new tab opens next to the one in use', () => {
  assert.deepEqual(add(EMPTY, 1), { panes: [{ open: [1], shown: 1 }], active: 1 })
  assert.deepEqual(add(one, 4), { panes: [{ open: [1, 4, 2, 3], shown: 4 }], active: 4 })
})

test('a click shows the tab in its own pane', () => {
  assert.deepEqual(pick(two, 3), { panes: [{ open: [1, 3], shown: 3 }, { open: [2], shown: 2 }], active: 3 })
})

test('alt + click moves a tab out to a pane of its own', () => {
  assert.deepEqual(toggleSplit(one, 2), two)
})

test('alt + click on the tab that shows leaves its neighbour behind', () => {
  assert.deepEqual(toggleSplit(one, 1), { panes: [{ open: [2, 3], shown: 2 }, { open: [1], shown: 1 }], active: 1 })
})

test('alt + click again moves it back', () => {
  assert.deepEqual(toggleSplit(two, 2), { panes: [{ open: [1, 3, 2], shown: 2 }], active: 2 })
})

test('there is room for four panes', () => {
  const pane = (...open) => ({ open, shown: open[0] })
  const full = { panes: [pane(1, 5), pane(2), pane(3), pane(4)], active: 1 }
  assert.equal(toggleSplit(full, 5), full)
})

test('a tab can be dragged along its pane and into another', () => {
  assert.deepEqual(move(one, 1, 3).panes, [{ open: [2, 3, 1], shown: 1 }])
  assert.deepEqual(move(one, 3, 1).panes, [{ open: [3, 1, 2], shown: 3 }])
  assert.deepEqual(move(two, 2, 3), { panes: [{ open: [1, 2, 3], shown: 2 }], active: 2 })
})

test('a pane goes with its last tab', () => {
  assert.deepEqual(close(two, 2), { panes: [{ open: [1, 3], shown: 1 }], active: 1 })
  assert.deepEqual(close(two, 1), { panes: [{ open: [3], shown: 3 }, { open: [2], shown: 2 }], active: 2 })
})

test('stepping goes round the tabs of a pane, or on to the next pane', () => {
  assert.equal(step(one, -1).active, 3)
  assert.equal(step(two, 1).active, 1)
})
