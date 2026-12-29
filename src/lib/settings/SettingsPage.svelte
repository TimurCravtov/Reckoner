<script lang="ts">
  // All that can be turned on and off, in one place.
  import { onMount } from 'svelte'
  import { openIsleSettings, turnIsle } from '../backend/isle'
  import { revealIsOn, turnReveal } from '../backend/reveal'
  import { turnDark, turnPreview } from '../explorer/actions.svelte'
  import { island } from '../isle/there.svelte'
  import IconSettings from './IconSettings.svelte'
  import { settings } from './settings.svelte'
  import Switch from './Switch.svelte'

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

{#snippet line(label: string, note: string, on: boolean, turn: () => void)}
  <Switch {label} {note} {on} onclick={turn} />
{/snippet}

<div class="page">
  <section>
    <h2>Appearance</h2>
    {@render line('Dark mode', 'Light text on a dark background', settings.theme === 'dark', turnDark)}
    {@render line('Animations', 'Things move when they open, close and change', settings.animations, () => (settings.animations = !settings.animations))}
  </section>
  <section>
    <h2>Icons</h2>
    <IconSettings />
  </section>
  <section>
    <h2>Files</h2>
    {@render line('Hidden items', 'Show files and folders that are marked as hidden', settings.showHidden, () => (settings.showHidden = !settings.showHidden))}
    {@render line('Folder sizes', 'Count how much room every folder in the list takes', settings.folderSizes, () => (settings.folderSizes = !settings.folderSizes))}
    {@render line('Preview on click', 'Show pictures, videos, text, web pages and PDFs on the right', settings.preview, turnPreview)}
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
      <Switch label="Island settings" note="Its transparency, colour, size, apps and more, in a window of their own" onclick={openIsleSettings} />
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
</style>
