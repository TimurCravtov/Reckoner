<script lang="ts">
  // The tab with the computer's own controls. It shows what was asked for at once, and what is so when that is known.
  import type { Control, Device } from '../backend/device'
  import Icon from '../ui/Icon.svelte'
  import Level from './Level.svelte'
  import { PICTURES } from './pictures'
  import Tile from './Tile.svelte'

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

<div class="tiles">
  {#if device.wifi}
    {const on = $derived(is('wifi', device.wifi.on))}
    <Tile label="Wi-Fi" picture={PICTURES.wifi} {on} note={on ? device.wifi.name || 'Not connected' : 'Off'} onclick={() => onset('wifi', on ? 0 : 1)} onmore={() => onsettings('wifi')} />
  {/if}
  {#if device.bluetooth}
    {const on = $derived(is('bluetooth', device.bluetooth.on))}
    <Tile label="Bluetooth" picture={PICTURES.bluetooth} {on} note={on ? 'On' : 'Off'} onclick={() => onset('bluetooth', on ? 0 : 1)} onmore={() => onsettings('bluetooth')} />
  {/if}
  {#if device.microphone !== null}
    {const on = $derived(is('microphone', device.microphone))}
    <Tile label="Microphone" picture={PICTURES.microphone} {on} note={on ? 'On' : 'Muted'} onclick={() => onset('microphone', on ? 0 : 1)} />
  {/if}
</div>

{#if device.volume !== null}
  <div class="line">
    <button class={['round', { off: muted }]} title={muted ? 'Unmute' : 'Mute'} aria-label="Mute" aria-pressed={muted} onclick={() => onset('muted', muted ? 0 : 1)}>{@render picture(PICTURES[muted ? 'muted' : 'sound'])}</button>
    <span class={['bar', { quiet: muted }]}><Level label="Volume" value={volume} onset={setVolume} /></span>
    <button class="output" title="Choose where sound comes out" onclick={onoutputs}><span>{output}</span><Icon name="chevron" size={12} /></button>
  </div>
{/if}
{#if device.brightness !== null}
  <div class="line">
    <span class="round">{@render picture(PICTURES.brightness)}</span>
    <span class="bar"><Level label="Brightness" value={wishes.brightness ?? device.brightness} onset={(to) => onset('brightness', to)} /></span>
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
  .round.off {
    color: #ff8a7d;
  }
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
</style>
