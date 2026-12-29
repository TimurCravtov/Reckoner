<script lang="ts">
  // The island at the edge of the screen: the time, or the music that plays. A click opens it. Dragged, it is a drop of
  // water that sticks to the side it comes near.
  import { onMount, untrack } from 'svelte'
  import { lookAtDevice, openSettings, setDevice, useOutput, type Control, type Device } from '../backend/device'
  import { openFile } from '../backend/files'
  import { cover as readCover, look, makeRoom, openIsleSettings, openReckoner, readArea, shortcuts, turnIsle, type Area, type Music, type Shortcut } from '../backend/isle'
  import { pick } from '../backend/pick'
  import { runScript } from '../backend/scripts'
  import Icon from '../ui/Icon.svelte'
  import Logo from '../ui/Logo.svelte'
  import AppIcon from './AppIcon.svelte'
  import { changeOwn, onEditing, onShow, style } from './chosen.svelte'
  import Calendar from './Calendar.svelte'
  import Controls from './Controls.svelte'
  import Own from './Own.svelte'
  import { has, type Widget } from './own'
  import Player from './Player.svelte'
  import Scripts from './Scripts.svelte'
  import { DROP, lies, middleAt, openSize, shapeOf, sides, spotAt, touching, windowFor, type Build, type Page, type Size, type Spot } from './shape'
  import { brightnessOf, dimFor, inkOn, partsOf, tabsOf } from './style'
  import { about } from './tabs'
  import { onOver } from './timer.svelte'

  const build = $derived<Build>({ scale: style.size / 100, apps: style.apps, date: style.date })
  /** Which way it goes when it collapses: to its side. */
  const FOLD = { top: 'chevronUp', bottom: 'chevronDown', left: 'chevronLeft', right: 'chevron' } as const
  /** How long the shape takes to settle, a little more than its transition. */
  const SETTLE = 520
  const PAUSE = 30_000

  let music = $state<Music | null>(null)
  /** When it was last playing. */
  let played = $state(0)
  let cover = $state('')
  let open = $state(false)
  const tabs = $derived(tabsOf(style))
  let page = $state<Page>(tabsOf(style)[0]!)
  const own = $derived(style.own.find((tab) => tab.id === page))
  let peeking = $state(false)
  let now = $state(new Date())
  /** Closed, it shows the time again once the music has been paused for a while. */
  const song = $derived(music && style.music && (music.playing || now.getTime() - played < PAUSE) ? music : null)
  let known = $state.raw<{ pinned: Shortcut[]; all: Shortcut[] }>({ pinned: [], all: [] })
  /** The paths of the apps chosen, or null for those of the taskbar. */
  let chosen = $state.raw<string[] | null>(JSON.parse(localStorage.getItem('isle-apps') ?? 'null'))
  /** The paths of the person's own scripts. */
  let scripts = $state.raw<string[]>(JSON.parse(localStorage.getItem('isle-scripts') ?? '[]'))
  let failed = $state('')
  let device = $state.raw<Device | null>(null)
  /** What was asked of the computer and is not done yet. */
  let wishes = $state<Partial<Record<Control, number>>>({})

  /** All that were chosen, also when there is room for fewer now. */
  const lined = $derived.by(() => {
    if (!chosen) return known.pinned
    const all = [...known.pinned, ...known.all]
    return chosen.flatMap((path) => all.find((app) => app.path === path) ?? [])
  })
  const apps = $derived(lined.slice(0, style.apps))
  /** For choosing: those already there first, as one pinned to the taskbar need not be in the start menu. */
  const choices = $derived([...apps, ...known.all.filter((app) => !apps.some((a) => a.path === app.path || a.name === app.name))])

  const time = $derived(now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }))
  /** One above the other, where it is narrow. */
  const [hours, minutes] = $derived(time.split(/\D+/))
  const month = $derived(now.toLocaleDateString([], { month: 'short' }))
  const date = $derived(now.toLocaleDateString([], { weekday: 'short', day: 'numeric', month: 'short' }))
  const day = $derived(now.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long' }))

  let area = $state.raw<Area>({ screen: '', width: 0, height: 0, pointer: [0, 0] })
  let spot = $state.raw<Spot & { screen: string }>({ side: 'top', at: 0.5, screen: '', ...JSON.parse(localStorage.getItem('isle-spot') ?? 'null') })
  /** In hand or on its way to a side, when it is a drop, and then for as long as it splashes. */
  let phase = $state<'stuck' | 'held' | 'flying' | 'splashing' | 'gone'>('stuck')
  const loose = $derived(phase === 'held' || phase === 'flying' || phase === 'gone')
  /** The middle of the drop. */
  let drop = $state({ x: 0, y: 0 })
  let speed = $state({ x: 0, y: 0 })
  /** Between two screens: the window is not there yet. */
  let crossing = $state(false)
  /** Held over the cross. */
  let doomed = $state(false)

  let innerWidth = $state(0)
  let innerHeight = $state(0)
  /** Whether the window has all of the screen it belongs on. It does, but for when it goes to another. */
  const full = $derived(area.width > 0 && innerWidth >= area.width - 2 && innerHeight >= area.height - 2)

  const wanted = $derived(loose ? { width: DROP, height: DROP } : shapeOf({ open, peeking, music: !!song }, spot.side, build))
  let shape = $state.raw<Size>({ width: 0, height: 0 })
  /** As `shape`, but nothing runs again when it changes. */
  let shapeNow: Size = { width: 0, height: 0 }

  // Only a part of the window is really there. It grows before the shape does and shrinks after it, so that the shape is
  // never cut off.
  $effect(() => {
    const next = wanted
    if (!area.width) return
    const become = () => (shape = shapeNow = next)
    if (phase !== 'stuck') {
      makeRoom(area.screen, { x: 0, y: 0, width: area.width, height: area.height })
      become()
      return
    }
    const most = { width: Math.max(next.width, shapeNow.width), height: Math.max(next.height, shapeNow.height) }
    let gone = false
    makeRoom(area.screen, windowFor(spot, most, area, build)).then(() => requestAnimationFrame(() => gone || become()))
    const timer = setTimeout(() => makeRoom(area.screen, windowFor(spot, next, area, build)), SETTLE)
    return () => {
      gone = true
      clearTimeout(timer)
    }
  })

  /** Where it is in the window: against its side, or anywhere while it is a drop. */
  const place = $derived.by(() => {
    if (loose) return `left: ${drop.x}px; top: ${drop.y}px; translate: -50% -50%`
    const { x, y } = touching(spot, area, build)
    if (lies(spot.side)) return `left: ${x}px; ${spot.side}: 0; translate: -50% 0`
    return `top: ${y}px; ${spot.side}: 0; translate: 0 -50%`
  })

  /** Water stretches the way it goes, and gets thinner for it. */
  const stretch = $derived.by(() => {
    const fast = Math.hypot(speed.x, speed.y)
    if (!loose || fast < 40) return ''
    const by = Math.min(0.45, fast / 4200)
    return `rotate(${Math.atan2(speed.y, speed.x)}rad) scale(${1 + by}, ${1 - by * 0.62})`
  })

  /** From here on, a side reaches out for the drop. */
  const PULL = 110
  const near = $derived.by(() => {
    if (!loose || !full || doomed) return null
    const [side, far] = sides(drop.x, drop.y, area)[0]!
    const gap = far - DROP / 2
    return gap < PULL ? { side, gap: Math.max(0, gap), swell: 1 - Math.max(0, gap) / PULL } : null
  })

  const still = () => document.documentElement.classList.contains('still')
  /** The cross at the bottom that removes it. */
  const cross = $derived({ x: area.width / 2, y: area.height - 130 })
  let splash = $state(0)
  /** Without it, it just lands and goes. */
  const splashes = $derived(style.splash)
  /** Droplets: how far along the side, how far off it, how big. */
  const DROPLETS = [[-172, 30, 6], [-122, 62, 9], [-70, 96, 7], [-24, 64, 6], [32, 84, 6], [80, 108, 8], [128, 54, 9], [178, 28, 6]]

  // Anywhere on it, buttons too: only once the pointer moves is it no click.
  function press(down: PointerEvent) {
    if (down.button !== 0 || phase !== 'stuck' || (down.target as Element).closest('input')) return
    const from = down.currentTarget as HTMLElement
    const on = (e: PointerEvent) => ({ x: e.clientX, y: e.clientY })
    let pointer = on(down)
    let frame = 0
    let last = 0

    let asked = 0
    /** Let go while it was between two screens. */
    let letGo: PointerEvent | null = null
    const frames = async (count: number) => {
      while (count--) await new Promise((done) => requestAnimationFrame(done))
    }
    /** The pointer has left the area: for the taskbar, or for another screen? */
    const follow = async () => {
      const found = await readArea(null).catch(() => null)
      if (!found || found.screen === area.screen || phase !== 'held' || crossing) return
      // The window takes its last picture along, so there must be nothing on it when it goes.
      crossing = true
      await frames(3)
      await makeRoom(found.screen, { x: 0, y: 0, width: found.width, height: found.height }).catch(() => {})
      area = found
      for (let tries = 0; tries < 30 && !full; tries++) await frames(1)
      await frames(2)
      // Here it comes out, under the pointer, as fast as it went in.
      const [x, y] = (await readArea(found.screen).catch(() => null))?.pointer ?? found.pointer
      pointer = { x, y }
      drop = { x, y }
      crossing = false
      if (letGo) release(letGo)
    }

    const land = (at: Spot) => {
      spot = { ...at, screen: area.screen }
      localStorage.setItem('isle-spot', JSON.stringify(spot))
      speed = { x: 0, y: 0 }
      phase = 'splashing'
      splash++
      setTimeout(() => (phase = 'stuck'), still() ? 0 : splashes ? 900 : SETTLE)
    }
    const vanish = () => {
      phase = 'gone'
      splash++
      setTimeout(() => turnIsle(false), still() ? 0 : 420)
    }

    let goal: Spot | null = null
    const look = (now: number) => {
      const passed = Math.min(0.032, (now - last) / 1000)
      last = now
      frame = requestAnimationFrame(look)
      if (!full || !passed || crossing) return
      const outside = pointer.x < 0 || pointer.y < 0 || pointer.x >= area.width - 1 || pointer.y >= area.height - 1
      if (outside && phase === 'held' && now - asked > 60) {
        asked = now
        follow()
      }
      doomed = phase === 'held' && Math.hypot(pointer.x - cross.x, pointer.y - cross.y) < 78
      const to = goal ? touching(goal, area, build) : doomed ? cross : pointer
      if (still()) drop = { ...to }
      else {
        // A spring: stiff in the hand, softer and swinging a little on its way to a side.
        const [pull, drag] = goal ? [260, 22] : [620, 38]
        speed = {
          x: speed.x + ((to.x - drop.x) * pull - speed.x * drag) * passed,
          y: speed.y + ((to.y - drop.y) * pull - speed.y * drag) * passed,
        }
        drop = { x: drop.x + speed.x * passed, y: drop.y + speed.y * passed }
      }
      if (!goal) return
      const [away, reached] = lies(goal.side) ? [Math.abs(drop.y - to.y), Math.abs(drop.x - to.x)] : [Math.abs(drop.x - to.x), Math.abs(drop.y - to.y)]
      if (away < 3 && reached < 24) {
        cancelAnimationFrame(frame)
        land(goal)
      }
    }

    /** Sent to the middle of a side, and the buttons may still be down. */
    let sent = false
    /** A right click on the way: to the middle of the nearest side. */
    const centre = () => {
      sent = true
      doomed = false
      goal = middleAt(pointer.x, pointer.y, area)
      phase = 'flying'
      // Letting go of the buttons is no click, and does not ask for the settings.
      const swallow = (e: Event) => (e.preventDefault(), e.stopPropagation())
      const end = () => {
        for (const event of ['click', 'contextmenu']) removeEventListener(event, swallow, true)
      }
      for (const event of ['click', 'contextmenu']) addEventListener(event, swallow, true)
      addEventListener('pointerup', () => setTimeout(end, 100), { once: true })
      addEventListener('pointerdown', end, { capture: true, once: true })
    }

    const move = (e: PointerEvent) => {
      if (sent) return
      if (!crossing) pointer = on(e)
      // Another button pressed while one is down comes as a move.
      if (phase === 'held' && !crossing && e.buttons & 2) return centre()
      if (phase !== 'stuck' || Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) < 6) return
      from.setPointerCapture(down.pointerId)
      clearTimeout(leaving)
      open = peeking = false
      page = tabs[0]!
      drop = touching(spot, area, build)
      speed = { x: 0, y: 0 }
      phase = 'held'
      last = performance.now()
      frame = requestAnimationFrame(look)
    }
    const release = (e: PointerEvent) => {
      if (doomed && e.type === 'pointerup') {
        cancelAnimationFrame(frame)
        return vanish()
      }
      doomed = false
      // Thrown, it goes on a little.
      goal = spotAt(drop.x + speed.x * 0.12, drop.y + speed.y * 0.12, area, build)
      phase = 'flying'
    }
    const up = (e: PointerEvent) => {
      for (const [event, listener] of listeners) removeEventListener(event, listener as EventListener)
      if (phase !== 'held') return
      if (crossing) letGo = e
      else release(e)
      // Letting go is no click.
      const swallow = (click: Event) => click.stopPropagation()
      addEventListener('click', swallow, true)
      setTimeout(() => removeEventListener('click', swallow, true))
    }
    const listeners: [string, (e: never) => void][] = [['pointermove', move], ['pointerup', up], ['pointercancel', up]]
    for (const [event, listener] of listeners) addEventListener(event, listener as EventListener)
  }

  let track = ''
  let peek = 0

  async function readTheCover(of: string) {
    const bytes = await readCover().catch(() => null)
    if (of !== track) return
    URL.revokeObjectURL(cover)
    cover = bytes?.byteLength ? URL.createObjectURL(new Blob([bytes])) : ''
  }

  async function update() {
    now = new Date()
    // The screen may have been turned, changed or scaled.
    const free = phase === 'stuck' ? await readArea(spot.screen).catch(() => null) : null
    const changed = free && (free.screen !== area.screen || free.width !== area.width || free.height !== area.height)
    if (changed && phase === 'stuck') area = free
    const found = await look().catch(() => null)
    const next = found?.title ? found : null
    const id = next ? `${next.title}\n${next.artist}` : ''
    if (id !== track) {
      const first = !track
      track = id
      if (next) {
        readTheCover(id)
        // Many apps have the picture a little later than the name.
        setTimeout(() => id === track && readTheCover(id), 1500)
        if (!first && next.playing && style.songs) {
          peeking = true
          clearTimeout(peek)
          peek = window.setTimeout(() => (peeking = false), 3000)
        }
      } else cover = ''
    }
    music = next
    if (next?.playing) played = Date.now()
    if (open && onDevice) await readDevice()
  }

  async function readDevice() {
    device = await lookAtDevice().catch(() => device)
  }

  /** Where the list of apps was opened from. */
  let back = $state<Page>('home')

  function turn(to: Page) {
    if (to === 'apps') back = page
    page = to
    failed = ''
  }

  const OF_DEVICE: Widget[] = ['volume', 'brightness', 'wifi', 'bluetooth', 'microphone', 'battery']
  const onDevice = $derived(page === 'controls' || page === 'outputs' || !!own?.widgets.some(({ widget }) => OF_DEVICE.includes(widget)))
  $effect(() => {
    if (open && onDevice) untrack(readDevice)
  })
  const battery = $derived(device?.battery == null ? '' : `Battery ${device.battery}%${device.charging ? ', plugged in' : ''}`)

  const busy = new Set<Control>()
  /** A slider asks faster than Windows answers, so only the last of what it asked meanwhile is sent. */
  async function set(what: Control, to: number) {
    failed = ''
    wishes[what] = to
    if (busy.has(what)) return
    busy.add(what)
    try {
      let sent
      do {
        sent = wishes[what]!
        await setDevice(what, sent)
      } while (wishes[what] !== sent)
    } catch (e) {
      failed = String(e)
    }
    busy.delete(what)
    await readDevice()
    if (!busy.has(what)) delete wishes[what]
  }

  /** Does something that Windows may refuse. */
  async function attempt(action: Promise<void>, after: () => void) {
    failed = ''
    try {
      await action
      after()
    } catch (e) {
      failed = String(e)
    }
  }

  onMount(() => {
    let timer = 0
    let gone = false
    const again = async () => {
      await update()
      if (!gone) timer = window.setTimeout(again, open || music?.playing ? 1000 : 2000)
    }
    again()
    shortcuts().then((found) => (known = found), () => {})
    // Animations are turned off in Reckoner's own window.
    const motion = () => {
      const settings = JSON.parse(localStorage.getItem('settings') ?? '{}')
      document.documentElement.classList.toggle('still', settings.animations === false)
    }
    motion()
    addEventListener('storage', motion)
    return () => {
      gone = true
      clearTimeout(timer)
      removeEventListener('storage', motion)
    }
  })

  /** Opens for a while, to show something that was done elsewhere. */
  function present(what: Page, long: number) {
    open = true
    page = what
    clearTimeout(leaving)
    if (!editing) leaving = window.setTimeout(shut, long)
  }

  /** Of the cover. */
  let brightness = $state(1)
  // Behind dark text, a bright cover is just right.
  const dim = $derived(inkOn(style.background) === '#ffffff' ? dimFor(brightness, style.darken) : 1)

  function measure(image: HTMLImageElement) {
    const side = 16
    const small = new OffscreenCanvas(side, side).getContext('2d')
    if (!small) return
    small.drawImage(image, 0, 0, side, side)
    brightness = brightnessOf(small.getImageData(0, 0, side, side).data)
  }

  /** The window with its settings is open, and so is the island, to show what they do. */
  let editing = $state(false)
  /** But for a moment it closes, when something was changed that can only be seen then. */
  let glimpse = $state(false)
  let glimpsed = 0

  onMount(() =>
    onEditing((on) => {
      editing = on
      if (!on) shut()
    }),
  )

  $effect(() => {
    void [style.date, style.music]
    if (!untrack(() => editing)) return
    glimpse = true
    clearTimeout(glimpsed)
    glimpsed = window.setTimeout(() => (glimpse = false), 2500)
  })

  $effect(() => {
    // Collapsed by hand, it opens again with the next change.
    void Object.values(style)
    if (!editing || phase !== 'stuck') return
    clearTimeout(leaving)
    open = !glimpse
    if (glimpse) page = untrack(() => tabs[0]!)
  })

  let before = tabsOf(style)
  $effect(() => {
    const added = tabs.find((tab) => !before.includes(tab))
    before = tabs
    untrack(() => {
      if (added && editing) turn(added)
      else if (page !== 'apps' && page !== 'outputs' && !tabs.includes(page)) turn(tabs[0]!)
    })
  })

  // The tab that is being made or changed.
  onMount(() => onShow((tab) => editing && tabs.includes(tab) && turn(tab)))

  onMount(() =>
    onOver(() => {
      const shown = style.own.find((tab) => has(tab.widgets, 'timer') && tabs.includes(tab.id))
      if (shown && phase === 'stuck') present(shown.id, 5000)
    }),
  )

  function settle() {
    openIsleSettings()
    if (!editing) present(open ? page : tabs[0]!, 3000)
  }

  let leaving = 0
  const stay = () => clearTimeout(leaving)
  function leave() {
    clearTimeout(leaving)
    if (open && !editing) leaving = window.setTimeout(shut, page === 'apps' || page === 'outputs' ? 1500 : 600)
  }
  function shut() {
    open = false
    page = tabs[0]!
    failed = ''
  }

  async function start(app: Shortcut) {
    failed = ''
    try {
      await openFile(app.path)
      shut()
    } catch {
      failed = `${app.name} does not open.`
    }
  }

  function keepScripts(paths: string[]) {
    scripts = paths
    localStorage.setItem('isle-scripts', JSON.stringify(paths))
  }

  let picking = false
  /** It is out of the way while files are chosen, and then shows what came of it. */
  async function addScripts() {
    if (picking) return
    picking = true
    shut()
    let problem = ''
    const found = await pick('scripts').catch((e) => ((problem = String(e)), []))
    picking = false
    keepScripts([...new Set([...scripts, ...found])])
    if ((!found.length && !problem) || phase !== 'stuck') return
    present('scripts', 4000)
    failed = problem
  }

  function choose(app: Shortcut) {
    const paths = lined.map((a) => a.path)
    if (apps.some((a) => a.path === app.path)) chosen = paths.filter((path) => path !== app.path)
    else if (apps.length < style.apps) chosen = [...paths, app.path]
    localStorage.setItem('isle-apps', JSON.stringify(chosen))
  }
