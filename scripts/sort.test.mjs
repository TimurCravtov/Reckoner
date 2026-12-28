import assert from 'node:assert/strict'
import { test } from 'node:test'
import { freeName, sortEntries } from '../src/lib/explorer/sort.ts'

const entry = (name, isDir = false, size = 0) => ({ name, isDir, size, modified: null })
const list = [entry('file10', false, 1), entry('file2', false, 2), entry('zoo', true)]
const names = (key, ascending) => sortEntries(list, key, ascending).map((e) => e.name)

test('folders first, numbers in order', () => {
  assert.deepEqual(names('name', true), ['zoo', 'file2', 'file10'])
})

test('folders stay first when the order is turned round', () => {
  assert.deepEqual(names('name', false), ['zoo', 'file10', 'file2'])
  assert.deepEqual(names('size', false), ['zoo', 'file2', 'file10'])
})

test('a taken name gets a number', () => {
  assert.equal(freeName('New folder', []), 'New folder')
  assert.equal(freeName('New folder', ['new folder', 'New folder (2)']), 'New folder (3)')
})
