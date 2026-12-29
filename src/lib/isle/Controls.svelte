<script lang="ts">
  // The tab with the computer's own controls. It shows what was asked for at once, and what is so when that is known.
  import type { Control, Device } from '../backend/device'
  import Icon from '../ui/Icon.svelte'

  interface Props {
    device: Device
    /** What was asked for and is not done yet. */
    wishes: Partial<Record<Control, number>>
    onset: (what: Control, to: number) => void
    /** The person wants another output. */
    onoutputs: () => void
    onsettings: (what: 'wifi' | 'bluetooth' | 'sound') => void
  }

  let { device, wishes, onset, onoutputs, onsettings }: Props = $props()

  const PICTURES = {
    wifi: 'M2.5 9.2a14 14 0 0 1 19 0M5.8 12.8a9.2 9.2 0 0 1 12.4 0M9 16.3a4.5 4.5 0 0 1 6 0M12 19.6v.1',
    bluetooth: 'M7 7.5l10 9-5 4.5V3l5 4.5-10 9',
    microphone: 'M12 3.5a2.8 2.8 0 0 0-2.8 2.8v5a2.8 2.8 0 0 0 5.6 0v-5A2.8 2.8 0 0 0 12 3.5zM5.8 11a6.2 6.2 0 0 0 12.4 0M12 17.2v3.3',
    sound: 'M4 9.5v5h3.3l4.7 4v-13l-4.7 4zM15.5 9a4.2 4.2 0 0 1 0 6M18 6.3a8 8 0 0 1 0 11.4',
    muted: 'M4 9.5v5h3.3l4.7 4v-13l-4.7 4zM16 9.8l4.6 4.6M20.6 9.8L16 14.4',
    brightness: 'M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2.8v1.9M12 19.3v1.9M2.8 12h1.9M19.3 12h1.9M5.5 5.5l1.3 1.3M17.2 17.2l1.3 1.3M5.5 18.5l1.3-1.3M17.2 6.8l1.3-1.3',
  }

  const is = (what: Control, now: boolean) => (what in wishes ? !!wishes[what] : now)
  const muted = $derived(is('muted', device.muted))
  const volume = $derived(wishes.volume ?? device.volume ?? 0)
  const output = $derived(device.outputs.find((o) => o.current)?.name.replace(/ \(.*/, '') ?? 'Output')

  function setVolume(to: number) {
    onset('volume', to)
    if (muted && to > 0) onset('muted', 0)
  }
</script>

{#snippet picture(path: string)}<svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>{/snippet}

{#snippet tile(what: 'wifi' | 'bluetooth' | 'microphone', label: string, on: boolean, note: string)}
  <div class={['tile', { on }]}>
    <button class="switch" role="switch" aria-checked={on} aria-label={label} onclick={() => onset(what, on ? 0 : 1)}>
      <span class="round">{@render picture(PICTURES[what])}</span>
      <b>{label}</b>
      <small title={note}>{note}</small>
    </button>
    {#if what !== 'microphone'}
      <button class="more" title="Open in Windows" aria-label="{label}: open in Windows" onclick={() => onsettings(what)}><Icon name="chevron" size={13} /></button>
    {/if}
  </div>
{/snippet}

{#snippet slider(label: string, value: number, set: (to: number) => void)}
  <input type="range" aria-label={label} min="0" max="100" {value} style:--done="{value}%" oninput={(e) => set(e.currentTarget.valueAsNumber)} />
{/snippet}

<div class="tiles">
  {#if device.wifi}
    {const on = $derived(is('wifi', device.wifi.on))}
    {@render tile('wifi', 'Wi-Fi', on, on ? device.wifi.name || 'Not connected' : 'Off')}
  {/if}
  {#if device.bluetooth}
    {const on = $derived(is('bluetooth', device.bluetooth.on))}
    {@render tile('bluetooth', 'Bluetooth', on, on ? 'On' : 'Off')}
  {/if}
  {#if device.microphone !== null}
    {const on = $derived(is('microphone', device.microphone))}
    {@render tile('microphone', 'Microphone', on, on ? 'On' : 'Muted')}
  {/if}
</div>

{#if device.volume !== null}
  <div class="line">
    <button class={['round', { off: muted }]} title={muted ? 'Unmute' : 'Mute'} aria-label="Mute" aria-pressed={muted} onclick={() => onset('muted', muted ? 0 : 1)}>{@render picture(PICTURES[muted ? 'muted' : 'sound'])}</button>
    <span class={['bar', { quiet: muted }]}>{@render slider('Volume', volume, setVolume)}</span>
    <button class="output" title="Choose where sound comes out" onclick={onoutputs}><span>{output}</span><Icon name="chevron" size={12} /></button>
  </div>
{/if}
{#if device.brightness !== null}
  <div class="line">
    <span class="round">{@render picture(PICTURES.brightness)}</span>
    <span class="bar">{@render slider('Brightness', wishes.brightness ?? device.brightness, (to) => onset('brightness', to))}</span>
  </div>
{/if}

<style>
  svg {
    width: 15px;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.9;
  }
  .tiles {
    display: flex;
    flex: 1;
    gap: 6px;
  }
  .tile {
    position: relative;
    flex: 1;
    min-width: 0;
    border-radius: 13px;
    background: rgb(from var(--ink) r g b / 0.08);
    transition: background 200ms ease, scale 220ms cubic-bezier(0.3, 1.8, 0.5, 1);
  }
  .tile:hover {
    background: rgb(from var(--ink) r g b / 0.13);
  }
  .tile:has(.switch:active) {
    scale: 0.95;
  }
  .switch {
    display: grid;
    width: 100%;
    height: 100%;
    padding: 6px 9px;
    border-radius: inherit;
    background: none;
    align-content: space-between;
    justify-items: start;
    text-align: left;
  }
  .switch:enabled:hover {
    background: none;
  }
  .switch > :not(.round) {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  b {
    margin-top: 3px;
    font-size: 12px;
    font-weight: 600;
    line-height: 15px;
  }
  small {
    color: var(--faint);
    font-size: 11px;
    line-height: 14px;
  }
  .round {
    display: grid;
    flex: none;
    width: 24px;
    height: 24px;
    padding: 0;
    border-radius: 50%;
    background: rgb(from var(--ink) r g b / 0.12);
    color: var(--soft);
    place-items: center;
    transition: background 200ms ease, color 200ms ease;
  }
  .on .round {
    background: var(--tint);
    color: var(--on-tint);
  }
  .round.off {
    color: #ff8a7d;
  }
  .more {
    position: absolute;
    top: 6px;
    right: 6px;
    display: grid;
    width: 24px;
    height: 24px;
    padding: 0;
    border-radius: 9px;
    color: var(--faint);
    place-items: center;
  }
  .more:enabled:hover,
  .output:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.16);
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 24px;
  }
  .bar {
    display: flex;
    flex: 1;
    transition: opacity 200ms ease;
  }
  .bar.quiet {
    opacity: 0.4;
  }
  .output {
    display: flex;
    align-items: center;
    gap: 4px;
    max-width: 108px;
    height: 22px;
    padding: 0 5px 0 9px;
    border-radius: 11px;
    background: rgb(from var(--ink) r g b / 0.08);
    color: var(--soft);
    font-size: 11px;
  }
  .output span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  input {
    width: 100%;
    height: 22px;
    margin: 0;
    appearance: none;
    background: none;
  }
  input::-webkit-slider-runnable-track {
    height: 10px;
    border-radius: 5px;
    background: linear-gradient(90deg, var(--ink) var(--done), rgb(from var(--ink) r g b / 0.18) var(--done));
    transition: height 140ms ease;
  }
  input:hover::-webkit-slider-runnable-track {
    height: 14px;
    border-radius: 7px;
  }
  input::-webkit-slider-thumb {
    width: 1px;
    height: 14px;
    appearance: none;
    opacity: 0;
  }
</style>