</script>

{#snippet line()}
  <div class="apps">
    <button title="Reckoner" aria-label="Reckoner" onclick={() => (openReckoner(), shut())}><span class="logo"><Logo /></span></button>
    {#each apps as app (app.path)}
      <button title={app.name} aria-label={app.name} onclick={() => start(app)}><AppIcon path={app.path} size={24} /></button>
    {/each}
    <button class="more" title="Choose apps" aria-label="Choose apps" onclick={() => turn('apps')}>+</button>
  </div>
{/snippet}

{#snippet collapse()}
  <button class="pill fold" title="Collapse" aria-label="Collapse" onclick={shut}><Icon name={FOLD[spot.side]} size={14} /></button>
{/snippet}

{#snippet bars()}
  <span class={['bars', { playing: music?.playing }]}><i></i><i></i><i></i><i></i></span>
{/snippet}

<svelte:window bind:innerWidth bind:innerHeight />

<!-- What makes it water: everything is blurred and then cut off sharply, so that what comes close runs together. It gets its colour here. -->
<svg class="filters" aria-hidden="true">
  <filter id="water" color-interpolation-filters="sRGB">
    <feGaussianBlur stdDeviation="6" />
    <feColorMatrix values="{partsOf(style.background).map((part) => `0 0 0 0 ${part}`).join('  ')}  0 0 0 24 -11" />
  </filter>
</svg>

{#if phase === 'held' && full && !crossing}
  <div class={['cross', { doomed }]} style:left="{cross.x}px" style:top="{cross.y}px"><svg viewBox="0 0 24 24"><path d="M7 7l10 10M17 7L7 17" /></svg></div>
{/if}

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events (the window never has the keyboard) -->
<div
  class={['isle', spot.side, phase, { open, peeking, loose, doomed, crossing: crossing || !full, tall: !lies(spot.side) && !open && !peeking }]}
  style="{place}; width: {shape.width}px; height: {shape.height}px"
  style:--tint={style.accent}
  style:--on-tint={inkOn(style.accent)}
  style:--back={style.background}
  style:--ink={inkOn(style.background)}
  style:--cover={style.cover / 100}
  style:--clear={style.transparency / 100}
  style:--scale={build.scale}
  onpointerdown={press}
  onpointerenter={stay}
  onpointerleave={leave}
  onclick={(e) => (e.target as Element).closest('button') || open || ((open = true), readDevice()) /* a button may just have closed it */}
  oncontextmenu={(e) => (e.preventDefault(), phase === 'stuck' && settle())}
  ondragstart={(e) => e.preventDefault() /* the browser would drag a picture out of it */}
>
  <div class="water">
    {#key splash}
      <i class={['body', { splat: splashes && phase === 'splashing' }]} style:transform={stretch}></i>
      {#if splashes && (phase === 'splashing' || phase === 'gone')}
        {#each DROPLETS as [run, rise, big], i (i)}<i class="droplet" style="--run: {run}px; --rise: {rise}px; --big: {big}px"></i>{/each}
      {/if}
    {/key}
    {#if !loose}<i class={['edge', spot.side]}></i><i class={['foot', spot.side]}></i>{/if}
    {#if near}<i class={['edge', near.side]} style:--gap="{near.gap}px"></i><i class={['swell', near.side]} style:--gap="{near.gap}px" style:--swell={near.swell}></i>{/if}
  </div>
  <div class={['inside', { splat: splashes && phase === 'splashing' }]}>
  {#if cover}<img class="glow" src={cover} alt="" style:--dim={dim} onload={(e) => measure(e.currentTarget as HTMLImageElement)} />{/if}

  <div class="closed" aria-hidden={open}>
    {#if loose}
      {#if cover}<img class="cover" src={cover} alt="" />{:else}<span class="logo"><Logo /></span>{/if}
    {:else if song}
      {#if cover}<img class="cover" src={cover} alt="" />{:else}<span class="logo"><Logo /></span>{/if}
      <span class="title"><b>{song.title}</b>{#if peeking}<small>{song.artist}</small>{/if}</span>
      {@render bars()}
    {:else}
      <span class="logo"><Logo /></span>
      <span class="clock">
        {#if lies(spot.side)}<b>{time}</b>{#if style.date}<span>{date}</span>{/if}{:else}<b>{hours}<br />{minutes}</b>{#if style.date}<span>{now.getDate()}<br />{month}</span>{/if}{/if}
      </span>
    {/if}
  </div>

  <div class="opened" inert={!open} style:width="{openSize(build).width}px">
    {#if page === 'apps'}
      <header>
        <strong>Apps on the island</strong>
        <span>{apps.length} of {style.apps}</span>
        <button class="pill" onclick={() => turn(back)}>Done</button>
        {@render collapse()}
      </header>
      <div class="choices">
        {#each choices as app (app.path)}
          {const there = $derived(apps.some((a) => a.path === app.path))}
          <button class={{ there }} disabled={!there && apps.length >= style.apps} onclick={() => choose(app)}>
            <AppIcon path={app.path} size={18} />
            <span>{app.name}</span>
            <i>{there ? '✓' : '+'}</i>
          </button>
        {/each}
      </div>
    {:else if page === 'outputs'}
      <header>
        <strong>Play sound on</strong>
        <span role="status">{failed}</span>
        <button class="pill" onclick={() => turn('controls')}>Back</button>
        {@render collapse()}
      </header>
      <div class="choices">
        {#each device?.outputs ?? [] as output (output.id)}
          <button class={{ there: output.current }} onclick={() => attempt(useOutput(output.id), () => turn('controls'))}>
            <span>{output.name}</span>
            <i>{output.current ? '✓' : ''}</i>
          </button>
        {/each}
      </div>
    {:else}
      {#if page === 'controls'}
        {#if device}<Controls {device} {wishes} onset={set} onoutputs={() => turn('outputs')} onsettings={(what) => attempt(openSettings(what), shut)} />{/if}
      {:else if page === 'calendar'}
        <Calendar {now} {open} />
      {:else if own}
        <Own
          tab={own}
          {now}
          {open}
          {music}
          {cover}
          {device}
          {wishes}
          {scripts}
          apps={line}
          onset={set}
          onmusic={(now) => (music &&= { ...music, ...now })}
          onasked={() => setTimeout(update, 250)}
          onrun={(path) => attempt(runScript(path), shut)}
          onscripts={keepScripts}
          onadd={addScripts}
          onsettings={settle}
          onwidgets={(widgets) => changeOwn(own.id, { widgets })}
        />
      {:else if page === 'scripts'}
        <Scripts paths={scripts} onrun={(path) => attempt(runScript(path), shut)} onremove={(path) => keepScripts(scripts.filter((p) => p !== path))} onadd={addScripts} />
      {:else}
        {#if music}
          <Player {music} {cover} onchange={(now) => (music &&= { ...music, ...now })} onasked={() => setTimeout(update, 250)} />
        {:else}
          <div class="day"><strong>{time}</strong><span>{day}</span></div>
        {/if}
        {@render line()}
      {/if}
      <footer>
        <div class={['tabs', { alone: tabs.length < 2 }]} role="tablist">
          {#each tabs as tab (tab)}
            {const { name, icon } = $derived(about(tab, style.own))}
            <button role="tab" title={name} aria-label={name} aria-selected={page === tab} onclick={() => turn(tab)}><svg viewBox="0 0 24 24"><path d={icon} /></svg></button>
          {/each}
        </div>
        <span role="status" title={failed || (page === 'controls' && battery) || day}>{failed || (page === 'controls' && tabs.length < 5 ? battery && `${device?.battery}%${device?.charging ? ' ⚡\uFE0E' : ''}` : tabs.length > 4 || (page === 'home' && !music) ? '' : time)}</span>
        <!-- What went wrong needs the room. -->
        {#if !failed}
          <button class="pill fold" title="Island settings" aria-label="Island settings" onclick={settle}><svg class="gear" viewBox="0 0 24 24"><path d="M4 7h9M19 7h1M4 17h1M11 17h9M16 4.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6zM8 14.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6z" /></svg></button>
          <button class="pill" title="The button beside Reckoner's name brings it back" onclick={() => turnIsle(false)}>Remove</button>
        {/if}
        {@render collapse()}
      </footer>
    {/if}
  </div>
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
  }
  .filters {
    position: absolute;
    width: 0;
    height: 0;
  }
  .isle {
    --spring: cubic-bezier(0.3, 1.32, 0.45, 1);
    --round: calc(17px * var(--scale));
    position: fixed;
    color: var(--ink);
    /* What is behind it may be of the colour of its text. */
    text-shadow: 0 0 3px rgb(from var(--back) r g b / var(--clear)), 0 0 2px rgb(from var(--back) r g b / var(--clear));
    --soft: color-mix(in srgb, var(--ink) 85%, var(--back));
    --faint: color-mix(in srgb, var(--ink) calc(64% + var(--clear) * 50%), var(--back));
    touch-action: none;
    /* Past its size and back, like something on a spring. */
    transition: width 460ms var(--spring), height 460ms var(--spring), scale 260ms cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  .isle.peeking {
    --round: calc(24px * var(--scale));
  }
  .isle.open {
    --round: calc(28px * var(--scale));
  }
  .isle.loose {
    --round: 50%;
  }
  .isle:not(.open, .loose):hover {
    scale: 1.03;
  }
  /* What is against the side is flat; the water does the rest. */
  .isle.top {
    --corners: 0 0 var(--round) var(--round);
    transform-origin: 50% 0;
  }
  .isle.bottom {
    --corners: var(--round) var(--round) 0 0;
    transform-origin: 50% 100%;
  }
  .isle.left {
    --corners: 0 var(--round) var(--round) 0;
    transform-origin: 0 50%;
  }
  .isle.right {
    --corners: var(--round) 0 0 var(--round);
    transform-origin: 100% 50%;
  }
  .isle.loose {
    --corners: 50%;
    transform-origin: 50% 50%;
  }
  .isle.crossing {
    opacity: 0;
  }
  .isle.gone {
    pointer-events: none;
    scale: 0;
    transition: scale 380ms cubic-bezier(0.5, -0.4, 0.8, 0.5);
  }
  .body,
  .inside {
    transition: border-radius 460ms ease, scale 260ms cubic-bezier(0.3, 1.6, 0.5, 1), box-shadow 300ms ease;
  }
  .doomed .body,
  .doomed .inside {
    scale: 0.8;
  }
  .water {
    --around: 110px;
    position: absolute;
    inset: calc(-1 * var(--around));
    filter: url(#water) drop-shadow(0 0 0.6px rgb(from var(--ink) r g b / 0.45));
    opacity: calc(1 - var(--clear));
    pointer-events: none;
  }
  /* Not a shadow of the water, as the side's own would show too. */
  .open .inside,
  .loose .inside {
    box-shadow: 0 8px 22px rgb(0 0 0 / 0.38);
  }
  .water i {
    position: absolute;
    background: #000;
  }
  .body {
    inset: var(--around);
    border-radius: var(--corners);
  }
  .top,
  .bottom {
    --flat: 1.42 0.55;
    --high: 0.86 1.24;
  }
  .left,
  .right {
    --flat: 0.55 1.42;
    --high: 1.24 0.86;
  }
  .top :is(.body, .inside) {
    transform-origin: 50% 0;
  }
  .bottom :is(.body, .inside) {
    transform-origin: 50% 100%;
  }
  .left :is(.body, .inside) {
    transform-origin: 0 50%;
  }
  .right :is(.body, .inside) {
    transform-origin: 100% 50%;
  }
  .loose :is(.body, .inside) {
    transform-origin: 50% 50%;
  }
  .splat {
    animation: splat 720ms ease-out;
  }
  @keyframes splat {
    18% {
      scale: var(--flat);
    }
    42% {
      scale: var(--high);
    }
    64% {
      scale: 1.05 0.95;
    }
    82% {
      scale: 0.99 1.02;
    }
  }
  /* The side itself, just out of sight, for the water to run along. */
  .edge {
    --gap: 0px;
    --out: calc(var(--around) - var(--gap) - 43px);
  }
  .edge.top,
  .edge.bottom {
    right: 0;
    left: 0;
    height: 40px;
  }
  .edge.left,
  .edge.right {
    top: 0;
    bottom: 0;
    width: 40px;
  }
  .edge.top {
    top: var(--out);
  }
  .edge.bottom {
    bottom: var(--out);
  }
  .edge.left {
    left: var(--out);
  }
  .edge.right {
    right: var(--out);
  }
  /* It spreads out where it touches the side, as water does. */
  .foot {
    inset: calc(var(--around) - 13px);
    border-radius: 6px;
  }
  .foot.top {
    top: calc(var(--around) - 6px);
    bottom: auto;
    height: 11px;
  }
  .foot.bottom {
    top: auto;
    bottom: calc(var(--around) - 6px);
    height: 11px;
  }
  .foot.left {
    right: auto;
    left: calc(var(--around) - 6px);
    width: 11px;
  }
  .foot.right {
    right: calc(var(--around) - 6px);
    left: auto;
    width: 11px;
  }
  /* It reaches out for a drop that comes near. */
  .swell {
    --high: calc(8px + 74px * var(--swell));
    --out: calc(var(--around) - var(--gap) - 6px - var(--high) / 2);
    width: calc(70px + 30px * var(--swell));
    height: var(--high);
    border-radius: 50%;
  }
  .swell.left,
  .swell.right {
    width: var(--high);
    height: calc(70px + 30px * var(--swell));
  }
  .swell.top,
  .swell.bottom {
    left: 50%;
    translate: -50% 0;
  }
  .swell.left,
  .swell.right {
    top: 50%;
    translate: 0 -50%;
  }
  .swell.top {
    top: var(--out);
  }
  .swell.bottom {
    bottom: var(--out);
  }
  .swell.left {
    left: var(--out);
  }
  .swell.right {
    right: var(--out);
  }
  .droplet {
    top: 50%;
    left: 50%;
    width: calc(var(--big) * 3.3);
    height: calc(var(--big) * 3.3);
    margin: calc(var(--big) * -1.65);
    border-radius: 50%;
    animation: fall-top 760ms cubic-bezier(0.2, 0.7, 0.5, 1) both;
  }
  .bottom .droplet {
    animation-name: fall-bottom;
  }
  .left .droplet {
    animation-name: fall-left;
  }
  .right .droplet {
    animation-name: fall-right;
  }
  .gone .droplet {
    animation: burst 380ms ease-out both;
  }
  /* Out from where it hit, and back to the side a little further on. */
  @keyframes fall-top {
    45% {
      translate: calc(var(--run) * 0.7) var(--rise);
    }
    to {
      scale: 0.3;
      translate: var(--run) -40px;
    }
  }
  @keyframes fall-bottom {
    45% {
      translate: calc(var(--run) * 0.7) calc(-1 * var(--rise));
    }
    to {
      scale: 0.3;
      translate: var(--run) 40px;
    }
  }
  @keyframes fall-left {
    45% {
      translate: var(--rise) calc(var(--run) * 0.7);
    }
    to {
      scale: 0.3;
      translate: -40px var(--run);
    }
  }
  @keyframes fall-right {
    45% {
      translate: calc(-1 * var(--rise)) calc(var(--run) * 0.7);
    }
    to {
      scale: 0.3;
      translate: 40px var(--run);
    }
  }
  @keyframes burst {
    to {
      scale: 0;
      translate: calc(var(--run) * 0.8) calc(var(--rise) * 1.6 - 90px);
    }
  }
  .cross {
    position: fixed;
    display: grid;
    width: 62px;
    height: 62px;
    border: 1px solid rgb(255 255 255 / 0.25);
    border-radius: 50%;
    animation: rise 260ms cubic-bezier(0.3, 1.5, 0.5, 1);
    background: rgb(20 20 20 / 0.78);
    place-items: center;
    transition: scale 260ms cubic-bezier(0.3, 1.7, 0.5, 1), background 160ms ease;
    translate: -50% -50%;
  }
  .cross.doomed {
    background: #c42b1c;
    scale: 1.45;
  }
  .cross svg {
    width: 26px;
    fill: none;
    stroke: #fff;
    stroke-linecap: round;
    stroke-width: 2;
  }
  @keyframes rise {
    from {
      opacity: 0;
      translate: -50% 40px;
    }
  }
  .inside {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border-radius: var(--corners);
  }
  /* The colours of the cover, faintly, behind everything. */
  .glow {
    position: absolute;
    inset: -30%;
    width: 160%;
    height: 160%;
    object-fit: cover;
    filter: blur(44px) saturate(1.5) brightness(var(--dim));
    opacity: 0;
    transition: opacity 500ms ease;
  }
  .open .glow {
    opacity: var(--cover);
  }
  .closed,
  .opened {
    position: absolute;
    zoom: var(--scale);
    transition: opacity 240ms ease, filter 300ms ease, scale 380ms cubic-bezier(0.3, 1.3, 0.5, 1);
  }
  .closed {
    inset: 0;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 12px 0 7px;
  }
  .tall .closed {
    flex-direction: column;
    justify-content: space-between;
    padding: 9px 0 10px;
  }
  .tall .title {
    display: none;
  }
  .tall .clock {
    flex: none;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    line-height: 16px;
  }
  .tall .clock span {
    font-size: 10px;
    line-height: 12px;
  }
  .loose .closed {
    zoom: 1;
    justify-content: center;
    padding: 0;
  }
  .loose .cover {
    width: 48px;
    height: 48px;
    border-radius: 50%;
  }
  .loose .logo {
    width: 36px;
  }
  .open .closed {
    filter: blur(8px);
    opacity: 0;
    pointer-events: none;
    scale: 1.3;
  }
  /* As big as it will be from the start, so that nothing in it moves about while the shape grows. */
  .opened {
    top: 0;
    left: 50%;
    display: flex;
    flex-direction: column;
    gap: 10px;
    height: 196px;
    padding: 14px 16px 12px;
    filter: blur(10px);
    opacity: 0;
    pointer-events: none;
    scale: 0.86;
    transform-origin: 50% 0;
    translate: -50% 0;
  }
  .open .opened {
    filter: none;
    opacity: 1;
    pointer-events: auto;
    scale: 1;
    transition-delay: 60ms;
  }
  .cover {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    object-fit: cover;
    transition: width 300ms ease, height 300ms ease, border-radius 300ms ease;
  }
  .peeking .cover {
    width: 38px;
    height: 38px;
    border-radius: 11px;
  }
  .logo {
    display: grid;
    flex: none;
    width: 22px;
    color: var(--tint);
    place-items: center;
  }
  .logo :global(svg) {
    width: 100%;
  }
  .title {
    display: grid;
    flex: 1;
    min-width: 0;
  }
  .title > * {
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    color: var(--faint);
    font-size: 11px;
  }
  .clock {
    display: flex;
    flex: 1;
    align-items: baseline;
    justify-content: center;
    gap: 8px;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    text-align: center;
    white-space: nowrap;
  }
  .clock b {
    font-weight: 700;
  }
  .clock span {
    color: var(--faint);
    font-size: 12px;
    font-weight: 400;
  }
  .bars {
    display: flex;
    flex: none;
    align-items: center;
    gap: 2px;
    height: 16px;
  }
  .bars i {
    width: 3px;
    height: 100%;
    border-radius: 2px;
    background: var(--tint);
    scale: 1 0.2;
    transition: scale 200ms ease;
  }
  .bars.playing i {
    animation: beat 900ms ease-in-out infinite alternate;
  }
  .bars i:nth-child(2) {
    animation-duration: 620ms !important;
  }
  .bars i:nth-child(3) {
    animation-duration: 760ms !important;
    animation-delay: -300ms !important;
  }
  .bars i:nth-child(4) {
    animation-duration: 540ms !important;
    animation-delay: -150ms !important;
  }
  @keyframes beat {
    from {
      scale: 1 0.22;
    }
    to {
      scale: 1 1;
    }
  }
  .day {
    display: flex;
    flex: 1;
    flex-direction: column;
    justify-content: center;
    gap: 2px;
  }
  .day strong {
    font-size: 30px;
    font-variant-numeric: tabular-nums;
    font-weight: 700;
    line-height: 34px;
  }
  .day span {
    font-size: 12px;
    font-weight: 400;
  }
  .day span,
  header span,
  footer {
    color: var(--faint);
  }
  .apps {
    display: flex;
    justify-content: space-between;
  }
  .apps button {
    display: grid;
    width: 32px;
    height: 32px;
    padding: 0;
    border-radius: 9px;
    background: rgb(from var(--ink) r g b / 0.08);
    place-items: center;
    transition: scale 220ms cubic-bezier(0.3, 1.8, 0.5, 1), background 120ms ease;
  }
  .apps button:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.17);
    scale: 1.12;
  }
  .apps button:enabled:active {
    scale: 0.92;
  }
  .apps .logo {
    width: 21px;
  }
  .more {
    color: var(--faint);
    font-size: 17px;
  }
  footer,
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 7px;
  }
  /* At the bottom, however little there is above it. */
  footer {
    margin-top: auto;
    font-size: 11px;
  }
  header strong {
    font-size: 13px;
  }
  .pill {
    flex: none;
    height: 20px;
    padding: 0 8px;
    border-radius: 10px;
    background: rgb(from var(--ink) r g b / 0.1);
    color: var(--soft);
    font-size: 11px;
  }
  .pill:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.2);
  }
  .fold {
    display: grid;
    width: 26px;
    padding: 0;
    place-items: center;
  }
  .gear {
    width: 13px;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-width: 2;
  }
  footer > span,
  header span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tabs {
    display: flex;
    min-width: 0;
    gap: 2px;
    padding: 2px;
    border-radius: 12px;
    background: rgb(from var(--ink) r g b / 0.08);
  }
  .alone {
    display: none;
  }
  .tabs button {
    display: grid;
    width: 26px;
    min-width: 0;
    height: 20px;
    padding: 0;
    border-radius: 10px;
    color: var(--faint);
    place-items: center;
    transition: background 200ms ease, color 200ms ease;
  }
  .tabs button:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.1);
  }
  .tabs button[aria-selected='true'] {
    background: rgb(from var(--ink) r g b / 0.22);
    color: var(--ink);
  }
  .tabs svg {
    width: 14px;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 2;
  }
  .choices {
    display: grid;
    flex: 1;
    min-height: 0;
    margin: 0 -8px;
    overflow: auto;
    align-content: start;
    scrollbar-color: rgb(from var(--ink) r g b / 0.3) transparent;
    scrollbar-width: thin;
  }
  .choices button {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 30px;
    padding: 0 8px;
    border-radius: 9px;
    text-align: left;
  }
  .choices button:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.1);
  }
  .choices span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .choices i {
    color: var(--faint);
    font-style: normal;
  }
  .choices .there i {
    color: var(--tint);
  }
</style>
