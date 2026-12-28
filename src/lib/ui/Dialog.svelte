<script lang="ts">
  import { onMount } from 'svelte'
  import { pop } from './motion'

  interface Props {
    title: string
    text: string
    confirm: string
    onconfirm: () => void
    oncancel: () => void
  }

  let { title, text, confirm, onconfirm, oncancel }: Props = $props()

  let dialog: HTMLDialogElement
  let button: HTMLButtonElement

  onMount(() => {
    dialog.showModal()
    // Enter confirms, as in Explorer.
    button.focus()
  })
</script>

<dialog transition:pop|global={{ duration: 160 }} bind:this={dialog} onclose={oncancel}>
  <h2>{title}</h2>
  <p>{text}</p>
  <div class="buttons">
    <button class="primary" bind:this={button} onclick={onconfirm}>{confirm}</button>
    <button onclick={oncancel}>Cancel</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(380px, 90vw);
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--menu);
    color: var(--text);
    box-shadow: 0 16px 48px rgb(0 0 0 / 0.4);
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  dialog::backdrop {
    animation: fade 160ms ease-out;
    background: rgb(0 0 0 / 0.35);
  }
  h2 {
    margin: 0;
    padding: 20px 20px 8px;
    font-size: 18px;
    font-weight: 600;
  }
  p {
    margin: 0;
    padding: 0 20px 20px;
    overflow-wrap: anywhere;
  }
  .buttons {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    padding: 16px 20px;
    border-top: 1px solid var(--line);
    background: var(--panel);
  }
  .buttons button {
    height: 32px;
    border-color: var(--line);
    background: var(--field);
  }
  .buttons .primary,
  .buttons .primary:hover {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }
</style>
