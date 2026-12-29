<script lang="ts">
  // Something that is on or off.
  import Icon from '../ui/Icon.svelte'

  interface Props {
    label: string
    note: string
    /** The path of its icon. */
    picture: string
    on: boolean
    /** Small: the note only when it is pointed at. */
    brief?: boolean
    onclick: () => void
    /** Opens Windows' own page for it. */
    onmore?: () => void
  }

  let { label, note, picture, on, brief = false, onclick, onmore }: Props = $props()
</script>

<div class={['tile', { on, brief }]}>
  <button class="switch" role="switch" aria-checked={on} aria-label={label} title={brief ? `${label}: ${note}` : undefined} {onclick}>
    <span class="round"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={picture} /></svg></span>
    <b>{label}</b>
    {#if !brief}<small title={note}>{note}</small>{/if}
  </button>
  {#if onmore}
    <button class="more" title="Open in Windows" aria-label="{label}: open in Windows" onclick={onmore}><Icon name="chevron" size={13} /></button>
  {/if}
</div>

<style>
  svg {
    width: 15px;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.9;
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
  .more:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.16);
  }
  .brief .switch {
    padding: 8px 8px 7px;
  }
  .brief b {
    margin: 0;
    font-size: 11px;
  }
</style>
