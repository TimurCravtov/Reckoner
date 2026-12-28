import assert from 'node:assert/strict'
import { test } from 'node:test'
import { add, close, drop, EMPTY, pick, step, toggleSplit } from '../src/lib/explorer/panes.ts'

const one = { panes: [{ key: 1, open: [1, 2, 3], shown: 1 }], active: 1 }
const two = { panes: [{ key: 1, open: [1, 3], shown: 1 }, { key: 2, open: [2], shown: 2 }], active: 2 }

/** Without the keys, which have a test of their own. */
const same = (now, expected) => {
  const bare = (v) => JSON.parse(JSON.stringify(v, (k, x) => (k === 'key' ? undefined : x)))
  assert.deepEqual(bare(now), bare(expected))
}

test('a new tab opens next to the one in use', () => {
  same(add(EMPTY, 1), { panes: [{ open: [1], shown: 1 }], active: 1 })
  same(add(one, 4), { panes: [{ open: [1, 4, 2, 3], shown: 4 }], active: 4 })
})

test('a click shows the tab in its own pane', () => {
  same(pick(two, 3), { panes: [{ open: [1, 3], shown: 3 }, { open: [2], shown: 2 }], active: 3 })
})

test('alt + click moves a tab out to a pane of its own', () => {
  same(toggleSplit(one, 2), two)
})

test('alt + click on the tab that shows leaves its neighbour behind', () => {
  same(toggleSplit(one, 1), { panes: [{ open: [2, 3], shown: 2 }, { open: [1], shown: 1 }], active: 1 })
})

test('alt + click again moves it back', () => {
  same(toggleSplit(two, 2), { panes: [{ open: [1, 3, 2], shown: 2 }], active: 2 })
})

test('there is room for four panes', () => {
  const pane = (...open) => ({ open, shown: open[0] })
  const full = { panes: [pane(1, 5), pane(2), pane(3), pane(4)], active: 1 }
  assert.equal(toggleSplit(full, 5), full)
})

test('a tab can be dragged along its line', () => {
  const order = (id, at) => drop(one, id, { pane: 0, at }).panes[0].open
  same(order(1, 3), [2, 3, 1])
  same(order(1, 2), [2, 1, 3])
  same(order(3, 0), [3, 1, 2])
  same(order(2, 1), [1, 2, 3])
  same(order(2, 2), [1, 2, 3])
})

test('a tab can be dragged into the line of another pane', () => {
  same(drop(two, 3, { pane: 1, at: 0 }), { panes: [{ open: [1], shown: 1 }, { open: [3, 2], shown: 3 }], active: 3 })
  same(drop(two, 2, { pane: 0, at: 1 }), { panes: [{ open: [1, 2, 3], shown: 2 }], active: 2 })
})

test('a tab dropped on a pane joins it, or stands on the side it is dropped on', () => {
  same(drop(two, 1, { pane: 1, side: 'into' }).panes, [{ open: [3], shown: 3 }, { open: [2, 1], shown: 1 }])
  same(drop(one, 2, { pane: 0, side: 'left' }).panes, [{ open: [2], shown: 2 }, { open: [1, 3], shown: 1 }])
  same(drop(two, 3, { pane: 1, side: 'right' }).panes.map((p) => p.open), [[1], [2], [3]])
})

test('a pane with one tab can change sides, and is left alone on itself', () => {
  same(drop(two, 2, { pane: 0, side: 'left' }).panes.map((p) => p.open), [[2], [1, 3]])
  assert.equal(drop(two, 2, { pane: 1, side: 'right' }), two)
  assert.equal(drop(two, 2, { pane: 1, side: 'into' }), two)
})

test('a pane goes with its last tab', () => {
  same(close(two, 2), { panes: [{ open: [1, 3], shown: 1 }], active: 1 })
  same(close(two, 1), { panes: [{ open: [3], shown: 3 }, { open: [2], shown: 2 }], active: 2 })
})

test('stepping goes round the tabs of a pane, or on to the next pane', () => {
  assert.equal(step(one, -1).active, 3)
  assert.equal(step(two, 1).active, 1)
})

test('a pane keeps its key, and a new one gets another', () => {
  const keys = (s) => s.panes.map((p) => p.key)
  assert.deepEqual(keys(drop(one, 2, { pane: 0, side: 'left' })), [2, 1])
  assert.deepEqual(keys(drop(two, 2, { pane: 0, side: 'left' })), [2, 1])
  assert.deepEqual(keys(toggleSplit(two, 2)), [1])
})
