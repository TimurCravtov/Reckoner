<script lang="ts">
  // The window with the island's settings. The island itself follows at once, wherever it is.
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import { flip } from 'svelte/animate'
  import { turnIsle } from '../backend/isle'
  import Switch from '../settings/Switch.svelte'
  import Icon from '../ui/Icon.svelte'
  import { moved, reorder } from '../ui/reorder'
  import { holdEditing, restyle, style } from './chosen.svelte'
  import { inkOn, LIMITS, tabsOf, USUAL, type Tab } from './style'
  import { ICONS } from './icons'
  import { MOST, type OwnId } from './own'
  import TabBuilder from './TabBuilder.svelte'
  import { about } from './tabs'
  import { followIsland, island } from './there.svelte'

  const BACKGROUNDS = [USUAL.background, '#141414', '#262626', '#101a26', '#12211a', '#241318', '#1d1530', '#f2f2f2']
  const ACCENTS = [USUAL.accent, '#ffffff', '#60cdff', '#7ee0a8', '#ffd166', '#ff9e6d', '#ff8fa8', '#c5a3ff']

  const win = getCurrentWindow()
  let animations = $state(true)

  // These two are kept by Reckoner's own window. Its settings are only read here, as two windows that write them would
  // undo what the other did.
  function follow() {
    let own: { theme?: string; animations?: boolean } = {}
    try {
      own = JSON.parse(localStorage.getItem('settings') ?? '{}')
    } catch {}
    animations = own.animations !== false
    document.documentElement.dataset.theme = own.theme ?? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')
    document.documentElement.classList.toggle('still', !animations)
  }
  follow()

  onMount(followIsland)
  onMount(holdEditing)

  // Tabs are more than looks: what the person made is not thrown away with them.
  const { tabs: _tabs, hidden: _hidden, own: _own, ...LOOK } = USUAL
  const usual = $derived((Object.keys(LOOK) as (keyof typeof LOOK)[]).every((key) => style[key] === LOOK[key]))

  /** The tab that is being made or changed. */
  let building = $state<OwnId | null>(null)
  const built = $derived(style.own.find((tab) => tab.id === building))

  function create() {
    const id: OwnId = `own-${Date.now().toString(36)}`
    restyle({ own: [...style.own, { id, name: '', icon: 'star', widgets: [], note: '' }], tabs: [...style.tabs, id] })
    building = id
  }

  const move = (from: number, to: number) => restyle({ tabs: moved(style.tabs, from, to) })
  const toggle = (tab: Tab) => restyle({ hidden: style.hidden.includes(tab) ? style.hidden.filter((t) => t !== tab) : [...style.hidden, tab] })
</script>

<svelte:window onstorage={follow} onkeydown={(e) => e.key === 'Escape' && win.close()} oncontextmenu={(e) => e.preventDefault()} />

