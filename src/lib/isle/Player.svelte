<script lang="ts">
  import { control, type Music } from '../backend/isle'
  import { appName, clock } from './shape'

  interface Props {
    music: Music
    cover: string
    /** Without the line that tells how far it is. */
    brief?: boolean
    /** What is now so, before the app itself says it. */
    onchange: (now: Partial<Music>) => void
    /** The app was asked, so it is worth looking again. */
    onasked: () => void
  }

  let { music, cover, brief = false, onchange, onasked }: Props = $props()

  /** Where the pointer holds the knob, until it is let go. */
  let held = $state<number | null>(null)
  const at = $derived(held ?? music.position)

  async function press(what: 'toggle' | 'next' | 'previous') {
    // The button answers at once; the app takes a moment.
    if (what === 'toggle') onchange({ playing: !music.playing })
    await control(what).catch(() => {})
    onasked()
  }

  async function seek() {
    if (held === null) return
    const to = held
    onchange({ position: to })
    await control('seek', to).catch(() => {})
    held = null
    onasked()
  }
</script>

<div class="player">
  <div class="about">
    <div class={['cover', { playing: music.playing }]}>
      {#if cover}<img src={cover} alt="" />{:else}<svg viewBox="0 0 24 24"><path d="M9 18V6l10-2v12M9 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM19 16a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z" /></svg>{/if}
    </div>
    <div class="words">
      <strong>{music.title || 'Playing'}</strong>
      <span>{[music.artist, appName(music.app)].filter(Boolean).join(' · ')}</span>
    </div>
    <div class="buttons">
      <button aria-label="Previous" disabled={!music.previous} onclick={() => press('previous')}><svg viewBox="0 0 24 24"><path d="M19 6.2v11.6c0 .9-1 1.4-1.7.9L9 12.9a1.1 1.1 0 0 1 0-1.8l8.3-5.8c.7-.5 1.7 0 1.7.9z" /><rect x="4.5" y="5" width="2.6" height="14" rx="1.2" /></svg></button>
      <button class="main" aria-label={music.playing ? 'Pause' : 'Play'} onclick={() => press('toggle')}>
        <svg viewBox="0 0 24 24">
          {#if music.playing}<rect x="6" y="4.5" width="4.2" height="15" rx="1.4" /><rect x="13.8" y="4.5" width="4.2" height="15" rx="1.4" />{:else}<path d="M7 5.3v13.4c0 1 1.1 1.7 2 1.1l10.4-6.7c.8-.5.8-1.7 0-2.2L9 4.2c-.9-.6-2 .1-2 1.1z" />{/if}
        </svg>
      </button>
      <button aria-label="Next" disabled={!music.next} onclick={() => press('next')}><svg viewBox="0 0 24 24"><path d="M5 6.2v11.6c0 .9 1 1.4 1.7.9l8.3-5.8a1.1 1.1 0 0 0 0-1.8L6.7 5.3C6 4.8 5 5.3 5 6.2z" /><rect x="16.9" y="5" width="2.6" height="14" rx="1.2" /></svg></button>
    </div>
  </div>
  {#if music.length && !brief}
    <div class="time">
      <span>{clock(at)}</span>
      <input
        type="range"
        aria-label="Position"
        min="0"
        max={music.length}
        step="any"
        disabled={!music.seek}
        value={at}
        style:--done="{(at / music.length) * 100}%"
        oninput={(e) => (held = e.currentTarget.valueAsNumber)}
        onchange={seek}
      />
      <span>-{clock(music.length - at)}</span>
    </div>
  {/if}
</div>

<style>
  .player {
    display: grid;
    flex: 1;
    align-content: center;
    gap: 8px;
  }
  .about {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .cover {
    display: grid;
    flex: none;
    width: 46px;
    height: 46px;
    overflow: hidden;
    border-radius: 11px;
    background: rgb(from var(--ink) r g b / 0.16);
    place-items: center;
    scale: 0.92;
    transition: scale 380ms cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  .cover.playing {
    scale: 1;
  }
  .cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .cover svg {
    width: 21px;
    fill: none;
    stroke: var(--faint);
    stroke-width: 1.8;
  }
  .words {
    display: grid;
    flex: 1;
    gap: 2px;
    min-width: 0;
  }
  .words > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  strong {
    font-size: 13px;
    font-weight: 600;
  }
  .words span,
  .time {
    color: var(--faint);
  }
  .buttons {
    display: flex;
    flex: none;
    align-items: center;
  }
  .buttons button {
    display: grid;
    width: 30px;
    height: 30px;
    padding: 0;
    border-radius: 50%;
    place-items: center;
    transition: scale 200ms cubic-bezier(0.3, 1.8, 0.5, 1), background 120ms ease;
  }
  .buttons button:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.12);
  }
  .buttons button:enabled:active {
    scale: 0.82;
  }
  .buttons svg {
    width: 17px;
    fill: var(--ink);
  }
  .buttons .main svg {
    width: 23px;
  }
  .time {
    display: flex;
    align-items: center;
    gap: 9px;
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  input {
    flex: 1;
    height: 14px;
    min-width: 0;
    margin: 0;
    appearance: none;
    background: none;
  }
  input::-webkit-slider-runnable-track {
    height: 5px;
    border-radius: 3px;
    background: linear-gradient(90deg, var(--ink) var(--done), rgb(from var(--ink) r g b / 0.22) var(--done));
    transition: height 140ms ease;
  }
  input:enabled:hover::-webkit-slider-runnable-track {
    height: 9px;
    border-radius: 5px;
  }
  input::-webkit-slider-thumb {
    width: 1px;
    height: 9px;
    appearance: none;
    opacity: 0;
  }
</style>
