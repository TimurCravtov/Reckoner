/** The text in a file, or null if it is something else. */
export function textOf(bytes: Uint8Array, whole = true): string | null {
  if (bytes[0] === 0xff && bytes[1] === 0xfe) return new TextDecoder('utf-16le').decode(bytes)
  if (bytes[0] === 0xfe && bytes[1] === 0xff) return new TextDecoder('utf-16be').decode(bytes)
  if (bytes.includes(0)) return null
  try {
    // A part may end in the middle of a letter, which `stream` lets pass.
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes, { stream: !whole })
  } catch {
    return new TextDecoder('windows-1252').decode(bytes)
  }
}

/**
 * A page that can only be looked at: it may use pictures, styles and fonts from its own folder (at the address `folder`)
 * and nothing from the internet, or a click on a file would tell its maker. The frame it is in keeps it from running scripts.
 */
export function harmless(html: string, folder: string): string {
  const may = `default-src 'none'; img-src ${folder} data:; media-src ${folder} data:; font-src ${folder} data:; style-src 'unsafe-inline' ${folder}`
  const quoted = (text: string) => text.replaceAll('&', '&amp;').replaceAll('"', '&quot;')
  const head = `<meta http-equiv="Content-Security-Policy" content="${quoted(may)}"><base href="${quoted(folder)}" target="_blank">`
  // Without what comes first, a page is drawn in the way of very old ones.
  const type = /^\s*(<!--[^]*?-->\s*)*<!doctype[^>]*>/i.exec(html)?.[0] ?? ''
  return type + head + html.slice(type.length)
}

/** The address of a folder, given what files' addresses start with. Slashes stay, so that links from its pages work. */
export function folderAddress(start: string, path: string): string {
  const parts = path.split(/[\\/]/).slice(0, -1)
  return `${start}${parts.map((part) => encodeURIComponent(part).replaceAll("'", '%27')).join('/')}/`
}
