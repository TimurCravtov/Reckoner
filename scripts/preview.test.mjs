import assert from 'node:assert/strict'
import test from 'node:test'
import { isMarkdown, shownAs } from '../src/lib/preview/kinds.ts'
import { htmlOf, slug } from '../src/lib/preview/markdown.ts'
import { folderAddress, harmless, textOf } from '../src/lib/preview/text.ts'
import { fitted, held, MOST, WHOLE, zoomedAt } from '../src/lib/preview/panZoom.ts'

const frame = { width: 200, height: 100 }

test('each kind of file is shown its own way, others not', () => {
  assert.equal(shownAs('a.PNG'), 'image')
  assert.equal(shownAs('a.svg'), 'image')
  assert.equal(shownAs('a.b.pdf'), 'pdf')
  assert.equal(shownAs('a.txt'), 'text')
  assert.equal(shownAs('.gitignore'), 'text')
  assert.equal(shownAs('LICENSE'), 'text')
  assert.equal(shownAs('a.HTM'), 'html')
  assert.equal(shownAs('a.mp4'), 'video')
  assert.deepEqual(['a.docx', 'a.PPTX', 'a.xls', 'a.rtf'].map(shownAs), Array(4).fill('office'))
  assert.equal(shownAs('a.csv'), 'text')
  assert.equal(shownAs('a.exe'), null)
  assert.equal(shownAs('png'), null)
})

test('Markdown becomes a page, with its settings apart and headings that links find', () => {
  assert.deepEqual(['a.MD', 'b.markdown', 'c.txt', 'md'].map(isMarkdown), [true, true, false, false])
  assert.match(htmlOf('# Hi\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n- [x] done'), /<h1>Hi<\/h1>[^]*<table>[^]*<td>2<\/td>[^]*type="checkbox"/)
  assert.match(htmlOf('---\r\ntitle: x\r\n---\r\n# Hi'), /^<pre><code>title: x\s*<\/code><\/pre>\s*<h1>Hi/)
  // Lines are lines where they are not at the start.
  assert.match(htmlOf('a\n\n---\n\nb'), /<p>a<\/p>\s*<hr>\s*<p>b/)
  const taken = new Map()
  assert.deepEqual(['Run the app!', 'Run the app', 'C++ & Žluť', 'snake_case-x'].map((heading) => slug(heading, taken)), ['run-the-app', 'run-the-app-1', 'c--žluť', 'snake_case-x'])
})

test('text is read in the way it was written', () => {
  const bytes = (...b) => new Uint8Array(b)
  assert.equal(textOf(new TextEncoder().encode('žluťoučký')), 'žluťoučký')
  assert.equal(textOf(bytes(0xff, 0xfe, 0x68, 0, 0x69, 0)), 'hi')
  assert.equal(textOf(bytes(0x63, 0x61, 0x66, 0xe9)), 'café')
  assert.equal(textOf(bytes(0x4d, 0x5a, 0, 1)), null)
  // Cut in the middle of a letter.
  assert.equal(textOf(bytes(0x61, 0xc5), false), 'a')
  assert.equal(textOf(bytes()), '')
})

test('a page keeps to its own folder', () => {
  const folder = folderAddress('http://asset.localhost/', "C:\\my files\\it's\\a.html")
  assert.equal(folder, 'http://asset.localhost/C%3A/my%20files/it%27s/')
  const page = harmless('<!-- hi --><!DOCTYPE html><p>x</p>', folder)
  assert.match(page, /^<!-- hi --><!DOCTYPE html><meta http-equiv="Content-Security-Policy" content="default-src 'none';/)
  assert.ok(page.endsWith('<p>x</p>') && page.indexOf('<base') < page.indexOf('<p>'))
  assert.match(harmless('<img src=a.png>', folder), /^<meta/)
})

test('a picture is made to fit, but only a drawing is blown up', () => {
  assert.deepEqual(fitted({ width: 400, height: 400 }, frame, false), { width: 100, height: 100 })
  assert.deepEqual(fitted({ width: 10, height: 10 }, frame, false), { width: 10, height: 10 })
  assert.deepEqual(fitted({ width: 10, height: 10 }, frame, true), { width: 100, height: 100 })
})

test('zooming keeps the point under the pointer and stops at the ends', () => {
  const look = zoomedAt({ zoom: 2, x: 10, y: -4 }, 1.5, 30, 20)
  // The same spot of the picture, before and after.
  assert.equal((30 - 10) / 2, (30 - look.x) / look.zoom)
  assert.equal((20 + 4) / 2, (20 - look.y) / look.zoom)
  assert.equal(zoomedAt(WHOLE, 1e6, 0, 0).zoom, MOST)
  assert.equal(zoomedAt(WHOLE, 0.1, 0, 0).zoom, 1)
})

test('a picture cannot be dragged out of sight', () => {
  const fit = { width: 100, height: 100 }
  assert.deepEqual(held({ zoom: 1, x: 50, y: 50 }, fit, frame), { zoom: 1, x: 0, y: 0 })
  assert.deepEqual(held({ zoom: 4, x: 500, y: -500 }, fit, frame), { zoom: 4, x: 100, y: -150 })
})
