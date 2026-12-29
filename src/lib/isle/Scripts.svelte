<script lang="ts">
  // The tab with the person's own scripts. A click runs one.
  import Icon from '../ui/Icon.svelte'

  interface Props {
    paths: string[]
    /** Narrow: only their names. */
    brief?: boolean
    onrun: (path: string) => void
    onremove: (path: string) => void
    onadd: () => void
  }

  let { paths, brief = false, onrun, onremove, onadd }: Props = $props()

  const scripts = $derived(
    paths.map((path) => {
      const [name = '', folder = ''] = path.split(/[\\/]/).reverse()
      return { path, folder, name: name.replace(/\.\w+$/, ''), kind: /\w+$/.exec(name)?.[0].toLowerCase() ?? '' }
    }),
  )
</script>

<div class="scripts">
  {#if scripts.length}
    <div class="list">
      {#each scripts as { path, name, folder, kind } (path)}
        <div class="line">
          <button class="run" title="Run {path}" onclick={() => onrun(path)}>
            <span class="kind">{kind}</span>
            <span class="name">{name}</span>
            {#if !brief}<small>{folder}</small>{/if}
          </button>
          <button class="remove" title="Take it off this list" aria-label="Take {name} off this list" onclick={() => onremove(path)}><Icon name="close" size={13} /></button>
        </div>
      {/each}
    </div>
  {/if}
  <button class="add" onclick={onadd}><span class="kind">+</span> {scripts.length || brief ? 'Add scripts' : 'Add Go, Python or Bash scripts'}</button>
</div>

<style>
  .scripts {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    margin: 0 -6px;
  }
  .list {
    min-height: 0;
    overflow: auto;
    scrollbar-color: rgb(from var(--ink) r g b / 0.3) transparent;
    scrollbar-width: thin;
  }
  .line {
    position: relative;
  }
  .run,
  .add {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    height: 30px;
    padding: 0 6px;
    border-radius: 9px;
    text-align: left;
  }
  .line:hover .run,
  .add:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.1);
  }
  .line:hover .run {
    padding-right: 34px;
  }
  .kind {
    display: grid;
    flex: none;
    width: 24px;
    height: 20px;
    border-radius: 6px;
    background: rgb(from var(--ink) r g b / 0.12);
    color: var(--soft);
    font-size: 10px;
    font-weight: 600;
    place-items: center;
  }
  .name,
  small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    flex: 1;
  }
  small {
    max-width: 40%;
    color: var(--faint);
    font-size: 11px;
  }
  .add {
    flex: none;
    color: var(--faint);
  }
  .add .kind {
    font-size: 14px;
  }
  .remove {
    position: absolute;
    top: 4px;
    right: 5px;
    display: grid;
    width: 22px;
    height: 22px;
    padding: 0;
    color: var(--faint);
    opacity: 0;
    place-items: center;
  }
  .line:hover .remove,
  .remove:focus-visible {
    opacity: 1;
  }
  .remove:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.16);
    color: var(--ink);
  }
</style>
