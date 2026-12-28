<script lang="ts">
  // One pane is complete: its tabs, its address, its buttons and its list. All of them are for the folder below them.
  import { isAndroid } from '../platform/platform'
  import CommandBar from './CommandBar.svelte'
  import { explorer } from './explorer.svelte'
  import FileList from './FileList.svelte'
  import NavRow from './NavRow.svelte'
  import StatusBar from './StatusBar.svelte'
  import TabStrip from './TabStrip.svelte'
  import type { View } from './view.svelte'

  interface Props {
    tabs: View[]
    view: View
    active: boolean
    split: boolean
    corner: boolean
  }

  let { tabs, view, active, split, corner }: Props = $props()

  const use = () => active || explorer.pick(view.id)
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class={['pane', { active, split }]} onpointerdowncapture={use} onfocusin={use}>
  <TabStrip {tabs} shown={view} {split} corner={corner && !isAndroid} />
  <div class="body">
    {#key view.id}
      <NavRow {view} />
      <CommandBar {view} />
      {#if view.error}<p role="alert">{view.error}</p>{/if}
      <FileList {view} />
      <StatusBar {view} />
    {/key}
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
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--bg);
    box-shadow: var(--shadow);
  }
  /* With more than one, the pane the sidebar and the keys go to stands out. */
  .split.active .body {
    border-color: var(--accent);
  }
  p {
    flex: none;
    margin: 0;
    padding: 8px 14px;
    border-bottom: 1px solid var(--line);
    color: var(--danger);
  }
</style>
