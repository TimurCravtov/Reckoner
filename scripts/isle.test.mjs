import assert from 'node:assert/strict'
import test from 'node:test'
import { appName, clock, roomFor, shapeOf } from '../src/lib/isle/shape.ts'

test('time reads as on a player', () => {
  assert.deepEqual([0, 7.9, 187, 3725, -3].map(clock), ['0:00', '0:07', '3:07', '1:02:05', '0:00'])
})

test('an app goes by its name, or by none', () => {
  assert.deepEqual(['Spotify.exe', 'C:\\a b\\vlc.exe', 'SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify', '308046B0AF4A39CB'].map(appName), ['Spotify', 'Vlc', 'SpotifyMusic', ''])
})

test('the window always has room for the shape, and little more while it is closed', () => {
  for (const open of [true, false])
    for (const choosing of [true, false])
      for (const peeking of [true, false])
        for (const music of [true, false]) {
          const shape = shapeOf({ open, choosing, peeking, music })
          const room = roomFor(shape)
          assert.ok(room.width > shape.width && room.height > shape.height)
          if (!open) assert.ok(room.width - shape.width <= 16 && room.height - shape.height <= 14)
        }
})
