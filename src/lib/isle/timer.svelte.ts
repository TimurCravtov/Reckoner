// The timer. It goes on while the island is closed, and there is one, however many tabs show it.

/** In seconds. */
export const timer = $state({ left: 300, running: false })

let end = 0
let last = 300
let ticking = 0
const listeners = new Set<() => void>()

/** Tells when it is over. */
export function onOver(tell: () => void) {
  listeners.add(tell)
  return () => void listeners.delete(tell)
}

function tick() {
  timer.left = Math.max(0, Math.ceil((end - Date.now()) / 1000))
  if (timer.left) return
  stop()
  timer.left = last
  chime()
  for (const tell of listeners) tell()
}

function stop() {
  timer.running = false
  clearInterval(ticking)
}

export function toggleTimer() {
  if (timer.running) return stop()
  end = Date.now() + timer.left * 1000
  timer.running = true
  ticking = window.setInterval(tick, 200)
}

/** Minutes more or fewer, but at least one and at most three hours. */
export function lengthen(minutes: number) {
  const left = Math.min(10_800, Math.max(60, timer.left + minutes * 60))
  if (timer.running) end += (left - timer.left) * 1000
  else last = left
  timer.left = left
}

export function resetTimer() {
  stop()
  timer.left = last
}

/** Three soft notes. */
function chime() {
  try {
    const audio = new AudioContext()
    ;[660, 880, 1100].forEach((pitch, i) => {
      const [note, level] = [audio.createOscillator(), audio.createGain()]
      const at = audio.currentTime + i * 0.22
      note.frequency.value = pitch
      level.gain.setValueAtTime(0, at)
      level.gain.linearRampToValueAtTime(0.18, at + 0.02)
      level.gain.exponentialRampToValueAtTime(0.001, at + 0.6)
      note.connect(level).connect(audio.destination)
      note.start(at)
      note.stop(at + 0.65)
    })
    setTimeout(() => audio.close(), 1500)
  } catch {
    // It still shows that it is over.
  }
}
