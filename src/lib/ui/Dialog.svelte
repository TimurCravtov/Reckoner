<script lang="ts">
  import { onMount } from 'svelte'

  interface Props {
    title: string
    text?: string
    /** When given, the dialog asks for a name and starts with this one. */
    value?: string
    confirm: string
    danger?: boolean
    onconfirm: (value: string) => void
    oncancel: () => void
  }

  let { title, text, value, confirm, danger, onconfirm, oncancel }: Props = $props()

  // svelte-ignore state_referenced_locally
  let typed = $state(value ?? '')
  let dialog: HTMLDialogElement
  let input = $state<HTMLInputElement>()

  onMount(() => {
    dialog.showModal()
    if (!input) return
    input.focus()
    // The name without its ending, as that is what gets changed.
    const dot = typed.lastIndexOf('.')
    input.setSelectionRange(0, dot > 0 ? dot : typed.length)
  })
</script>

<dialog bind:this={dialog} onclose={oncancel}>
  <form
    onsubmit={(e) => {
      e.preventDefault()
      onconfirm(typed)
    }}
  >
    <h2>{title}</h2>
    {#if text}<p>{text}</p>{/if}
    {#if value !== undefined}
      <input bind:this={input} bind:value={typed} aria-label={title} spellcheck="false" />
    {/if}
    <div class="buttons">
      <button type="button" onclick={oncancel}>Cancel</button>
      <button type="submit" class={['primary', { danger }]}>{confirm}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(360px, 90vw);
    padding: 20px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--panel);
    color: var(--text);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 0.4);
  }
  h2 {
    margin: 0 0 12px;
    font-size: 16px;
  }
  p {
    margin: 0 0 12px;
    overflow-wrap: anywhere;
  }
  input {
    width: 100%;
    margin-bottom: 12px;
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .primary.danger {
    background: var(--danger);
    border-color: var(--danger);
  }
</style>
