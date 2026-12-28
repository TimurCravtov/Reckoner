<script lang="ts">
  import type { Place } from '../backend/files'
  import { explorer } from './explorer.svelte'

  let { places }: { places: Place[] } = $props()
</script>

<nav aria-label="Places">
  {#each places as place (place.path)}
    <button class={{ current: place.path === explorer.path }} onclick={() => explorer.go(place.path)}>{place.name}</button>
  {/each}
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 160px;
    padding: 8px;
    overflow: auto;
    border-right: 1px solid var(--line);
    background: var(--panel);
  }
  button {
    flex: none;
    border-color: transparent;
    background: none;
    text-align: left;
  }
  button.current {
    background: var(--selected);
  }
  /* A row above the list on a narrow screen. */
  @media (max-width: 640px) {
    nav {
      flex-direction: row;
      width: auto;
      border-right: none;
      border-bottom: 1px solid var(--line);
    }
  }
</style>
