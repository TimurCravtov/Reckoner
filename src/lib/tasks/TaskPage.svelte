<script lang="ts">
  // The task manager: what runs, how much it takes, and a way to end it.
  import { SvelteMap, SvelteSet } from 'svelte/reactivity'
  import { slide } from 'svelte/transition'
  import { endTasks, lookAtTasks, program, type Task, type Tasks } from '../backend/tasks'
  import { showMenu } from '../explorer/actions.svelte'
  import { explorer } from '../explorer/explorer.svelte'
  import { size } from '../explorer/format'
  import { parent } from '../explorer/paths'
  import type { View } from '../explorer/view.svelte'
  import Dialog from '../ui/Dialog.svelte'
  import FileIcon from '../ui/FileIcon.svelte'
  import Icon from '../ui/Icon.svelte'
  import { time } from '../ui/motion'
  import { grouped, sorted, type Group, type SortKey } from './groups'
  import History from './History.svelte'

  let { view }: { view: View } = $props()

  /** Seconds between two looks, and how many are kept: two minutes. */
  const EVERY = 1.5
  const KEPT = 80
  const COLUMNS: [SortKey, string][] = [['name', 'Name'], ['cpu', 'CPU'], ['memory', 'Memory'], ['disk', 'Disk']]

  let seen = $state.raw<Tasks | null>(null)
  let past = $state.raw<{ cpu: number; memory: number }[]>([])
  let error = $state('')
  let key = $state<SortKey>('memory')
  let ascending = $state(false)
  let chosen = $state<string | null>(null)
  let ending = $state.raw<{ name: string; tasks: Task[] } | null>(null)
  let paused = $state(false)
  /** Ctrl is down, which holds the list still, as in Windows' own task manager. */
  let held = $state(false)
  const still = $derived(paused || held)
  const open = new SvelteSet<string>()
  const programs = new SvelteMap<string, { name: string; icon: string }>()
  const asked = new Set<string>()

  const nameOf = (group: Group) => (group.path && programs.get(group.path)?.name) || group.name.replace(/\.exe$/i, '')
  const groups = $derived.by(() => {
    const query = view.query.trim().toLowerCase()
    const all = grouped(seen?.tasks ?? []).filter((g) => `${nameOf(g)} ${g.name}`.toLowerCase().includes(query))
    return sorted(all, key, ascending, nameOf)
  })
  const picked = $derived(groups.find((g) => g.key === chosen))

  async function learn(tasks: Task[]) {
    for (const { path } of tasks) {
      if (!path || asked.has(path)) continue
      asked.add(path)
      const found = await program(path).catch(() => null)
      if (found) programs.set(path, { name: found.name, icon: URL.createObjectURL(new Blob([new Uint8Array(found.icon)], { type: 'image/png' })) })
    }
  }

  async function look(asked = false) {
    try {
      const now = await lookAtTasks()
      // Paused while it was on its way.
      if (still && !asked) return
      // The first look has nothing to compare with, so it cannot tell how busy anything is.
      if (seen) past = [...past, { cpu: now.cpu / 100, memory: now.memory / now.memory_total }].slice(-KEPT)
      seen = now
      learn(now.tasks)
    } catch (e) {
      error = String(e)
    }
  }

  $effect(() => {
    let gone = false
    let timer = 0
    const again = async (wait: number) => {
      // Nobody is looking while the window is minimized.
      if (!document.hidden && !(still && seen)) await look()
      if (!gone) timer = window.setTimeout(again, wait, EVERY * 1000)
    }
    again(400)
    return () => {
      gone = true
      clearTimeout(timer)
      for (const { icon } of programs.values()) URL.revokeObjectURL(icon)
    }
  })

  function sortBy(column: SortKey) {
    if (key === column) ascending = !ascending
    else [key, ascending] = [column, column === 'name']
  }

  const toggle = (group: Group) => open.delete(group.key) || open.add(group.key)

  const ask = (group: Group, tasks = group.tasks) => (ending = { name: nameOf(group), tasks })

  async function end() {
    const { tasks } = ending!
    ending = null
    error = ''
    await endTasks(tasks).catch((e) => (error = String(e)))
    look(true)
  }

  function menu(e: MouseEvent, group: Group, task?: Task) {
    e.preventDefault()
    e.stopPropagation()
    chosen = group.key
    showMenu(e, [
      { label: task ? `End this one (${task.pid})` : 'End task', hint: task ? undefined : 'Del', action: () => ask(group, task ? [task] : undefined) },
      { label: 'Show the program in its folder', disabled: !group.path, action: () => explorer.openTab(parent(group.path!) ?? undefined) },
    ])
  }

  function keydown(e: KeyboardEvent) {
    if (e.key === 'Control') held = true
    if (e.key === 'Delete' && picked && !ending && explorer.active === view && !(e.target instanceof HTMLInputElement)) ask(picked)
  }

  const percent = (value: number) => (value < 0.05 ? '0%' : `${value.toFixed(1)}%`)
  const speed = (bytes: number) => (bytes < 1024 ? '0' : `${size(bytes)}/s`)
  /** How much of a cell is tinted: more, the more of the computer it takes. */
  const tint = (share: number) => `${Math.round(Math.min(1, Math.sqrt(Math.max(0, share))) * 45)}%`
