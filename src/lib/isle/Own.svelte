<script lang="ts">
  // A tab that the person made, with their widgets.
  import type { Snippet } from 'svelte'
  import type { Control, Device } from '../backend/device'
  import type { Music } from '../backend/isle'
  import { load, watchLoad } from '../home/load.svelte'
  import Icon from '../ui/Icon.svelte'
  import Board from './Board.svelte'
  import Calendar from './Calendar.svelte'
  import Level from './Level.svelte'
  import { has, WIDGETS, type OwnTab, type Placed, type Widget } from './own'
  import { PICTURES } from './pictures'
  import Player from './Player.svelte'
  import Scripts from './Scripts.svelte'
  import { clock } from './shape'
  import Tile from './Tile.svelte'
  import { lengthen, resetTimer, timer, toggleTimer } from './timer.svelte'

  interface Props {
    tab: OwnTab
    now: Date
    open: boolean
    music: Music | null
    cover: string
    device: Device | null
    /** What was asked for and is not done yet. */
    wishes: Partial<Record<Control, number>>
    scripts: string[]
    apps: Snippet
    onset: (what: Control, to: number) => void
    onmusic: (now: Partial<Music>) => void
    onasked: () => void
    onrun: (path: string) => void
    onscripts: (paths: string[]) => void
    onadd: () => void
    onsettings: () => void
    /** They were dragged to other places. */
    onwidgets: (places: Placed[]) => void
  }

  let { tab, now, open, music, cover, device, wishes, scripts, apps, onset, onmusic, onasked, onrun, onscripts, onadd, onsettings, onwidgets }: Props = $props()

  const busy = $derived(open && (has(tab.widgets, 'cpu') || has(tab.widgets, 'memory')))
  $effect(() => {
    if (busy) return watchLoad()
  })
  const percent = (values: number[]) => (values.length ? `${Math.round(values.at(-1)! * 100)}%` : '…')

  const is = (what: Control, so = false) => (what in wishes ? !!wishes[what] : so)
  const muted = $derived(is('muted', device?.muted))

  function setVolume(to: number) {
    onset('volume', to)
    if (muted && to > 0) onset('muted', 0)
  }
</script>

