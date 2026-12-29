<script lang="ts">
  import Icon from '../ui/Icon.svelte'

  interface Props {
    label: string
    note?: string
    /** Without it, this is a button that leads somewhere. */
    on?: boolean
    disabled?: boolean
    onclick: () => void
  }

  let { label, note, on, disabled = false, onclick }: Props = $props()
</script>

<button role={on === undefined ? undefined : 'switch'} aria-checked={on} {disabled} {onclick}>
  <span class="text"><span>{label}</span>{#if note}<small>{note}</small>{/if}</span>
  {#if on === undefined}<Icon name="chevron" size={14} />{:else}<span class="switch"></span>{/if}
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: 16px;
    width: 100%;
    margin-bottom: 4px;
    padding: 9px 14px;
    border-color: var(--line);
    background: var(--panel);
    text-align: left;
  }
  /* Too wide to shrink when it is pressed. */
  button:enabled:active {
    scale: none;
  }
  .text {
    display: grid;
    flex: 1;
    gap: 2px;
    min-width: 0;
  }
  small {
    color: var(--muted);
    font-size: 11px;
  }
  .switch {
    position: relative;
    flex: none;
    width: 36px;
    height: 18px;
    border: 1px solid var(--muted);
    border-radius: 9px;
    transition: background 160ms ease, border-color 160ms ease;
  }
  .switch::before {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--muted);
    content: '';
    transition: translate 200ms cubic-bezier(0.2, 0.8, 0.2, 1), background 160ms ease;
  }
  [aria-checked='true'] .switch {
    border-color: var(--accent);
    background: var(--accent);
  }
  [aria-checked='true'] .switch::before {
    background: var(--on-accent);
    translate: 18px;
  }
</style>