{#snippet slider(what: keyof typeof LIMITS, label: string, note: string, shown: string, disabled = false)}
  {const [least, most, step] = $derived(LIMITS[what])}
  <label class="box">
    <span class="head"><span>{label}</span><output>{shown}</output></span>
    <small>{note}</small>
    <input
      type="range"
      {disabled}
      min={least}
      max={most}
      {step}
      value={style[what]}
      style:--done="{((style[what] - least) / (most - least)) * 100}%"
      oninput={(e) => restyle({ [what]: e.currentTarget.valueAsNumber })}
    />
  </label>
{/snippet}

{#snippet colours(what: 'background' | 'accent', label: string, note: string, choices: string[])}
  <div class="box" role="group" aria-label={label}>
    <span class="head"><span>{label}</span></span>
    <small>{note}</small>
    <div class="colours">
      {#each choices as colour (colour)}
        <button class="colour" title={colour} aria-label={colour} aria-pressed={style[what] === colour} style:--colour={colour} onclick={() => restyle({ [what]: colour })}></button>
      {/each}
      <label class={['colour', 'any', { own: !choices.includes(style[what]) }]} title="Another colour" style:--colour={style[what]}>
        <input type="color" aria-label="{label}: another" value={style[what]} oninput={(e) => restyle({ [what]: e.currentTarget.value })} />
      </label>
    </div>
  </div>
{/snippet}

<header data-tauri-drag-region>
  <span data-tauri-drag-region>Island settings</span>
  <button title="Close" aria-label="Close" onclick={() => win.close()}><Icon name="close" /></button>
</header>

<main>
  {#if built}
  <TabBuilder tab={built} ondone={() => (building = null)} />
  {:else}
  {#if island.on !== null}
    <Switch label="Show the island" note="Drag it to any edge of any screen" on={island.on} onclick={() => turnIsle(!island.on)} />
  {/if}

  <h2>Tabs</h2>
  <p>It opens on the first one. Drag them, or use the arrows, to change their order.</p>
  {#each style.tabs as tab, at (tab)}
    {const on = $derived(!style.hidden.includes(tab))}
    {const { name, note, icon } = $derived(about(tab, style.own))}
    {const mine = $derived(style.own.find(({ id }) => id === tab))}
    <div class="tab" {@attach reorder('isle-tab', at, move)} animate:flip={{ duration: animations ? 220 : 0 }}>
      <svg viewBox="0 0 24 24"><path d={icon} /></svg>
      <Switch label={name} {note} {on} disabled={on && tabsOf(style).length === 1} onclick={() => toggle(tab)} />
      {#if mine}<button class="edit" title="Change this tab" aria-label="Change {name}" onclick={() => (building = mine.id)}><svg viewBox="0 0 24 24"><path d={ICONS.pencil} /></svg></button>{/if}
      <span class="arrows">
        <button title="Move up" aria-label="Move {name} up" disabled={!at} onclick={() => move(at, at - 1)}><Icon name="chevronUp" size={13} /></button>
        <button title="Move down" aria-label="Move {name} down" disabled={at === style.tabs.length - 1} onclick={() => move(at, at + 1)}><Icon name="chevronDown" size={13} /></button>
      </span>
    </div>
  {/each}
  <button class="reset new" disabled={style.own.length >= MOST} title={style.own.length >= MOST ? `You can make ${MOST} of your own` : undefined} onclick={create}><Icon name="plus" size={13} /> New tab</button>

  <h2>Background</h2>
  {@render colours('background', 'Background colour', 'Text turns dark on a light one', BACKGROUNDS)}
  {@render slider('transparency', 'Transparency', 'How much of what is behind it shows through', `${style.transparency}%`)}
  {@render slider('cover', 'Colours of the cover', 'How strongly the cover of the song tints it while it is open', style.cover ? `${style.cover}%` : 'Off')}
  {const light = $derived(inkOn(style.background) !== '#ffffff')}
  {@render slider(
    'darken',
    'Darken bright covers',
    light ? 'Only for a dark background' : style.cover ? 'More keeps the island darker. Dark covers stay as they are' : 'Turn up the colours of the cover to use this',
    style.darken ? `${style.darken}%` : 'Off',
    light || !style.cover,
  )}

  <h2>Look</h2>
  {@render colours('accent', 'Accent colour', 'For the logo, the music bars and what is turned on', ACCENTS)}
  {@render slider('size', 'Size', 'Of the whole island, open and closed', `${style.size}%`)}

  <h2>Apps</h2>
  {@render slider('apps', 'Number of apps', 'The most it shows in a line. Choose which with the + on the island', String(style.apps))}

  <h2>While it is closed</h2>
  <Switch label="Date" note="Beside the time" on={style.date} onclick={() => restyle({ date: !style.date })} />
  <Switch label="Music" note="The song in place of the time, while something plays" on={style.music} onclick={() => restyle({ music: !style.music })} />
  <Switch label="New songs" note="It grows for a moment when another song begins" on={style.songs && style.music} disabled={!style.music} onclick={() => restyle({ songs: !style.songs })} />

  <h2>Motion</h2>
  <Switch
    label="Splash"
    note={animations ? 'Drops fly when it lands on an edge or is removed' : "Turn on animations in Reckoner's settings to use this"}
    on={style.splash && animations}
    disabled={!animations}
    onclick={() => restyle({ splash: !style.splash })}
  />

  <button class="reset" disabled={usual} onclick={() => restyle(LOOK)}>Back to the usual look</button>
  {/if}
</main>

<style>
  header {
    display: flex;
    flex: none;
    align-items: center;
    height: 38px;
    padding-left: 18px;
    font-weight: 600;
  }
  header span {
    flex: 1;
  }
  header button {
    display: grid;
    width: 46px;
    height: 100%;
    padding: 0;
    border: none;
    border-radius: 0;
    place-items: center;
  }
  header button:enabled:hover {
    background: #c42b1c;
    color: #fff;
  }
  main {
    flex: 1;
    min-height: 0;
    padding: 8px 18px 18px;
    overflow: auto;
    border-top: 1px solid var(--line);
    background: var(--bg);
  }
  h2 {
    margin: 16px 0 6px;
    font-size: 13px;
    font-weight: 600;
  }
  p {
    margin: 0 0 6px;
    color: var(--muted);
    font-size: 11px;
  }
  .tab {
    display: flex;
    align-items: center;
    margin-bottom: 4px;
    padding: 0 6px 0 14px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--panel);
    cursor: grab;
  }
  .tab:global([data-over]) {
    border-color: var(--accent);
  }
  .edit svg,
  .tab > svg {
    flex: none;
    width: 17px;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }
  /* The switch is a box of its own elsewhere. */
  .tab > :global(button) {
    margin: 0;
    border: none;
    background: none;
  }
  .tab > .edit {
    display: grid;
    flex: none;
    width: 28px;
    height: 28px;
    padding: 0;
    place-items: center;
  }
  .tab > .edit:enabled:hover {
    background: var(--hover);
  }
  .arrows {
    display: grid;
    flex: none;
  }
  .arrows button {
    display: grid;
    width: 24px;
    height: 20px;
    padding: 0;
    border: none;
    background: none;
    place-items: center;
  }
  .arrows button:enabled:hover {
    background: var(--hover);
  }
  .box {
    display: grid;
    gap: 2px;
    margin-bottom: 4px;
    padding: 9px 14px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--panel);
  }
  .head {
    display: flex;
    justify-content: space-between;
  }
  output {
    font-variant-numeric: tabular-nums;
  }
  small {
    color: var(--muted);
    font-size: 11px;
  }
  input[type='range'] {
    width: 100%;
    height: 20px;
    margin: 4px 0 0;
    appearance: none;
    background: none;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(90deg, var(--accent) var(--done), var(--selected-line) var(--done));
  }
  input[type='range']::-webkit-slider-thumb {
    width: 16px;
    height: 16px;
    margin-top: -6px;
    border: 4px solid var(--field);
    border-radius: 50%;
    appearance: none;
    background: var(--accent);
    box-shadow: 0 0 0 1px var(--selected-line);
    transition: border-width 120ms ease;
  }
  input[type='range']:hover::-webkit-slider-thumb {
    border-width: 3px;
  }
  .box:has(input:disabled) {
    opacity: 0.5;
  }
  .colours {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    padding: 8px 2px 4px;
  }
  .colour {
    position: relative;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--selected-line);
    border-radius: 50%;
    background: var(--colour);
  }
  .colour:enabled:hover {
    background: var(--colour);
    scale: 1.1;
  }
  .colour[aria-pressed='true'],
  .own {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  .any:not(.own) {
    background: conic-gradient(#ff8fa8, #ffd166, #7ee0a8, #60cdff, #c5a3ff, #ff8fa8);
  }
  .any input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
  }
  .reset {
    height: 32px;
    margin-top: 16px;
    padding: 0 14px;
    border-color: var(--line);
    background: var(--panel);
  }
  .new {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
</style>
