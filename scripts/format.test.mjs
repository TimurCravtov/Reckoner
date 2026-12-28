import assert from 'node:assert/strict'
import { test } from 'node:test'
import { date, kilobytes, size, typeName } from '../src/lib/explorer/format.ts'

test('sizes', () => {
  assert.equal(size(0), '0 B')
  assert.equal(size(1023), '1023 B')
  assert.equal(size(1536), '1.5 KB')
  assert.equal(size(200 * 1024 * 1024), '200 MB')
})

test('the Size column rounds up to whole kilobytes', () => {
  assert.equal(kilobytes(0), '0 KB')
  assert.equal(kilobytes(1), '1 KB')
  assert.equal(kilobytes(1025), '2 KB')
})

test('types', () => {
  assert.equal(typeName('src', true), 'File folder')
  assert.equal(typeName('Photo.JPG', false), 'Image')
  assert.equal(typeName('a.xyz', false), 'XYZ File')
  assert.equal(typeName('.env', false), 'File')
})

test('a file with no date shows none', () => {
  assert.equal(date(null), '')
})
