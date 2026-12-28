import assert from 'node:assert/strict'
import test from 'node:test'
import { boxBetween, same, span, toggled, touches } from '../src/lib/explorer/picking.ts'

test('a box is the same whichever way it is drawn', () => {
  const box = { left: 1, top: 2, right: 5, bottom: 9 }
  assert.deepEqual(boxBetween(1, 2, 5, 9), box)
  assert.deepEqual(boxBetween(5, 9, 1, 2), box)
  assert.deepEqual(boxBetween(5, 2, 1, 9), box)
})

test('a box takes what it touches, not what it only borders on', () => {
  const tile = boxBetween(10, 10, 20, 20)
  assert.ok(touches(boxBetween(0, 0, 11, 11), tile))
  assert.ok(touches(boxBetween(12, 12, 13, 13), tile))
  assert.ok(!touches(boxBetween(0, 0, 10, 10), tile))
  assert.ok(!touches(boxBetween(0, 12, 9, 13), tile))
})

test('a span runs both ways and copes with a start that is gone', () => {
  const paths = ['a', 'b', 'c', 'd']
  assert.deepEqual(span(paths, 'b', 'd'), ['b', 'c', 'd'])
  assert.deepEqual(span(paths, 'd', 'b'), ['b', 'c', 'd'])
  assert.deepEqual(span(paths, null, 'c'), ['c'])
  assert.deepEqual(span(paths, 'gone', 'c'), ['c'])
})

test('toggling adds or takes out and leaves the old set alone', () => {
  const old = new Set(['a'])
  assert.ok(same(toggled(old, 'b'), new Set(['b', 'a'])))
  assert.ok(same(toggled(old, 'a'), new Set()))
  assert.ok(same(old, new Set(['a'])))
})
