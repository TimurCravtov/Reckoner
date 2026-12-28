const UNITS = ['B', 'KB', 'MB', 'GB', 'TB']

/** A size in the unit that reads best. */
export function size(bytes: number): string {
  let value = bytes
  let unit = 0
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024
    unit++
  }
  return `${unit === 0 || value >= 100 ? Math.round(value) : value.toFixed(1)} ${UNITS[unit]}`
}

/** The Size column: always kilobytes, rounded up, so that sizes can be compared at a glance. */
export function kilobytes(bytes: number): string {
  return `${Math.ceil(bytes / 1024).toLocaleString()} KB`
}

export function date(ms: number | null): string {
  if (ms === null) return ''
  return new Date(ms).toLocaleString(undefined, { year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit' })
}

export type Category = 'text' | 'code' | 'image' | 'audio' | 'video' | 'archive' | 'pdf' | 'app' | 'other'

const TYPES: [Category, string, string[]][] = [
  ['text', 'Text Document', ['txt', 'log']],
  ['text', 'Markdown Document', ['md']],
  ['text', 'Word Document', ['doc', 'docx']],
  ['code', 'Source Code', ['js', 'ts', 'rs', 'py', 'java', 'kt', 'c', 'h', 'cpp', 'go', 'cs', 'sh', 'ps1', 'svelte', 'html', 'css']],
  ['code', 'Data File', ['json', 'xml', 'yml', 'yaml', 'toml', 'csv']],
  ['image', 'Image', ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'bmp', 'ico']],
  ['audio', 'Audio', ['mp3', 'wav', 'flac', 'ogg', 'm4a']],
  ['video', 'Video', ['mp4', 'mkv', 'mov', 'avi', 'webm']],
  ['archive', 'Compressed Folder', ['zip', 'rar', '7z', 'tar', 'gz']],
  ['pdf', 'PDF Document', ['pdf']],
  ['app', 'Application', ['exe']],
  ['app', 'Installer', ['msi']],
]

/** What comes after the last dot. A name that only starts with one, such as ".env", has no ending. */
export function ending(name: string): string {
  const dot = name.lastIndexOf('.')
  return dot > 0 ? name.slice(dot + 1).toLowerCase() : ''
}

const typeOf = (name: string) => TYPES.find(([, , endings]) => endings.includes(ending(name)))

export function category(name: string): Category {
  return typeOf(name)?.[0] ?? 'other'
}

/** The Type column. */
export function typeName(name: string, isDir: boolean): string {
  if (isDir) return 'File folder'
  const end = ending(name)
  return typeOf(name)?.[1] ?? (end ? `${end.toUpperCase()} File` : 'File')
}
