import assert from 'node:assert/strict'
import { test } from 'node:test'
import { crumbs, parent } from '../src/lib/explorer/paths.ts'

const paths = (path) => crumbs(path).map((c) => c.path)

test('a Windows path', () => {
  assert.deepEqual(paths('C:\\Users\\me'), ['C:\\', 'C:\\Users', 'C:\\Users\\me'])
  assert.equal(parent('C:\\Users'), 'C:\\')
  assert.equal(parent('C:\\'), null)
})

test('a network share', () => {
  assert.deepEqual(paths('\\\\nas\\films\\old'), ['\\\\nas\\films', '\\\\nas\\films\\old'])
  assert.equal(parent('\\\\nas\\films'), null)
})

test('a Unix path', () => {
  assert.deepEqual(paths('/storage/emulated/0'), ['/', '/storage', '/storage/emulated', '/storage/emulated/0'])
  assert.equal(parent('/'), null)
})

test('a backslash is part of a name outside Windows', () => {
  assert.deepEqual(paths('/a\\b'), ['/', '/a\\b'])
})
