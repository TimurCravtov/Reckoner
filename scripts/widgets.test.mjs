import assert from 'node:assert/strict'
import { test } from 'node:test'
import { meter } from '../src/lib/home/speed.ts'
import { layOut, moveTo, pushIn, settle, settleNear } from '../src/lib/home/spots.ts'

/** No two in one place, and none past the edge. */
function sound(spots, sizes, columns) {
  const taken = new Set()
  for (const [k, [column, row]] of Object.entries(spots)) {
    assert.ok(column >= 0 && row >= 0 && column + sizes[k][0] <= columns, `${k} at ${column},${row}`)
    for (let x = 0; x < sizes[k][0]; x++) for (let y = 0; y < sizes[k][1]; y++) {
      const cell = `${column + x},${row + y}`
      assert.ok(!taken.has(cell), `${k} is on another at ${cell}`)
      taken.add(cell)
    }
  }
}

test('without places of their own they fill the rows', () => {
  const sizes = { a: [3, 2], b: [3, 1], c: [3, 1], d: [3, 1] }
  assert.deepEqual(layOut(['a', 'b', 'c', 'd'], sizes, 9, {}), { a: [0, 0], b: [3, 0], c: [6, 0], d: [3, 1] })
})

test('two of one size change places, and a third stays', () => {
  const sizes = { a: [3, 1], b: [3, 1], c: [3, 1] }
  assert.deepEqual(moveTo('a', [3, 0], { a: [0, 0], b: [3, 0], c: [6, 0] }, sizes, 9), { a: [3, 0], b: [0, 0], c: [6, 0] })
})

test('wherever one goes and however large it gets, none is ever on another', () => {
  const sizes = { a: [3, 2], b: [2, 1], c: [6, 4], d: [3, 3], e: [3, 1], f: [5, 1] }
  let spots = layOut(Object.keys(sizes), sizes, 12, {})
  let seed = 7
  const next = (n) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n
  for (let i = 0; i < 2000; i++) {
    const key = Object.keys(sizes)[next(6)]
    sizes[key] = [2 + next(7), 1 + next(6)]
    spots = moveTo(key, [next(16) - 2, next(9) - 1], spots, sizes, 12)
    sound(spots, sizes, 12)
    spots = layOut(Object.keys(sizes), sizes, 12, spots)
    sound(spots, sizes, 12)
  }
})

test('closed up, one goes in between two others, which move along', () => {
  const sizes = { a: [3, 1], b: [3, 1], c: [3, 1] }
  const row = { a: [0, 0], b: [3, 0], c: [6, 0] }
  assert.deepEqual(settleNear('c', [3, 0], row, sizes, 9), { a: [0, 0], c: [3, 0], b: [6, 0] })
  assert.deepEqual(settleNear('a', [0, 1], row, sizes, 9), { b: [0, 0], c: [3, 0], a: [0, 1] })
})

test('closed up, none is ever on another, none can go further', () => {
  const sizes = Object.fromEntries(Array.from({ length: 40 }, (_, i) => [`w${i}`, [2 + (i % 4), 1 + (i % 3)]]))
  const keys = Object.keys(sizes)
  let spots = settle(layOut(keys, sizes, 12, {}), sizes)
  let seed = 11
  const next = (n) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n
  for (let i = 0; i < 60; i++) {
    const key = keys[next(40)]
    sizes[key] = [2 + next(5), 1 + next(3)]
    const given = layOut(keys, sizes, 12, spots)
    spots = settle(pushIn(key, given[key], given, sizes, 12) || moveTo(key, given[key], given, sizes, 12), sizes)
    sound(spots, sizes, 12)
    spots = settleNear(key, [next(12), next(12)], spots, sizes, 12)
    sound(spots, sizes, 12)
    assert.deepEqual(settle(spots, sizes), spots)
  }
})

test('the rate is in megabits, without the slow first second', () => {
  let at = 0
  const add = meter(() => at)
  at = 500
  assert.equal(add(62_500), 1)
  at = 1100
  add(0)
  at = 2100
  assert.equal(add(12_500_000), 100)
})
