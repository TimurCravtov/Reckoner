<script lang="ts">
  // Which icons places, folders and files have.
  import { isWindows } from '../platform/platform'
  import FileIcon, { type Kind } from '../ui/FileIcon.svelte'
  import { GROUPS, setOf, SETS, type GroupId, type SetId } from '../ui/iconSets'
  import { settings } from './settings.svelte'
  import Switch from './Switch.svelte'

  const SHOWN: Kind[] = ['home', 'folder', 'downloads', 'pictures', 'drive', 'image']
  const sets = Object.entries(SETS) as [SetId, string][]
  const groups = Object.entries(GROUPS) as [GroupId, (typeof GROUPS)[GroupId]][]

  let mixing = $state(Object.keys(settings.icons.mix).length > 0)
  const mixed = $derived(Object.values(settings.icons.mix).some((set) => set !== settings.icons.set))

  function turnMixing() {
    mixing = !mixing
    if (!mixing) settings.icons.mix = {}
  }

  function choose(group: GroupId, set: SetId) {
    const { [group]: _, ...others } = settings.icons.mix
    settings.icons.mix = set === settings.icons.set ? others : { ...others, [group]: set }
  }
</script>

<div class="sets" role="group" aria-label="Icon set">
  {#each sets as [set, name] (set)}
    <button aria-pressed={!mixed && settings.icons.set === set} onclick={() => (settings.icons = { set, mix: {} })}>
      <span class="icons">{#each SHOWN as kind (kind)}<FileIcon {kind} {set} size={24} />{/each}</span>
      <span>{name}</span>
    </button>
  {/each}
</div>
<Switch label="Mix them" note="Choose another set for Home, folders, drives and others" on={mixing} onclick={turnMixing} />
{#if mixing}
  <div class="mix">
    {#each groups as [group, { name, kinds }] (group)}
      <span id="mix-{group}">{name}</span>
      <div role="group" aria-labelledby="mix-{group}">
        {#each sets as [set, title] (set)}
          <button {title} aria-label={title} aria-pressed={setOf(kinds[0], settings.icons) === set} onclick={() => choose(group, set)}><FileIcon kind={kinds[0]} {set} size={20} /></button>
        {/each}
      </div>
    {/each}
  </div>
{/if}
{#if isWindows}
  <Switch label="App icons on files" note="Each file has the icon of the app that opens it on its corner" on={settings.appIcons} onclick={() => (settings.appIcons = !settings.appIcons)} />
{/if}

<style>
  .sets {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 6px;
    margin-bottom: 6px;
  }
  .sets button {
    display: grid;
    gap: 9px;
    padding: 12px 12px 9px;
    border-color: var(--line);
    background: var(--panel);
    justify-items: center;
  }
  .icons {
    display: flex;
    gap: 6px;
  }
  .sets [aria-pressed='true'],
  .mix [aria-pressed='true'] {
    border-color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  .mix {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 6px 14px;
    margin-bottom: 4px;
    padding: 10px 14px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--panel);
  }
  .mix > div {
    display: flex;
    gap: 4px;
  }
  .mix button {
    display: grid;
    width: 34px;
    height: 32px;
    padding: 0;
    place-items: center;
  }
</style>
