import assert from 'node:assert/strict'
import test from 'node:test'
import { LEVELS, textSize, zoomed } from '../src/lib/explorer/zoom.ts'

test('zoom goes a level at a time and stops at the ends', () => {
  assert.equal(zoomed('grid', 1, 1), 1.25)
  assert.equal(zoomed('grid', 1, -1), 0.8)
  assert.equal(zoomed('grid', 1.1, 1), 1.25)
  assert.equal(zoomed('grid', LEVELS.grid.at(-1), 1), LEVELS.grid.at(-1))
  assert.equal(zoomed('details', LEVELS.details[0], -1), LEVELS.details[0])
})

test('text is the usual size without zoom and stays readable', () => {
  for (const layout of ['details', 'grid']) {
    assert.equal(textSize(layout, 1), 12)
    assert.ok(LEVELS[layout].every((zoom) => textSize(layout, zoom) >= 10))
  }
})
