<script lang="ts">
  // All that can be turned on and off, in one place.
  import { onMount } from 'svelte'
  import { turnIsle } from '../backend/isle'
  import { revealIsOn, turnReveal } from '../backend/reveal'
  import { turnDark, turnPreview } from '../explorer/actions.svelte'
  import { island } from '../isle/there.svelte'
  import { settings } from './settings.svelte'

  /** Null where there is no Explorer. */
  let reveals = $state<boolean | null>(null)
  let failed = $state('')
  const look = () => revealIsOn().then((on) => (reveals = on), () => {})
  onMount(() => void look())

  async function turnReveals() {
    failed = ''
    await turnReveal(!reveals).catch((e) => (failed = String(e)))
    look()
  }
</script>

{#snippet line(label: string, note: string, on: boolean, turn: () => void, disabled = false)}
  <button role="switch" aria-checked={on} {disabled} onclick={turn}>
    <span class="text"><span>{label}</span><small>{note}</small></span>
    <span class="switch"></span>
  </button>
{/snippet}

<div class="page">
  <section>
    <h2>Appearance</h2>
    {@render line('Dark mode', 'Light text on a dark background', settings.theme === 'dark', turnDark)}
    {@render line('Animations', 'Things move when they open, close and change', settings.animations, () => (settings.animations = !settings.animations))}
  </section>
  <section>
    <h2>Files</h2>
    {@render line('Hidden items', 'Show files and folders that are marked as hidden', settings.showHidden, () => (settings.showHidden = !settings.showHidden))}
    {@render line('Folder sizes', 'Count how much room every folder in the list takes', settings.folderSizes, () => (settings.folderSizes = !settings.folderSizes))}
    {@render line('Preview on click', 'Show pictures and PDFs on the right', settings.preview, turnPreview)}
  </section>
  {#if reveals !== null}
    <section>
      <h2>Other apps</h2>
      {@render line('Show in folder opens Reckoner', failed || 'When Firefox or another app shows a file in its folder, it comes up here and not in Explorer', reveals, turnReveals)}
    </section>
  {/if}
  {#if island.on !== null}
    <section>
      <h2>Island</h2>
      {@render line('Show the island', 'The time, music, apps and controls at the edge of the screen', island.on, () => turnIsle(!island.on))}
      {@render line(
        'Splash',
        settings.animations ? 'Drops fly when it lands on an edge or is removed' : 'Turn on animations to use this',
        settings.islandSplash && settings.animations,
        () => (settings.islandSplash = !settings.islandSplash),
        !island.on || !settings.animations,
      )}
    </section>
  {/if}
</div>

<style>
  .page {
    flex: 1;
    min-height: 0;
    padding: 6px 20px 20px;
    overflow: auto;
  }
  section {
    max-width: 620px;
    animation: arrive 320ms cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  section:nth-child(2) {
    animation-delay: 50ms;
  }
  section:nth-child(3) {
    animation-delay: 100ms;
  }
  section:nth-child(n + 4) {
    animation-delay: 150ms;
  }
  h2 {
    margin: 16px 0 6px;
    font-size: 13px;
    font-weight: 600;
  }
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
