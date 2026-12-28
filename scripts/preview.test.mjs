import assert from 'node:assert/strict'
import test from 'node:test'
import { shownAs } from '../src/lib/preview/kinds.ts'
import { fitted, held, MOST, WHOLE, zoomedAt } from '../src/lib/preview/panZoom.ts'

const frame = { width: 200, height: 100 }

test('images and PDFs can be shown, others not', () => {
  assert.equal(shownAs('a.PNG'), 'image')
  assert.equal(shownAs('a.svg'), 'image')
  assert.equal(shownAs('a.b.pdf'), 'pdf')
  assert.equal(shownAs('a.txt'), null)
  assert.equal(shownAs('png'), null)
})

test('a picture is made to fit, but only a drawing is blown up', () => {
  assert.deepEqual(fitted({ width: 400, height: 400 }, frame, false), { width: 100, height: 100 })
  assert.deepEqual(fitted({ width: 10, height: 10 }, frame, false), { width: 10, height: 10 })
  assert.deepEqual(fitted({ width: 10, height: 10 }, frame, true), { width: 100, height: 100 })
})

test('zooming keeps the point under the pointer and stops at the ends', () => {
  const look = zoomedAt({ zoom: 2, x: 10, y: -4 }, 1.5, 30, 20)
  // The same spot of the picture, before and after.
  assert.equal((30 - 10) / 2, (30 - look.x) / look.zoom)
  assert.equal((20 + 4) / 2, (20 - look.y) / look.zoom)
  assert.equal(zoomedAt(WHOLE, 1e6, 0, 0).zoom, MOST)
  assert.equal(zoomedAt(WHOLE, 0.1, 0, 0).zoom, 1)
})

test('a picture cannot be dragged out of sight', () => {
  const fit = { width: 100, height: 100 }
  assert.deepEqual(held({ zoom: 1, x: 50, y: 50 }, fit, frame), { zoom: 1, x: 0, y: 0 })
  assert.deepEqual(held({ zoom: 4, x: 500, y: -500 }, fit, frame), { zoom: 4, x: 100, y: -150 })
})
