import assert from 'node:assert/strict'
import test from 'node:test'
import { GLYPHS, GROUPS, setOf, SETS } from '../src/lib/ui/iconSets.ts'

test('every icon is in one group and has a shape', () => {
  const kinds = Object.values(GROUPS).flatMap((group) => group.kinds)
  assert.equal(new Set(kinds).size, kinds.length)
  assert.deepEqual([...kinds].sort(), Object.keys(GLYPHS).sort())
  for (const [kind, { colour, body }] of Object.entries(GLYPHS)) {
    assert.match(body, /^M.*z$/, kind)
    // No blue: that is for the accent and the logo.
    const [red, green, blue] = [1, 3, 5].map((at) => parseInt(colour.slice(at, at + 2), 16))
    assert.ok(blue <= Math.max(red, green) || red > 120, `${kind} ${colour}`)
  }
})

test('icons are from the set chosen, unless their group has its own', () => {
  assert.equal(setOf('home', { set: 'tiles', mix: {} }), 'tiles')
  assert.equal(setOf('home', { set: 'tiles', mix: { home: 'outline' } }), 'outline')
  assert.equal(setOf('folder', { set: 'tiles', mix: { home: 'outline' } }), 'tiles')
  assert.equal(setOf('pdf', { set: 'tiles', mix: { files: 'classic' } }), 'classic')
  // One that is no more.
  assert.equal(setOf('home', { set: 'gone', mix: {} }), 'classic')
  assert.ok(Object.hasOwn(SETS, 'classic'))
})
