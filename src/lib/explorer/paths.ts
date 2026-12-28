// Paths as the system gives them: "C:\a\b" on Windows, "/a/b" elsewhere.

export interface Crumb {
  name: string
  path: string
}

/** Every folder on the way to `path`, the top one first. */
export function crumbs(path: string): Crumb[] {
  const windows = /^[A-Za-z]:/.test(path) || path.startsWith('\\\\')
  const sep = windows ? '\\' : '/'
  const parts = path.split(windows ? /[\\/]+/ : /\/+/).filter(Boolean)
  if (!windows) {
    const rest = parts.map((name, i) => ({ name, path: '/' + parts.slice(0, i + 1).join('/') }))
    return [{ name: '/', path: '/' }, ...rest]
  }
  // A network share starts at \\server\share: the server alone is not a folder.
  const share = path.startsWith('\\\\')
  const top = share ? '\\\\' + parts.slice(0, 2).join(sep) : parts[0] + sep
  const skip = share ? 2 : 1
  const rest = parts.slice(skip).map((name, i) => ({
    name,
    path: top.replace(/\\$/, '') + sep + parts.slice(skip, skip + i + 1).join(sep),
  }))
  return [{ name: share ? top : parts[0]!, path: top }, ...rest]
}

/** The folder that holds `path`, or null at the top. */
export function parent(path: string): string | null {
  return crumbs(path).at(-2)?.path ?? null
}
