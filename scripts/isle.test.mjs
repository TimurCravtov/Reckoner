import assert from 'node:assert/strict'
import test from 'node:test'
import { along, appName, clock, shapeOf, spotAt, touching, windowFor } from '../src/lib/isle/shape.ts'
import { daysBetween, daysOf, weekStart } from '../src/lib/isle/month.ts'
import { brightnessOf, dimFor, inkOn, styleFrom, TABS, tabsOf, USUAL } from '../src/lib/isle/style.ts'

const area = { width: 1920, height: 1032 }
const BUILDS = [{ scale: 1, apps: 6, date: true }, { scale: 0.8, apps: 0, date: false }, { scale: 1.4, apps: 10, date: true }]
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
        for (const peeking of [true, false])
          for (const music of [true, false])
            for (const build of BUILDS) {
            const shape = shapeOf({ open, peeking, music }, side, build)
            const w = windowFor({ side, at }, shape, area, build)
            assert.ok(w.x >= 0 && w.y >= 0 && w.x + w.width <= area.width && w.y + w.height <= area.height, JSON.stringify({ side, at, w }))
            assert.ok(w.width > shape.width && w.height > shape.height)
            assert.ok({ top: w.y === 0, bottom: w.y + w.height === area.height, left: w.x === 0, right: w.x + w.width === area.width }[side])
            // The middle never moves, so the shape grows in place.
            const middle = side === 'top' || side === 'bottom' ? w.x + w.width / 2 : w.y + w.height / 2
            assert.ok(Math.abs(middle - along({ side, at }, area, build)) < 1e-6)
          }
})

test('more apps make it wider, open only, and a size changes all of it', () => {
  const [usual, small, large] = BUILDS.map((build) => ({ open: shapeOf({ open: true }, 'top', build), shut: shapeOf({}, 'top', build) }))
  assert.deepEqual(usual, { open: { width: 336, height: 196 }, shut: { width: 204, height: 32 } })
  assert.ok(small.open.width < usual.open.width && small.shut.width < usual.shut.width)
  assert.deepEqual(large.open, { width: Math.round(488 * 1.4), height: 274 })
  assert.equal(shapeOf({}, 'top', { ...BUILDS[0], apps: 10 }).width, 204)
})

test('a saved look is taken over, but nothing in it that makes no sense', () => {
  assert.deepEqual(styleFrom(null), USUAL)
  assert.deepEqual(styleFrom({ splash: undefined }), USUAL)
  assert.deepEqual(styleFrom({ transparency: 400, cover: -5, darken: 900, apps: -2, size: 'big', accent: 'red', background: '#12', date: 0 }), { ...USUAL, transparency: 70, cover: 0, darken: 100, apps: 0 })
  assert.deepEqual(styleFrom({ accent: '#FF8800', background: '#F2F2F2', splash: false }), { ...USUAL, accent: '#ff8800', background: '#f2f2f2', splash: false })
})

test('its tabs keep their order, new ones come last, and one always stays', () => {
  const tabs = (saved) => tabsOf(styleFrom(saved))
  assert.deepEqual(tabs({}), [...TABS])
  assert.deepEqual(tabs({ tabs: ['scripts', 'home', 'controls'] }), ['scripts', 'home', 'controls', 'calendar'])
  assert.deepEqual(tabs({ tabs: ['calendar', 'calendar', 'nonsense', 7], hidden: ['controls', 'nonsense'] }), ['calendar', 'home', 'scripts'])
  assert.deepEqual(tabs({ tabs: 'home', hidden: [...TABS] }), [...TABS])
  assert.deepEqual(tabs({ hidden: ['home', 'controls', 'scripts'] }), ['calendar'])
})

test('a month is six weeks from the day a week begins with', () => {
  const told = (year, month, first) => daysOf(year, month, first).map((day) => `${day.getMonth() + 1}/${day.getDate()}`)
  // December 2026 begins on a Tuesday.
  assert.deepEqual(told(2026, 11, 1).slice(0, 3), ['11/30', '12/1', '12/2'])
  assert.deepEqual(told(2026, 11, 0).slice(0, 3), ['11/29', '11/30', '12/1'])
  // February 2027 on a Monday, with exactly four weeks.
  assert.equal(told(2027, 1, 1)[0], '2/1')
  for (let month = -14; month < 30; month++)
    for (let first = 0; first < 7; first++) {
      const days = daysOf(2026, month, first)
      const last = new Date(2026, month + 1, 0).getDate()
      assert.equal(days[0].getDay(), first)
      assert.equal(new Set(days.map((day) => day.toDateString())).size, 42)
      assert.equal(days.filter((day) => day.getMonth() === new Date(2026, month, 1).getMonth()).length, last)
    }
})

test('days are counted by the calendar, also when the clocks change', () => {
  assert.equal(daysBetween(new Date(2026, 11, 29, 23, 59), new Date(2026, 11, 30, 0, 1)), 1)
  assert.equal(daysBetween(new Date(2026, 0, 1), new Date(2027, 0, 1)), 365)
  assert.equal(daysBetween(new Date(2026, 2, 30), new Date(2026, 2, 28)), -2)
  assert.deepEqual(['en-US', 'de-DE', 'ro-MD'].map(weekStart), [0, 1, 1])
})

test('a bright cover is dimmed, a dark one is left alone', () => {
  const plain = (...rgb) => Array.from({ length: 16 }, () => [...rgb, 255]).flat()
  const dim = (darken, ...rgb) => dimFor(brightnessOf(plain(...rgb)), darken)
  assert.ok(Math.abs(dim(80, 255, 255, 255) - 0.2) < 1e-9)
  assert.ok(dim(80, 255, 220, 0) < 0.3)
  assert.equal(dim(80, 20, 30, 90), 1)
  assert.equal(dim(0, 255, 255, 255), 1)
  assert.ok(dim(100, 255, 255, 255) < 1e-9)
  assert.equal(dim(100, 0, 0, 0), 1)
})

test('what is on the accent colour can be read', () => {
  assert.deepEqual(['#b8d0e9', '#ffffff', '#ffd166', '#1a1a80', '#000000'].map(inkOn), ['#141414', '#141414', '#141414', '#ffffff', '#ffffff'])
})

test('a drop lands where the island then is', () => {
  assert.deepEqual(touching({ side: 'right', at: 0.5 }, area), { x: 1888, y: 516 })
  assert.deepEqual(touching({ side: 'top', at: 0.5 }, area), { x: 960, y: 32 })
})