</script>

<!-- Ctrl may be let go in another window, which this one never hears of. -->
<svelte:window onkeydown={keydown} onkeyup={(e) => e.key === 'Control' && (held = false)} onblur={() => (held = false)} />

{#snippet numbers(of: { cpu: number; memory: number; disk: number })}
  <span class="number" style:--tint={tint(of.cpu / 100)}>{percent(of.cpu)}</span>
  <span class="number" style:--tint={tint(of.memory / seen!.memory_total)}>{size(of.memory)}</span>
  <span class="number" style:--tint={tint(of.disk / 2e8)}>{speed(of.disk)}</span>
{/snippet}

<div class="page">
  <div class="graphs">
    <History label="CPU" values={past.map((p) => p.cpu)} now={past.length ? `${Math.round(seen!.cpu)}%` : '…'} room={KEPT} every={EVERY} />
    <History
      label="Memory"
      values={past.map((p) => p.memory)}
      now={seen ? `${Math.round((seen.memory / seen.memory_total) * 100)}%` : '…'}
      note={seen ? `${size(seen.memory)} of ${size(seen.memory_total)}` : ''}
      room={KEPT}
      every={EVERY}
    />
  </div>
  {#if error}<p role="alert" transition:slide={{ duration: time(160) }}>{error}</p>{/if}

  <div class="table" role="grid">
    <div class="head line" role="row">
      {#each COLUMNS as [column, label] (column)}
        <button role="columnheader" class={{ number: column !== 'name' }} onclick={() => sortBy(column)}>
          {label}
          {#if key === column}<span class={['way', { down: !ascending }]}><Icon name="chevronUp" size={12} /></span>{/if}
        </button>
      {/each}
    </div>
    {#each groups as group (group.key)}
      <!-- svelte-ignore a11y_click_events_have_key_events (Delete is handled for the whole page) -->
      <div class={['line', { chosen: group.key === chosen }]} role="row" tabindex="-1" title={group.path ?? group.name} onclick={() => (chosen = group.key)} ondblclick={() => toggle(group)} oncontextmenu={(e) => menu(e, group)}>
        <span class="name">
          {#if group.tasks.length > 1}
            <button class={['more', { open: open.has(group.key) }]} aria-label="Show each" aria-expanded={open.has(group.key)} onclick={(e) => (e.stopPropagation(), toggle(group))}><Icon name="chevron" size={12} /></button>
          {:else}<span class="more"></span>{/if}
          {#if group.path && programs.has(group.path)}<img src={programs.get(group.path)!.icon} alt="" />{:else}<FileIcon kind="app" size={18} />{/if}
          <span class="text">{nameOf(group)}</span>
          {#if group.tasks.length > 1}<span class="count">{group.tasks.length}</span>{/if}
        </span>
        {@render numbers(group)}
      </div>
      {#if open.has(group.key) && group.tasks.length > 1}
        <div transition:slide={{ duration: time(160) }}>
          {#each group.tasks as task (`${task.pid} ${task.start}`)}
            <div class="line inner" role="row" tabindex="-1" oncontextmenu={(e) => menu(e, group, task)}>
              <span class="name"><span class="text">{task.name}</span> <span class="count">{task.pid}</span></span>
              {@render numbers(task)}
            </div>
          {/each}
        </div>
      {/if}
    {:else}
      <p class="empty">{seen ? 'No tasks match your search.' : 'Loading…'}</p>
    {/each}
  </div>

  <footer>
    <span>{groups.length} {groups.length === 1 ? 'program' : 'programs'} · {groups.reduce((sum, g) => sum + g.tasks.length, 0)} tasks{#if still}{' · '}<b>Paused{held && !paused ? ' while Ctrl is held' : ''}</b>{/if}</span>
    <button class="end" aria-pressed={paused} title="Stop updating the list. Holding Ctrl does it too" onclick={() => (paused = !paused)}>{paused ? 'Resume' : 'Pause'}</button>
    <button class="end" disabled={!picked} onclick={() => ask(picked!)}>End task</button>
  </footer>
</div>

{#if ending}
  <Dialog
    title="End {ending.name}?"
    text="{ending.tasks.length > 1 ? `All ${ending.tasks.length} of its tasks stop at once.` : 'It stops at once.'} What is not saved in it is lost."
    confirm="End task"
    onconfirm={end}
    oncancel={() => (ending = null)}
  />
{/if}

<style>
  .page {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }
  .graphs {
    display: flex;
    flex: none;
    gap: 10px;
    padding: 14px 14px 12px;
  }
  .table {
    flex: 1;
    min-height: 0;
    overflow: auto;
    border-top: 1px solid var(--line);
  }
  .line {
    display: grid;
    grid-template-columns: minmax(120px, 1fr) 76px 92px 92px;
    align-items: center;
    height: 30px;
    outline: none;
  }
  .line:not(.head):hover {
    background: var(--hover);
  }
  .line.chosen {
    background: var(--selected);
  }
  .head {
    position: sticky;
    top: 0;
    z-index: 1;
    border-bottom: 1px solid var(--line);
    background: var(--bg);
  }
  .head button {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    padding: 0 14px;
    border-radius: 0;
    color: var(--muted);
  }
  .head .number {
    justify-content: flex-end;
  }
  .way {
    display: grid;
    transition: rotate 200ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .way.down {
    rotate: 180deg;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 0 10px 0 6px;
  }
  .name img {
    width: 18px;
    height: 18px;
  }
  .name :global(svg) {
    flex: none;
  }
  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .inner .name {
    padding-left: 60px;
  }
  .inner,
  .count {
    color: var(--muted);
  }
  .count {
    font-size: 11px;
  }
  .more {
    display: grid;
    flex: none;
    width: 20px;
    height: 20px;
    min-width: 0;
    padding: 0;
    place-items: center;
    transition: rotate 160ms ease;
  }
  .more.open {
    rotate: 90deg;
  }
  .line:not(.head) .number {
    display: grid;
    align-content: center;
    height: 100%;
    padding: 0 14px;
    background: color-mix(in srgb, var(--accent) var(--tint), transparent);
    font-variant-numeric: tabular-nums;
    text-align: right;
    transition: background 400ms ease;
  }
  footer {
    display: flex;
    flex: none;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding: 0 8px 0 14px;
    border-top: 1px solid var(--line);
  }
  footer span {
    flex: 1;
  }
  footer b {
    color: var(--accent);
    font-weight: 600;
  }
  .end {
    height: 28px;
    padding: 0 14px;
    border-color: var(--line);
  }
  p[role='alert'] {
    margin: 0;
    padding: 0 14px 10px;
    color: var(--danger);
  }
  .empty {
    margin: 24px;
    color: var(--muted);
    text-align: center;
  }
  @container (max-width: 480px) {
    .graphs {
      flex-direction: column;
    }
  }
</style>
