<script lang="ts">
  import { program } from '../backend/tasks'

  let { path, size = 34 }: { path: string; size?: number } = $props()

  let src = $state('')
  $effect(() => {
    let url = ''
    let gone = false
    program(path).then((found) => {
      if (found && !gone) src = url = URL.createObjectURL(new Blob([new Uint8Array(found.icon)], { type: 'image/png' }))
    }, () => {})
    return () => {
      gone = true
      URL.revokeObjectURL(url)
    }
  })
</script>

<span style:width="{size}px" style:height="{size}px">{#if src}<img {src} alt="" draggable="false" />{/if}</span>

<style>
  span {
    display: block;
    flex: none;
  }
  img {
    width: 100%;
    height: 100%;
    animation: come 200ms ease-out;
  }
  @keyframes come {
    from {
      opacity: 0;
      scale: 0.7;
    }
  }
</style>
