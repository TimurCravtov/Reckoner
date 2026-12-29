<script lang="ts">
  import { cubicOut } from 'svelte/easing'
  import { Tween } from 'svelte/motion'
  import { settings } from '../settings/settings.svelte'
  import { time } from '../ui/motion'
  import { LIMITS, testSpeed, type Speed } from './speed'

  let running = $state<AbortController | null>(null)
  let so = $state.raw<Partial<Speed>>({})
  let error = $state('')
  /** A test has just ended well. */
  let fresh = $state(false)

  const shown = $derived(running ? so : (settings.speed ?? {}))
  const doing = $derived(so.up !== undefined ? 'up' : so.down !== undefined ? 'down' : 'ping')
  const number = (value: number) => (value < 10 ? value.toFixed(1) : String(Math.round(value)))
  /** What is shown runs after what is measured, and does not jump. */
  const counted = { ping: new Tween(0), down: new Tween(0), up: new Tween(0) }
  $effect(() => {
    for (const key of ['ping', 'down', 'up'] as const) void counted[key].set(shown[key] ?? 0, { duration: time(350), easing: cubicOut })
  })
  /** How far the bar goes: each ten times as fast is a third more, up to a gigabit. */
  const reach = $derived(running && doing !== 'ping' ? Math.min(1, Math.log10(1 + counted[doing].current) / 3) : 0)

  async function start() {
    const mine = (running = new AbortController())
    so = {}
    error = ''
    fresh = false
    try {
      const found = await testSpeed(mine.signal, (now) => (so = { ...now }))
      settings.speed = { ...found, at: Date.now() }
      fresh = true
    } catch (e) {
      if (!mine.signal.aborted) error = e instanceof TypeError ? 'No connection.' : e instanceof Error ? e.message : String(e)
    }
    running = null
  }

  // Gone from the page, it goes on for nobody.
  $effect(() => () => running?.abort())
</script>

{#snippet value(key: keyof Speed, label: string, unit: string)}
  <span class={['value', { now: running && doing === key }]}><small>{label}</small><b>{shown[key] === undefined ? '–' : number(counted[key].current)}</b><small>{unit}</small></span>
{/snippet}

<div class="speed">
  <header>
    <span class="label">Speed test</span>
    <button
      title={running ? undefined : `Takes about ${LIMITS.seconds * 2} seconds with Cloudflare's servers, and up to ${(LIMITS.down + LIMITS.up) / 1e6} MB of data`}
      onclick={() => (running ? running.abort() : start())}>{running ? 'Stop' : settings.speed ? 'Again' : 'Start'}</button>
  </header>
  <div class={['values', { fresh }]}>
    {@render value('down', 'Download', 'Mbps')}
    {@render value('up', 'Upload', 'Mbps')}
    {@render value('ping', 'Ping', 'ms')}
  </div>
  <div class={['bar', { on: running, waits: running && doing === 'ping' }]}><i style:scale="{reach} 1"></i></div>
  <p role="status">{error || (running ? { ping: 'Connecting…', down: 'Downloading…', up: 'Uploading…' }[doing] : settings.speed ? new Date(settings.speed.at).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' }) : '')}</p>
</div>

<style>
  .speed {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 8px 14px 10px;
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .label,
  small,
  p {
    color: var(--muted);
  }
  button {
    height: 24px;
    border-color: var(--line);
  }
  .values {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 0;
  }
  .value {
    display: grid;
    justify-items: start;
    min-width: 0;
  }
  small {
    font-size: 11px;
  }
  b {
    font-size: clamp(17px, 9cqw, 40px);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    line-height: 1.2;
  }
  .value b {
    transition: color 200ms ease;
  }
  .now b {
    color: var(--accent);
  }
  .fresh .value {
    animation: done 520ms cubic-bezier(0.3, 1.5, 0.45, 1);
  }
  .fresh .value:nth-child(2) {
    animation-delay: 80ms;
  }
  .fresh .value:nth-child(3) {
    animation-delay: 160ms;
  }
  @keyframes done {
    40% {
      scale: 1.14;
    }
  }
  .bar {
    position: relative;
    flex: none;
    height: 3px;
    margin: 4px 0 5px;
    overflow: hidden;
    border-radius: 2px;
    background: var(--line);
    opacity: 0;
    transition: opacity 240ms ease;
  }
  .bar.on {
    opacity: 1;
  }
  .bar i {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
    transform-origin: left;
  }
  .waits i {
    width: 35%;
    scale: 1 1 !important;
    animation: wait 1s ease-in-out infinite;
  }
  @keyframes wait {
    from {
      translate: -100% 0;
    }
    to {
      translate: 290% 0;
    }
  }
  p {
    height: 15px;
    margin: 0;
    overflow: hidden;
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* One row high: the numbers alone, with the button. */
  @container (max-height: 100px) {
    .speed {
      flex-direction: row-reverse;
      align-items: center;
      gap: 10px;
      padding: 4px 12px;
    }
    .label,
    .bar,
    p {
      display: none;
    }
    b {
      font-size: 17px;
    }
  }
</style>
