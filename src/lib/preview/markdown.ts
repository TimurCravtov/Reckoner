import { marked } from 'marked'

/** Markdown as HTML, with all that a file may have put in it: only for a frame that runs no scripts. */
export function htmlOf(markdown: string): string {
  // Many files begin with a few settings, which are no part of the text.
  const text = markdown.replace(/^\uFEFF?---\r?\n([^]*?)\r?\n---[ \t]*(?:\r?\n|$)/, (_, settings: string) => `~~~~~~\n${settings}\n~~~~~~\n\n`)
  return marked.parse(text, { async: false, gfm: true })
}

/** What links to a heading call it, as on GitHub. `taken` counts the names there are already. */
export function slug(heading: string, taken: Map<string, number>): string {
  const name = heading.trim().toLowerCase().replace(/[^\p{L}\p{M}\p{N}\p{Pc}\- ]/gu, '').replaceAll(' ', '-')
  const count = taken.get(name) ?? 0
  taken.set(name, count + 1)
  return count ? `${name}-${count}` : name
}
