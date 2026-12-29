// How fast the internet is, measured with the servers Cloudflare keeps for this (the ones behind speed.cloudflare.com).

export interface Speed {
  /** Milliseconds there and back. */
  ping: number
  /** Megabits each second. */
  down: number
  up: number
}

const SERVER = 'https://speed.cloudflare.com'
const STREAMS = 4
const DOWN_SIZE = 25_000_000
const MOST_UP_SIZE = 8_000_000

/** When each direction ends, whichever comes first. */
export const LIMITS = { seconds: 5, down: 250_000_000, up: 100_000_000 }

/** The rate so far, in megabits each second. A connection takes a second to get up to speed, which is left out. */
export function meter(now: () => number) {
  const start = now()
  let bytes = 0
  let from: { at: number; bytes: number } | null = null
  return (more: number) => {
    bytes += more
    const at = now() - start
    if (!from && at > 1000) from = { at, bytes }
    const rate = from && at - from.at > 500 ? (bytes - from.bytes) / (at - from.at) : bytes / Math.max(1, at)
    return (rate * 8) / 1000
  }
}

async function ask(path: string, options: RequestInit) {
  const answer = await fetch(SERVER + path, { cache: 'no-store', ...options })
  if (!answer.ok) throw new Error(answer.status === 429 ? 'Too many tests. Try again later.' : `The server answered ${answer.status}.`)
  return answer
}

async function ping(signal: AbortSignal) {
  let best = Infinity
  for (let i = 0; i < 6; i++) {
    const start = performance.now()
    await (await ask('/__down?bytes=0', { signal })).arrayBuffer()
    // The first one also makes the connection.
    if (i) best = Math.min(best, performance.now() - start)
  }
  return best
}

/** Several streams at once until the time or the bytes run out. */
async function flow(way: 'down' | 'up', limits: typeof LIMITS, signal: AbortSignal, tell: (rate: number) => void) {
  const time = new AbortController()
  const timer = setTimeout(() => time.abort(), limits.seconds * 1000)
  const either = AbortSignal.any([signal, time.signal])
  const count = meter(() => performance.now())
  let rate = 0
  let asked = 0
  const add = (bytes: number) => tell((rate = count(bytes)))

  async function stream() {
    let size = way === 'down' ? DOWN_SIZE : 100_000
    while (asked < limits[way]) {
      asked += size
      if (way === 'down') {
        const reader = (await ask(`/__down?bytes=${size}`, { signal: either })).body!.getReader()
        for (let part = await reader.read(); !part.done; part = await reader.read()) add(part.value.length)
      } else {
        const start = performance.now()
        await (await ask('/__up', { method: 'POST', body: new Blob([new Uint8Array(size)]), signal: either })).arrayBuffer()
        add(size)
        if (performance.now() - start < 400) size = Math.min(MOST_UP_SIZE, size * 2)
      }
    }
  }

  try {
    await Promise.all(Array.from({ length: STREAMS }, stream))
  } catch (e) {
    if (signal.aborted || !time.signal.aborted) throw e
  } finally {
    clearTimeout(timer)
    time.abort()
  }
  if (!rate) throw new Error('Nothing came through.')
  return rate
}

/** Tells the numbers as they come. Rejects if it is called off through `signal`. */
export async function testSpeed(signal: AbortSignal, tell: (so: Partial<Speed>) => void, limits = LIMITS): Promise<Speed> {
  const result: Partial<Speed> = {}
  const set = (key: keyof Speed) => (value: number) => tell(Object.assign(result, { [key]: value }))
  set('ping')(await ping(signal))
  set('down')(await flow('down', limits, signal, set('down')))
  set('up')(await flow('up', limits, signal, set('up')))
  return result as Speed
}
