<script lang="ts">
  // One pane is complete: its tabs, its address, its buttons and its list. All of them are for the folder below them.
  import { cubicOut } from 'svelte/easing'
  import { fly, slide } from 'svelte/transition'
  import { isAndroid } from '../platform/platform'
  import SettingsPage from '../settings/SettingsPage.svelte'
  import TaskPage from '../tasks/TaskPage.svelte'
  import { pop, time } from '../ui/motion'
  import CommandBar from './CommandBar.svelte'
  import { explorer } from './explorer.svelte'
  import FileList from './FileList.svelte'
  import NavRow from './NavRow.svelte'
  import { grouped, isPage, PC, SETTINGS, TASKS } from './places'
  import StartPage from './StartPage.svelte'
  import StatusBar from './StatusBar.svelte'
  import TabStrip from './TabStrip.svelte'
  import { tabDrag } from './tabDrag.svelte'
  import type { View } from './view.svelte'

  interface Props {
    /** Its place among the panes. */
    index: number
    tabs: View[]
    view: View
    active: boolean
    split: boolean
    corner: boolean
  }

  let { index, tabs, view, active, split, corner }: Props = $props()

  /** The part of the pane a dragged tab would take. */
  const zone = $derived(tabDrag.drop && 'side' in tabDrag.drop && tabDrag.drop.pane === index ? tabDrag.drop.side : null)

  // From Home the person's own folders are searched first, and then all the rest; from a folder, what is inside it.
  const roots = $derived.by(() => {
    const { folders, drives, clouds } = grouped(explorer.places)
    const paths = (places: typeof folders) => places.map((place) => place.path)
    if (!isPage(view.path)) return [[view.path]]
    return view.path === PC ? [paths([...drives, ...clouds])] : [paths([...folders, ...clouds]), paths(drives)]
  })
  $effect(() => view.find(roots))

  const use = () => active || explorer.pick(view.id)
</script>

<!-- It has its full width at once and only slides in: a width that grew would shake the icons beside it. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class={['pane', { active, split }]} data-pane={index} in:fly|global={{ x: split ? 60 : 0, duration: time(240), easing: cubicOut }} onpointerdowncapture={use} onfocusin={use}>
  <TabStrip pane={index} {tabs} shown={view} {split} corner={corner && !isAndroid} />
  <div class="body">
    {#key view.id}
      <NavRow {view} />
      {#if !isPage(view.path) || view.finding}<CommandBar {view} />{/if}
      {#if view.error}<p role="alert" transition:slide={{ duration: time(160) }}>{view.error}</p>{/if}
      {#if view.path === TASKS}
        <TaskPage {view} />
      {:else if view.path === SETTINGS}
        <SettingsPage />
      {:else if isPage(view.path) && !view.finding}
        <StartPage {view} />
      {:else}
        <FileList {view} />
        <StatusBar {view} />
      {/if}
    {/key}
    {#if zone}<div class={['zone', zone]} transition:pop></div>{/if}
  </div>
</section>

<style>
  .pane {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    container: pane / inline-size;
  }
  .body {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--bg);
    box-shadow: var(--shadow);
    transition: border-color 160ms ease;
  }
  /* With more than one, the pane the sidebar and the keys go to stands out. */
  .split.active .body {
    border-color: var(--accent);
  }
  .zone {
    position: absolute;
    inset: 6px;
    z-index: 3;
    border: 2px solid var(--accent);
    border-radius: 6px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    pointer-events: none;
    transition: inset 180ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .zone.left {
    right: calc(50% + 3px);
  }
  .zone.right {
    left: calc(50% + 3px);
  }
  p {
    flex: none;
    margin: 0;
    padding: 8px 14px;
    border-bottom: 1px solid var(--line);
    color: var(--danger);
  }
</style>
