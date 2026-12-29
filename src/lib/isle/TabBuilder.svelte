<script lang="ts">
  // Where the person makes a tab of their own. The island shows it meanwhile.
  import { onMount } from 'svelte'
  import Icon from '../ui/Icon.svelte'
  import Board from './Board.svelte'
  import { changeOwn, restyle, showTab, style } from './chosen.svelte'
  import { ICONS, type IconId } from './icons'
  import { add, ALL, has, LONGEST, WIDGETS, type OwnTab } from './own'

  interface Props {
    tab: OwnTab
    ondone: () => void
  }

  let { tab, ondone }: Props = $props()

  const others = $derived(ALL.filter((widget) => !has(tab.widgets, widget)))
  const full = $derived(!others.some((widget) => add(tab.widgets, widget)))
  let sure = $state(false)

  const change = (to: Partial<OwnTab>) => changeOwn(tab.id, to)

  function remove() {
    if (!sure) return (sure = true)
    // Gone from the list, it is not to be asked any more.
    const { id } = tab
    const without = <T,>(tabs: T[]) => tabs.filter((each) => each !== (id as T))
    const hidden = without(style.hidden)
    const tabs = without(style.tabs)
    // Had it been the only one shown, there would be none.
    restyle({ own: style.own.filter((each) => each.id !== id), tabs, hidden: hidden.length < tabs.length ? hidden : hidden.filter((each) => each !== tabs[0]) })
    ondone()
  }

  let top: HTMLButtonElement
  onMount(() => {
    top.scrollIntoView({ block: 'end' })
    showTab(tab.id)
  })
</script>

<button class="back" bind:this={top} onclick={ondone}><Icon name="chevronLeft" size={14} /> All settings</button>

<h2>Name</h2>
<input class="name" aria-label="Name" placeholder="My tab" maxlength={LONGEST.name} value={tab.name} oninput={(e) => change({ name: e.currentTarget.value })} />

<h2>Icon</h2>
<div class="icons" role="group" aria-label="Icon">
  {#each Object.entries(ICONS) as [id, path] (id)}
    <button title={id} aria-label={id} aria-pressed={tab.icon === id} onclick={() => change({ icon: id as IconId })}><svg viewBox="0 0 24 24"><path d={path} /></svg></button>
  {/each}
</div>

<h2>Widgets</h2>
<p>{full ? 'It is full: remove one to add another.' : tab.widgets.length ? 'Drag them to other squares, here or on the island.' : 'Add some from the list below.'} The island shows the tab as you make it.</p>
<div class="layout">
  <Board places={tab.widgets} gap={5} squares onmove={(widgets) => change({ widgets })}>
    {#snippet item(widget)}
      <div class="widget">
        <span>{WIDGETS[widget].name}</span>
        <button title="Remove" aria-label="Remove {WIDGETS[widget].name}" onclick={() => change({ widgets: tab.widgets.filter((each) => each.widget !== widget) })}><Icon name="close" size={12} /></button>
      </div>
    {/snippet}
  </Board>
</div>
<div class="choices" role="group" aria-label="Add a widget">
  {#each others as widget (widget)}
    {const room = $derived(add(tab.widgets, widget))}
    {const [width, height] = $derived(WIDGETS[widget].size)}
    <button disabled={!room} title={room ? `Takes ${width} by ${height}` : 'No room for it'} onclick={() => room && change({ widgets: room })}><Icon name="plus" size={12} /> {WIDGETS[widget].name}</button>
  {/each}
</div>

{#if has(tab.widgets, 'note')}
  <h2>Note</h2>
  <textarea rows="3" aria-label="Note" maxlength={LONGEST.note} placeholder="What the note says" value={tab.note} oninput={(e) => change({ note: e.currentTarget.value })}></textarea>
{/if}

<div class="end">
  <button class="done" onclick={ondone}>Done</button>
  <button class={{ sure }} onclick={remove} onblur={() => (sure = false)}>{sure ? 'Click again to delete' : 'Delete this tab'}</button>
</div>

<style>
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
  .back {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 28px;
    margin-left: -8px;
    color: var(--muted);
  }
  .name,
  textarea {
    width: 100%;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--field);
    color: inherit;
    font: inherit;
  }
  .name {
    height: 32px;
  }
  textarea {
    padding: 7px 10px;
    resize: vertical;
    user-select: text;
  }
  .name:focus,
  textarea:focus {
    border-color: var(--accent);
    outline: none;
  }
  .icons {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(38px, 1fr));
    gap: 4px;
  }
  .icons button {
    display: grid;
    height: 34px;
    padding: 0;
    border-color: var(--line);
    background: var(--panel);
    place-items: center;
  }
  .icons button[aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }
  svg {
    width: 18px;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }
  .layout {
    height: 127px;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--panel);
  }
  .widget {
    position: relative;
    display: grid;
    min-width: 0;
    padding: 0 6px;
    border: 1px solid var(--selected-line);
    border-radius: 7px;
    background: var(--selected);
    font-size: 12px;
    place-items: center;
  }
  .widget span {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .widget button {
    position: absolute;
    top: 2px;
    right: 2px;
    display: grid;
    width: 18px;
    height: 18px;
    padding: 0;
    color: var(--muted);
    place-items: center;
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-top: 8px;
  }
  .choices button {
    display: flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding: 0 11px 0 8px;
    border-color: var(--line);
    border-radius: 14px;
    background: var(--panel);
  }
  .end {
    display: flex;
    justify-content: space-between;
    margin-top: 20px;
  }
  .end button {
    height: 32px;
    padding: 0 14px;
    border-color: var(--line);
    background: var(--panel);
  }
  .end .done {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }
  .end .sure {
    border-color: #c42b1c;
    background: #c42b1c;
    color: #fff;
  }
</style>
