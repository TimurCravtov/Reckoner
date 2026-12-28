<script module lang="ts">
  export interface Item {
    label: string
    hint?: string
    checked?: boolean
    disabled?: boolean
    action: () => void
  }

  /** 'line' draws a separator. */
  export type Items = (Item | 'line')[]
</script>

<script lang="ts">
  import { onMount } from 'svelte'
  import Icon from './Icon.svelte'
  import { pop } from './motion'

  let { items, x, y, onclose }: { items: Items; x: number; y: number; onclose: () => void } = $props()

  let menu: HTMLDivElement
  let left = $state(0)
  let top = $state(0)

  onMount(() => {
    // Moved back inside the window if it would open past an edge.
    left = Math.max(4, Math.min(x, innerWidth - menu.offsetWidth - 4))
    top = Math.max(4, Math.min(y, innerHeight - menu.offsetHeight - 4))
    menu.focus()
  })

  function key(e: KeyboardEvent) {
    e.stopPropagation()
    if (e.key === 'Escape' || e.key === 'Tab') onclose()
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return
    e.preventDefault()
    const buttons = [...menu.querySelectorAll<HTMLButtonElement>('button:enabled')]
    const at = buttons.indexOf(document.activeElement as HTMLButtonElement)
    const next = at < 0 ? 0 : (at + (e.key === 'ArrowDown' ? 1 : buttons.length - 1)) % buttons.length
    buttons[next]?.focus()
  }
</script>

<svelte:window onblur={onclose} onresize={onclose} />

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="away" onclick={onclose} oncontextmenu={(e) => (e.preventDefault(), onclose())}></div>
<div class="menu" transition:pop|global={{ duration: 120 }} role="menu" tabindex="-1" bind:this={menu} onkeydown={key} style:left="{left}px" style:top="{top}px">
  {#each items as item}
    {#if item === 'line'}
      <hr />
    {:else}
      <button
        role="menuitem"
        disabled={item.disabled}
        onclick={() => {
          onclose()
          item.action()
        }}
      >
        <span class="check">{#if item.checked}<Icon name="check" size={14} />{/if}</span>
        <span class="label">{item.label}</span>
        <span class="hint">{item.hint}</span>
      </button>
    {/if}
  {/each}
</div>

<style>
  .away {
    position: fixed;
    inset: 0;
    z-index: 10;
  }
  .menu {
    position: fixed;
    z-index: 11;
    min-width: 220px;
    max-height: calc(100vh - 8px);
    overflow-y: auto;
    transform-origin: top left;
    padding: 4px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--menu);
    box-shadow: 0 8px 28px rgb(0 0 0 / 0.3);
    outline: none;
  }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 30px;
    padding: 0 10px 0 6px;
    text-align: left;
  }
  .check {
    display: grid;
    width: 16px;
  }
  .label {
    flex: 1;
  }
  .hint {
    color: var(--muted);
  }
  hr {
    margin: 4px 0;
    border: none;
    border-top: 1px solid var(--line);
  }
</style>
