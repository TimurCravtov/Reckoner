<script module lang="ts">
  export interface Item {
    label: string
    hint?: string
    checked?: boolean
    disabled?: boolean
    /** The address of a picture. */
    icon?: string
    action?: () => void
    /** Opens beside this one. It may take a moment to find out what is in it. */
    items?: Items | (() => Promise<Items>)
  }

  /** 'line' draws a separator. */
  export type Items = (Item | 'line')[]
</script>

<script lang="ts">
  import { onMount } from 'svelte'
  import Icon from './Icon.svelte'
  import Menu from './Menu.svelte'
  import { pop } from './motion'

  interface Props {
    items: Items
    x: number
    y: number
    onclose: () => void
    /** For a menu that opens from an item of another: where that item is, and how to go back to it. */
    from?: { box: DOMRect; keyboard: boolean; back: () => void }
  }

  let { items, x, y, onclose, from }: Props = $props()

  /** Long enough to cross another item on the way into the menu that is open. */
  const PATIENCE = 180

  let menu: HTMLDivElement
  let width = $state(0)
  let height = $state(0)
  let sub = $state.raw<{ at: number; items: Items; box: DOMRect; keyboard: boolean } | null>(null)
  let timer = 0

  // Moved back inside the window if it would open past an edge, or to the other side of the menu it belongs to.
  const left = $derived(Math.max(4, from && x + width > innerWidth - 4 ? from.box.left - width + 2 : Math.min(x, innerWidth - width - 4)))
  const top = $derived(Math.max(4, Math.min(y, innerHeight - height - 4)))

  const buttons = () => [...menu.querySelectorAll<HTMLButtonElement>('button:enabled')]

  onMount(() => {
    if (from?.keyboard) buttons()[0]?.focus()
    else if (!from) menu.focus()
    return () => clearTimeout(timer)
  })

  async function open(at: number, item: Item, button: HTMLElement, keyboard = false) {
    clearTimeout(timer)
    if (sub?.at === at) return
    const box = button.getBoundingClientRect()
    const show = (items: Items) => (sub = { at, items, box, keyboard })
    if (typeof item.items !== 'function') return void show(item.items!)
    const wait: Items = [{ label: 'Loading…', disabled: true }]
    show(wait)
    const found = await item.items().catch((e): Items => [{ label: String(e), disabled: true }])
    if (sub?.items === wait) show(found)
  }

  function point(at: number, item: Item, button: HTMLElement) {
    clearTimeout(timer)
    if (item.items && !item.disabled) timer = window.setTimeout(() => open(at, item, button), PATIENCE)
    else if (sub) timer = window.setTimeout(() => (sub = null), PATIENCE)
  }

  function choose(at: number, item: Item, e: MouseEvent) {
    // A press of Enter or the space bar comes as a click that is not from a mouse.
    if (item.items) return void open(at, item, e.currentTarget as HTMLElement, e.detail === 0)
    onclose()
    item.action?.()
  }

  function key(e: KeyboardEvent) {
    e.stopPropagation()
    if (from && (e.key === 'ArrowLeft' || e.key === 'Escape')) {
      e.preventDefault()
      return from.back()
    }
    if (e.key === 'Escape' || e.key === 'Tab') return onclose()
    const all = buttons()
    const at = all.indexOf(document.activeElement as HTMLButtonElement)
    if (e.key === 'ArrowRight') {
      const button = all[at]
      const item = button && items[Number(button.dataset.at)]
      if (item && item !== 'line' && item.items) open(items.indexOf(item), item, button, true)
    }
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return
    e.preventDefault()
    const next = at < 0 ? 0 : (at + (e.key === 'ArrowDown' ? 1 : all.length - 1)) % all.length
    all[next]?.focus()
  }

  function back() {
    const at = sub?.at
    sub = null
    menu.querySelector<HTMLButtonElement>(`[data-at="${at}"]`)?.focus()
  }
</script>

<svelte:window onblur={() => from || onclose()} onresize={() => from || onclose()} />

{#if !from}
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <div class="away" onclick={onclose} oncontextmenu={(e) => (e.preventDefault(), onclose())}></div>
{/if}
<div
  class="menu"
  transition:pop|global={{ duration: 120 }}
  role="menu"
  tabindex="-1"
  bind:this={menu}
  bind:offsetWidth={width}
  bind:offsetHeight={height}
  onkeydown={key}
  onscroll={() => (sub = null)}
  style:left="{left}px"
  style:top="{top}px"
>
  {#each items as item, i}
    {#if item === 'line'}
      <hr />
    {:else}
      <button
        role="menuitem"
        data-at={i}
        class={{ open: sub?.at === i }}
        disabled={item.disabled}
        aria-haspopup={item.items ? 'menu' : undefined}
        aria-expanded={item.items ? sub?.at === i : undefined}
        onpointerenter={(e) => e.pointerType === 'mouse' && point(i, item, e.currentTarget)}
        onclick={(e) => choose(i, item, e)}
      >
        <span class="check">
          {#if item.checked}<Icon name="check" size={14} />{:else if item.icon}<img src={item.icon} alt="" />{/if}
        </span>
        <span class="label">{item.label}</span>
        <span class="hint">{#if item.items}<Icon name="chevron" size={12} />{:else}{item.hint}{/if}</span>
      </button>
    {/if}
  {/each}
</div>
{#if sub}
  {#key sub}
    <Menu items={sub.items} x={sub.box.right - 2} y={sub.box.top - 5} {onclose} from={{ box: sub.box, keyboard: sub.keyboard, back }} />
  {/key}
{/if}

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
    max-width: 380px;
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
  button.open {
    background: var(--hover);
  }
  .check {
    display: grid;
    flex: none;
    width: 16px;
  }
  .check img {
    width: 16px;
    height: 16px;
  }
  .label {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
