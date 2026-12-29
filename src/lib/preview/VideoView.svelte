<script lang="ts">
  let { src }: { src: string } = $props()

  let failed = $state(false)

  // Without this the file would stay open for a while, and could not be renamed or deleted.
  const letGo = (video: HTMLVideoElement) => () => {
    video.removeAttribute('src')
    video.load()
  }
</script>

{#if failed}
  <p>This video cannot be played here. Double-click the file to open it in your video player.</p>
{:else}
  <!-- svelte-ignore a11y_media_has_caption -->
  <video
    {src}
    controls
    preload="metadata"
    {@attach letGo}
    onerror={() => (failed = true)}
    onloadedmetadata={(e) => (failed = !e.currentTarget.videoWidth)}
  ></video>
{/if}

<style>
  video {
    flex: 1;
    width: 100%;
    min-height: 0;
    background: black;
    outline: none;
  }
  p {
    margin: auto;
    padding: 24px;
    color: var(--muted);
    text-align: center;
  }
</style>
