import assert from 'node:assert/strict'
import { test } from 'node:test'
import { date, size } from '../src/lib/explorer/format.ts'

test('sizes', () => {
  assert.equal(size(0), '0 B')
  assert.equal(size(1023), '1023 B')
  assert.equal(size(1536), '1.5 KB')
  assert.equal(size(200 * 1024 * 1024), '200 MB')
})

test('a file with no date shows none', () => {
  assert.equal(date(null), '')
})