{#snippet fact(value: string, label: string, part?: number)}
  <div class="card fact" title="{label}: {value}">
    <strong>{value}</strong>
    <span>{label}</span>
    {#if part !== undefined}<i style:width="{Math.round(part * 100)}%"></i>{/if}
  </div>
{/snippet}

{#snippet missing(widget: Widget, picture?: string)}
  <div class="card none">{#if picture}{@render symbol(picture)}{/if}<span>{device || !picture ? `No ${WIDGETS[widget].name.toLowerCase()}` : '…'}</span></div>
{/snippet}

{#snippet symbol(path: string)}<svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>{/snippet}

{#snippet toggle(what: 'wifi' | 'bluetooth' | 'microphone', so: boolean | undefined, note: string)}
  {#if so === undefined}
    {@render missing(what, PICTURES[what])}
  {:else}
    {const on = $derived(is(what, so))}
    <Tile brief label={WIDGETS[what].name} picture={PICTURES[what]} {on} note={on ? note : 'Off'} onclick={() => onset(what, on ? 0 : 1)} />
  {/if}
{/snippet}

{#snippet item(widget: Widget)}
  {#if widget === 'clock'}
    <div class="card clock"><strong>{now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</strong><span>{now.toLocaleDateString([], { weekday: 'long' })}</span></div>
  {:else if widget === 'date'}
    <div class="card fact"><strong>{now.getDate()}</strong><span>{now.toLocaleDateString([], { weekday: 'short' })}, {now.toLocaleDateString([], { month: 'short' })}</span></div>
  {:else if widget === 'month'}
    <Calendar brief {now} {open} />
  {:else if widget === 'timer'}
    <div class={['card', 'timer', { running: timer.running }]}>
      <strong>{clock(timer.left)}</strong>
      <span class="buttons">
        <button title="A minute less" aria-label="A minute less" onclick={() => lengthen(-1)}><Icon name="minus" size={12} /></button>
        <button title="A minute more" aria-label="A minute more" onclick={() => lengthen(1)}><Icon name="plus" size={12} /></button>
        <button title="Start again" aria-label="Start again" onclick={resetTimer}><Icon name="refresh" size={12} /></button>
        <button class="go" title={timer.running ? 'Pause' : 'Start'} aria-label={timer.running ? 'Pause' : 'Start'} onclick={toggleTimer}>{@render symbol(timer.running ? 'M9 6v12M15 6v12' : 'M8.5 6v12l9-6z')}</button>
      </span>
    </div>
  {:else if widget === 'note'}
    <button class="card note" title="Change it in Island settings" onclick={onsettings}>{tab.note.trim() || 'Write a note in Island settings'}</button>
  {:else if widget === 'music'}
    {#if music}<Player brief {music} {cover} onchange={onmusic} {onasked} />{:else}<div class="card none"><span>Nothing is playing</span></div>{/if}
  {:else if widget === 'apps'}
    <div class="row">{@render apps()}</div>
  {:else if widget === 'scripts'}
    <Scripts brief paths={scripts} {onrun} onremove={(path) => onscripts(scripts.filter((p) => p !== path))} {onadd} />
  {:else if widget === 'volume'}
    {#if device?.volume == null}{@render missing(widget, PICTURES.sound)}{:else}
      <div class={['card', 'level', { quiet: muted }]}>
        <button title={muted ? 'Unmute' : 'Mute'} aria-label="Mute" aria-pressed={muted} onclick={() => onset('muted', muted ? 0 : 1)}>{@render symbol(PICTURES[muted ? 'muted' : 'sound'])}<span>Volume</span></button>
        <Level label="Volume" value={wishes.volume ?? device.volume} onset={setVolume} />
      </div>
    {/if}
  {:else if widget === 'brightness'}
    {#if device?.brightness == null}{@render missing(widget, PICTURES.brightness)}{:else}
      <div class="card level">
        <div>{@render symbol(PICTURES.brightness)}<span>Brightness</span></div>
        <Level label="Brightness" value={wishes.brightness ?? device.brightness} onset={(to) => onset('brightness', to)} />
      </div>
    {/if}
  {:else if widget === 'wifi'}
    {@render toggle('wifi', device?.wifi?.on, device?.wifi?.name || 'Not connected')}
  {:else if widget === 'bluetooth'}
    {@render toggle('bluetooth', device?.bluetooth?.on, 'On')}
  {:else if widget === 'microphone'}
    {@render toggle('microphone', device?.microphone ?? undefined, 'On')}
  {:else if widget === 'battery'}
    {#if device?.battery == null}{@render missing(widget)}{:else}{@render fact(`${device.battery}%`, device.charging ? 'Charging' : 'Battery', device.battery / 100)}{/if}
  {:else if widget === 'cpu'}
    {@render fact(percent(load.cpu), 'CPU', load.cpu.at(-1) ?? 0)}
  {:else if widget === 'memory'}
    {@render fact(percent(load.memory), 'Memory', load.memory.at(-1) ?? 0)}
  {/if}
{/snippet}

{#if tab.widgets.length}
  <Board places={tab.widgets} onmove={onwidgets} {item} />
{:else}
  <button class="empty" onclick={onsettings}>Add widgets in Island settings</button>
{/if}

<style>
  .card {
    position: relative;
    display: grid;
    padding: 0 11px;
    overflow: hidden;
    border-radius: 13px;
    background: rgb(from var(--ink) r g b / 0.08);
    align-content: center;
    text-align: left;
  }
  .card span {
    overflow: hidden;
    color: var(--faint);
    font-size: 11px;
    line-height: 14px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  strong {
    font-size: 19px;
    font-variant-numeric: tabular-nums;
    font-weight: 700;
    line-height: 24px;
    white-space: nowrap;
  }
  .clock strong {
    font-size: 22px;
    line-height: 27px;
  }
  .fact {
    padding: 0 9px;
  }
  .fact i {
    position: absolute;
    bottom: 0;
    left: 0;
    height: 3px;
    background: var(--tint);
    transition: width 400ms ease;
  }
  .none {
    align-content: center;
    justify-items: center;
    text-align: center;
  }
  svg {
    width: 15px;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.9;
  }
  .timer {
    gap: 4px;
  }
  .timer.running strong {
    color: var(--tint);
  }
  .timer .buttons {
    display: flex;
    gap: 4px;
    overflow: visible;
  }
  .timer button {
    display: grid;
    width: 26px;
    height: 20px;
    padding: 0;
    border-radius: 10px;
    background: rgb(from var(--ink) r g b / 0.1);
    color: var(--soft);
    place-items: center;
  }
  .timer button:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.2);
  }
  .timer .go,
  .timer .go:enabled:hover {
    flex: 1;
    background: var(--tint);
    color: var(--on-tint);
  }
  .note {
    padding: 7px 11px;
    color: var(--soft);
    font-size: 11px;
    line-height: 14px;
    align-content: start;
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  .note:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.13);
  }
  .row {
    display: grid;
    align-content: center;
  }
  .level {
    gap: 3px;
  }
  .level > button,
  .level > div {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0;
    border-radius: 6px;
    justify-self: start;
  }
  .level > button:enabled:hover {
    background: none;
    color: var(--tint);
  }
  .quiet > :global(input) {
    opacity: 0.4;
  }
  .empty {
    flex: 1;
    border: 1px dashed rgb(from var(--ink) r g b / 0.25);
    border-radius: 13px;
    color: var(--faint);
  }
  .empty:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.08);
  }
</style>
