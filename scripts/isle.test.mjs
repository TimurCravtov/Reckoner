import assert from 'node:assert/strict'
import test from 'node:test'
import { along, appName, clock, shapeOf, spotAt, touching, windowFor } from '../src/lib/isle/shape.ts'

const area = { width: 1920, height: 1032 }
const SIDES = ['top', 'bottom', 'left', 'right']

test('time reads as on a player', () => {
  assert.deepEqual([0, 7.9, 187, 3725, -3].map(clock), ['0:00', '0:07', '3:07', '1:02:05', '0:00'])
})

test('an app goes by its name, or by none', () => {
  assert.deepEqual(['Spotify.exe', 'C:\\a b\\vlc.exe', 'SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify', '308046B0AF4A39CB'].map(appName), ['Spotify', 'Vlc', 'SpotifyMusic', ''])
})

test('it sticks to the side it is let go nearest to', () => {
  assert.deepEqual([[900, 100], [900, 1000], [60, 500], [1800, 500]].map(([x, y]) => spotAt(x, y, area).side), SIDES)
  assert.equal(spotAt(960, 10, area).at, 0.5)
})

test('wherever it sticks and whatever it shows, its window is on the screen and against that side', () => {
  for (const side of SIDES)
    for (const at of [0, 0.3, 1])
      for (const open of [true, false])
        for (const page of ['home', 'controls', 'scripts', 'apps', 'outputs'])
          for (const peeking of [true, false])
            for (const music of [true, false]) {
              const shape = shapeOf({ open, page, peeking, music, dims: true, outputs: 20, scripts: 20 }, side)
              const w = windowFor({ side, at }, shape, area)
              assert.ok(w.x >= 0 && w.y >= 0 && w.x + w.width <= area.width && w.y + w.height <= area.height, JSON.stringify({ side, at, w }))
              assert.ok(w.width > shape.width && w.height > shape.height)
              assert.ok({ top: w.y === 0, bottom: w.y + w.height === area.height, left: w.x === 0, right: w.x + w.width === area.width }[side])
              // The middle never moves, so the shape grows in place.
              const middle = side === 'top' || side === 'bottom' ? w.x + w.width / 2 : w.y + w.height / 2
              assert.ok(Math.abs(middle - along({ side, at }, area)) < 1e-6)
            }
})

test('a drop lands where the island then is', () => {
  assert.deepEqual(touching({ side: 'right', at: 0.5 }, area), { x: 1888, y: 516 })
  assert.deepEqual(touching({ side: 'top', at: 0.5 }, area), { x: 960, y: 32 })
})
