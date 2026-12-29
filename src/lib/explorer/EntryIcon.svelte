<script lang="ts">
  // The icon of a file or folder, with that of the app it opens in on its top right corner.
  import type { Entry } from '../backend/files'
  import { settings } from '../settings/settings.svelte'
  import FileIcon from '../ui/FileIcon.svelte'
  import { apps } from './apps.svelte'
  import { category } from './format'

  let { entry, size }: { entry: Entry; size: number } = $props()

  const app = $derived(entry.isDir || !settings.appIcons ? undefined : apps.of(entry.name))
</script>

<span class="icon">
  <FileIcon kind={entry.isDir ? 'folder' : category(entry.name)} {size} />
  {#if app}<img src={app.icon} alt="" title="Opens in {app.name}" draggable="false" style:width="{Math.max(10, size * 0.42)}px" />{/if}
</span>

<style>
  .icon {
    position: relative;
    display: grid;
    flex: none;
  }
  /* The page of a file is narrower than its icon, so this sits on the page's corner. */
  img {
    position: absolute;
    top: -4%;
    right: -4%;
    aspect-ratio: 1;
    animation: pop 160ms cubic-bezier(0.2, 0.8, 0.2, 1);
    filter: drop-shadow(0 1px 1.5px rgb(0 0 0 / 0.45));
  }
  @keyframes pop {
    from {
      opacity: 0;
      scale: 0.5;
    }
  }
</style>
