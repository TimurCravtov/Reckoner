<script lang="ts">
  // Leaves room for Word, PowerPoint or Excel to draw the file. What they draw lies over the whole page, so it is hidden
  // while something of the page would be under it.
  import { onMount } from 'svelte'
  import { openFile } from '../backend/files'
  import { officeClose, officeId, officePlace, officeShow, type Spot } from '../backend/office'

  let { path, name }: { path: string; name: string } = $props()

  const COVERS = '[role=menu], dialog[open], .job, .ghost'
  /** So many frames in one place, and it has stopped moving. */
  const STILL = 20

  let room: HTMLElement
  let shown = $state(false)
  let failed = $state('')

  function spot(): Spot | null {
    const box = room.getBoundingClientRect()
    const under = [...document.querySelectorAll(COVERS)].some((cover) => {
      const { left, top, right, bottom } = cover.getBoundingClientRect()
      return left < box.right && right > box.left && top < box.bottom && bottom > box.top
    })
    if (under || box.width < 1 || box.height < 1) return null
    const [x, y, right, bottom] = [box.left, box.top, box.right, box.bottom].map((at) => Math.round(at * devicePixelRatio))
    return { x, y, width: right - x, height: bottom - y }
  }

  onMount(() => {
    const id = officeId()
    let gone = false
    let frame = 0
    let still = 0
    let was = ''

    function look() {
      const now = spot()
      const text = JSON.stringify(now)
      still = text === was ? still + 1 : 0
      if (text !== was) officePlace(id, now)
      was = text
      frame = still < STILL || document.querySelector(COVERS) ? requestAnimationFrame(look) : 0
    }
    const follow = () => {
      still = 0
      frame ||= requestAnimationFrame(look)
    }

    const back = getComputedStyle(room).backgroundColor.match(/\d+/g)!.slice(0, 3).map(Number)
    officeShow(id, path, spot(), back).then(
      (done) => {
        if (gone) return
        shown = done
        was = ''
        follow()
      },
      (e) => gone || (failed = String(e)),
    )

    const sized = new ResizeObserver(follow)
    sized.observe(room)
    const covered = new MutationObserver(() => document.querySelector(COVERS) && follow())
    covered.observe(document.body, { childList: true, subtree: true })
    addEventListener('resize', follow)
    const close = () => {
      gone = true
      officeClose(id)
    }
    addEventListener('pagehide', close)
    return () => {
      cancelAnimationFrame(frame)
      sized.disconnect()
      covered.disconnect()
      removeEventListener('resize', follow)
      removeEventListener('pagehide', close)
      close()
    }
  })
</script>

<div class="room" bind:this={room}>
  {#if failed}
    <p>{failed}</p>
    <button onclick={() => openFile(path)}>Open {name}</button>
  {:else if !shown}
    <p>Loading…</p>
  {/if}
</div>

<style>
  .room {
    display: grid;
    flex: 1;
    align-content: center;
    gap: 14px;
    min-height: 0;
    padding: 24px;
    background: var(--bg);
    color: var(--muted);
    justify-items: center;
    text-align: center;
  }
  p {
    max-width: 320px;
    margin: 0;
  }
  button {
    max-width: 100%;
    overflow: hidden;
    padding: 6px 14px;
    border-color: var(--line);
    background: var(--panel);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
