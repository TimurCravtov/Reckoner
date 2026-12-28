<script lang="ts">
  // The island at the top of the screen: the time, or the music that plays. A click opens it.
  import { onMount } from 'svelte'
  import { openFile } from '../backend/files'
  import { cover as readCover, look, makeRoom, openReckoner, shortcuts, turnOff, type Music, type Shortcut } from '../backend/isle'
  import Logo from '../ui/Logo.svelte'
  import AppIcon from './AppIcon.svelte'
  import Player from './Player.svelte'
  import { roomFor, shapeOf } from './shape'

  /** As many as fit in a line, beside Reckoner and the button that adds more. */
  const MOST = 6
  /** How long the shape takes to settle, a little more than its transition. */
  const SETTLE = 520

  let music = $state<Music | null>(null)
  let cover = $state('')
  let open = $state(false)
  let choosing = $state(false)
  let peeking = $state(false)
  let now = $state(new Date())
  let known = $state.raw<{ pinned: Shortcut[]; all: Shortcut[] }>({ pinned: [], all: [] })
  /** The paths of the apps chosen, or null for those of the taskbar. */
  let chosen = $state.raw<string[] | null>(JSON.parse(localStorage.getItem('isle-apps') ?? 'null'))
  let failed = $state('')

  const apps = $derived.by(() => {
    if (!chosen) return known.pinned.slice(0, MOST)
    const all = [...known.pinned, ...known.all]
    return chosen.flatMap((path) => all.find((app) => app.path === path) ?? [])
  })
  /** For choosing: those already there first, as one pinned to the taskbar need not be in the start menu. */
  const choices = $derived([...apps, ...known.all.filter((app) => !apps.some((a) => a.path === app.path || a.name === app.name))])

  const time = $derived(now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }))
  const day = $derived(now.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long' }))

  const wanted = $derived(shapeOf({ open, choosing, peeking, music: !!music }))
  let shape = $state(shapeOf({ open: false, choosing: false, peeking: false, music: false }))

  // The window grows before the shape does and shrinks after it, so that the shape is never cut off.
  $effect(() => {
    const { width, height } = wanted
    const room = roomFor({ width, height })
    let gone = false
    const before = roomFor(shapeNow)
    makeRoom(Math.max(room.width, before.width), Math.max(room.height, before.height)).then(() => {
      if (!gone) requestAnimationFrame(() => gone || (shape = shapeNow = { width, height }))
    })
    const timer = setTimeout(() => makeRoom(room.width, room.height), SETTLE)
    return () => {
      gone = true
      clearTimeout(timer)
    }
  })
  /** As `shape`, but nothing runs again when it changes. */
  let shapeNow = shapeOf({ open: false, choosing: false, peeking: false, music: false })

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
        if (!first && next.playing) {
          peeking = true
          clearTimeout(peek)
          peek = window.setTimeout(() => (peeking = false), 3000)
        }
      } else cover = ''
    }
    music = next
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
    const still = () => document.documentElement.classList.toggle('still', JSON.parse(localStorage.getItem('settings') ?? '{}').animations === false)
    still()
    addEventListener('storage', still)
    return () => {
      gone = true
      clearTimeout(timer)
      removeEventListener('storage', still)
    }
  })

  let leaving = 0
  const stay = () => clearTimeout(leaving)
  function leave() {
    clearTimeout(leaving)
    if (open) leaving = window.setTimeout(shut, choosing ? 1500 : 600)
  }
  function shut() {
    open = choosing = false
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

  function choose(app: Shortcut) {
    const paths = apps.map((a) => a.path)
    if (paths.includes(app.path)) chosen = paths.filter((path) => path !== app.path)
    else if (paths.length < MOST) chosen = [...paths, app.path]
    localStorage.setItem('isle-apps', JSON.stringify(chosen))
  }
</script>

{#snippet bars()}
  <span class={['bars', { playing: music?.playing }]}><i></i><i></i><i></i><i></i></span>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events (the window never has the keyboard) -->
<div
  class={['isle', { open, peeking }]}
  style:width="{shape.width}px"
  style:height="{shape.height}px"
  onpointerenter={stay}
  onpointerleave={leave}
  onclick={() => open || (open = true)}
  oncontextmenu={(e) => e.preventDefault()}
>
  {#if cover}<img class="glow" src={cover} alt="" />{/if}

  <div class="closed" aria-hidden={open}>
    {#if music}
      {#if cover}<img class="cover" src={cover} alt="" />{:else}<span class="logo"><Logo /></span>{/if}
      <span class="title"><b>{music.title}</b>{#if peeking}<small>{music.artist}</small>{/if}</span>
      {@render bars()}
    {:else}
      <span class="logo"><Logo /></span>
      <span class="clock">{time}</span>
    {/if}
  </div>

  <div class="opened" inert={!open}>
    {#if choosing}
      <header>
        <strong>Apps on the island</strong>
        <span>{apps.length} of {MOST}</span>
        <button class="pill" onclick={() => (choosing = false)}>Done</button>
      </header>
      <div class="choices">
        {#each choices as app (app.path)}
          {const there = $derived(apps.some((a) => a.path === app.path))}
          <button class={{ there }} disabled={!there && apps.length >= MOST} onclick={() => choose(app)}>
            <AppIcon path={app.path} size={22} />
            <span>{app.name}</span>
            <i>{there ? '✓' : '+'}</i>
          </button>
        {/each}
      </div>
    {:else}
      {#if music}
        <Player {music} {cover} onchange={() => setTimeout(update, 250)} />
      {:else}
        <div class="day"><strong>{time}</strong><span>{day}</span></div>
      {/if}
      <div class="apps">
        <button title="Reckoner" aria-label="Reckoner" onclick={() => (openReckoner(), shut())}><span class="logo"><Logo /></span></button>
        {#each apps as app (app.path)}
          <button title={app.name} aria-label={app.name} onclick={() => start(app)}><AppIcon path={app.path} /></button>
        {/each}
        <button class="more" title="Choose apps" aria-label="Choose apps" onclick={() => (choosing = true)}>+</button>
      </div>
      <footer>
        <span role="status">{failed || (music ? `${time} · ${day}` : '')}</span>
        <button class="pill" title="The icon in the tray brings it back" onclick={() => turnOff()}>Hide</button>
      </footer>
    {/if}
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
  }
  .isle {
    position: relative;
    flex: none;
    margin: 6px auto 0;
    overflow: hidden;
    border-radius: 17px;
    background: #000;
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.09);
    color: #fff;
    /* Past its size and back, like something on a spring. */
    transition: width 460ms cubic-bezier(0.3, 1.32, 0.45, 1), height 460ms cubic-bezier(0.3, 1.32, 0.45, 1), border-radius 460ms ease, box-shadow 300ms ease, scale 260ms cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  .isle:not(.open):hover {
    scale: 1.03;
  }
  .isle.peeking {
    border-radius: 26px;
  }
  .isle.open {
    border-radius: 36px;
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.1), 0 10px 22px rgb(0 0 0 / 0.4);
  }
  /* The colours of the cover, faintly, behind everything. */
  .glow {
    position: absolute;
    inset: -30%;
    width: 160%;
    height: 160%;
    object-fit: cover;
    filter: blur(44px) saturate(1.5);
    opacity: 0;
    transition: opacity 500ms ease;
  }
  .open .glow {
    opacity: 0.34;
  }
  .closed,
  .opened {
    position: absolute;
    transition: opacity 240ms ease, filter 300ms ease, scale 380ms cubic-bezier(0.3, 1.3, 0.5, 1);
  }
  .closed {
    inset: 0;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 12px 0 7px;
  }
  .open .closed {
    filter: blur(8px);
    opacity: 0;
    pointer-events: none;
    scale: 1.3;
  }
  /* As wide as it will be from the start, so that nothing in it moves about while the shape grows. */
  .opened {
    top: 0;
    left: 50%;
    display: flex;
    flex-direction: column;
    gap: 14px;
    width: 384px;
    padding: 20px 22px 0;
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
    color: #b8d0e9;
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
    color: #a1a1a8;
    font-size: 11px;
  }
  .clock {
    flex: 1;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    text-align: center;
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
    background: #b8d0e9;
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
    align-items: baseline;
    gap: 10px;
  }
  .day strong {
    font-size: 30px;
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    line-height: 34px;
  }
  .day span,
  header span,
  footer {
    color: #a1a1a8;
  }
  .apps {
    display: flex;
    justify-content: space-between;
  }
  .apps button {
    display: grid;
    width: 42px;
    height: 42px;
    padding: 0;
    border-radius: 12px;
    background: rgb(255 255 255 / 0.08);
    place-items: center;
    transition: scale 220ms cubic-bezier(0.3, 1.8, 0.5, 1), background 120ms ease;
  }
  .apps button:enabled:hover {
    background: rgb(255 255 255 / 0.17);
    scale: 1.12;
  }
  .apps button:enabled:active {
    scale: 0.92;
  }
  .apps .logo {
    width: 28px;
  }
  .more {
    color: #a1a1a8;
    font-size: 20px;
  }
  footer,
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  footer {
    margin-top: -6px;
    font-size: 11px;
  }
  header strong {
    font-size: 14px;
  }
  header span {
    flex: 1;
  }
  .pill {
    height: 22px;
    padding: 0 10px;
    border-radius: 11px;
    background: rgb(255 255 255 / 0.1);
    color: #d6d6da;
    font-size: 11px;
  }
  .pill:enabled:hover {
    background: rgb(255 255 255 / 0.2);
  }
  .choices {
    display: grid;
    height: 270px;
    margin: 0 -10px;
    padding-bottom: 20px;
    overflow: auto;
    align-content: start;
    scrollbar-color: rgb(255 255 255 / 0.3) transparent;
    scrollbar-width: thin;
  }
  .choices button {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 36px;
    padding: 0 12px;
    border-radius: 10px;
    text-align: left;
  }
  .choices button:enabled:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .choices span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .choices i {
    color: #a1a1a8;
    font-style: normal;
  }
  .choices .there i {
    color: #b8d0e9;
  }
</style>
