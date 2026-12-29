import { ending } from '../explorer/format.ts'

export type Shown = 'image' | 'pdf' | 'text' | 'html' | 'video' | 'office'

const KINDS: Record<Exclude<Shown, 'pdf'>, string[]> = {
  image: ['png', 'apng', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'bmp', 'ico', 'svg'],
  html: ['html', 'htm', 'xhtml'],
  // What the web view can play. For others, such as AVI, Windows has no way to show them in a page.
  video: ['mp4', 'm4v', 'webm', 'mov', 'mkv', 'ogv'],
  // What Word, PowerPoint and Excel have previewers for.
  office: 'doc docx docm dot dotx dotm rtf odt ppt pptx pptm pps ppsx ppsm pot potx potm odp xls xlsx xlsm xlsb xlt xltx xltm ods'.split(' '),
  text: (
    'txt log md markdown rst adoc tex srt vtt csv tsv json jsonc json5 jsonl ndjson xml yml yaml toml ini cfg conf config properties env reg inf ' +
    'js mjs cjs jsx ts mts cts tsx svelte vue astro css scss sass less rs py pyw rb php java kt kts scala groovy gradle c h cc cpp cxx hpp hh cs fs vb ' +
    'go swift dart lua pl pm r jl ex exs erl hs clj ml zig nim sql graphql gql proto sh bash zsh fish ps1 psm1 bat cmd mk cmake dockerfile ' +
    'tf hcl nix diff patch lock gitignore gitattributes editorconfig npmrc url desktop'
  ).split(' '),
}

/** Files known by their whole name. */
const NAMED = ['readme', 'license', 'licence', 'copying', 'authors', 'changelog', 'makefile', 'dockerfile', 'jenkinsfile', 'gemfile', 'rakefile', 'procfile']

/** Whether it is text that can also be shown the way it is meant to be read. */
export const isMarkdown = (name: string) => ['md', 'markdown'].includes(ending(name))

/** How a file can be shown, if it can. */
export function shownAs(name: string): Shown | null {
  // One like ".gitignore" is known by what comes after the dot.
  const end = ending(name) || (name.startsWith('.') ? name.slice(1).toLowerCase() : '')
  if (end === 'pdf') return 'pdf'
  for (const kind of ['image', 'html', 'video', 'office', 'text'] as const) if (KINDS[kind].includes(end)) return kind
  return NAMED.includes(name.toLowerCase()) ? 'text' : null
}
