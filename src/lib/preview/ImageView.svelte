<script lang="ts">
  // A picture: the wheel zooms where the pointer is, dragging moves it, a double click goes in and out.
  import Icon from '../ui/Icon.svelte'
  import { fitted, held, MOST, WHOLE, zoomedAt, type Look } from './panZoom'

  let { src, name }: { src: string; name: string } = $props()

  const drawing = $derived(/\.svg$/i.test(name))
  let frame: HTMLElement
  let width = $state(0)
  let height = $state(0)
  let picture = $state.raw({ width: 0, height: 0 })
  let failed = $state(false)
  let look = $state.raw<Look>(WHOLE)
  let dragging = $state(false)

  const fit = $derived(picture.width ? fitted(picture, { width, height }, drawing) : { width: 0, height: 0 })
  // Held anew when the panel is resized.
  const at = $derived(held(look, fit, { width, height }))
  const percent = $derived(picture.width ? Math.round((fit.width * at.zoom * 100) / picture.width) : 100)

  function zoom(factor: number, px = 0, py = 0) {
    look = held(zoomedAt(at, factor, px, py), fit, { width, height })
  }

  function point(e: MouseEvent): [number, number] {
    const box = frame.getBoundingClientRect()
    return [e.clientX - box.left - box.width / 2, e.clientY - box.top - box.height / 2]
  }

  function wheel(e: WheelEvent) {
    e.preventDefault()
    const turned = Math.min(120, Math.max(-120, e.deltaMode ? e.deltaY * 40 : e.deltaY))
    // A pinch on a touchpad comes as Ctrl and very small turns.
    zoom(Math.exp(-turned * (e.ctrlKey && Math.abs(turned) < 40 ? 0.01 : 0.002)), ...point(e))
  }

  function twice(e: MouseEvent) {
    if (at.zoom > 1) look = WHOLE
    else zoom(Math.max(2.5, fit.width ? picture.width / fit.width : 1), ...point(e))
  }

  function start(e: PointerEvent) {
    if (e.button !== 0) return
    const from = at
    dragging = true
    frame.setPointerCapture(e.pointerId)
    frame.onpointermove = (move) => {
      look = held({ zoom: from.zoom, x: from.x + move.clientX - e.clientX, y: from.y + move.clientY - e.clientY }, fit, { width, height })
    }
    frame.onlostpointercapture = () => {
      frame.onpointermove = null
      dragging = false
    }
  }

  function loaded(e: Event) {
    const { naturalWidth, naturalHeight } = e.currentTarget as HTMLImageElement
    // A drawing may not say how big it is.
    picture = { width: naturalWidth || 300, height: naturalHeight || 300 }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (the buttons below do the same) -->
<div
  class={['frame', { dragging, near: at.zoom > 1 }]}
  bind:this={frame}
  bind:clientWidth={width}
  bind:clientHeight={height}
  onwheel={wheel}
  ondblclick={twice}
  onpointerdown={start}
>
  {#if failed}
    <p>This picture cannot be shown.</p>
  {:else}
    <!-- Its real size changes, instead of a scaled copy, so a drawing stays sharp. -->
    <img
      {src}
      alt={name}
      draggable="false"
      class={{ pixels: !drawing && percent >= 400 }}
      style:width="{fit.width * at.zoom}px"
      style:height="{fit.height * at.zoom}px"
      style:translate="calc(-50% + {at.x}px) calc(-50% + {at.y}px)"
      onload={loaded}
      onerror={() => (failed = true)}
    />
  {/if}
</div>
<div class="tools">
  <button title="Zoom out" aria-label="Zoom out" disabled={at.zoom <= 1} onclick={() => zoom(1 / 1.5)}><Icon name="minus" size={16} /></button>
  <button class="percent" title="Fit" onclick={() => (look = WHOLE)}>{percent}%</button>
  <button title="Zoom in" aria-label="Zoom in" disabled={at.zoom >= MOST} onclick={() => zoom(1.5)}><Icon name="plus" size={16} /></button>
  {#if picture.width && !drawing}<span>{picture.width} × {picture.height}</span>{/if}
</div>

<style>
  .frame {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    /* Squares, so that what is see-through in a picture shows as such. */
    background: repeating-conic-gradient(var(--hover) 0 25%, transparent 0 50%) 0 0 / 20px 20px;
    touch-action: none;
  }
  .near {
    cursor: grab;
  }
  .dragging {
    cursor: grabbing;
  }
  img {
    position: absolute;
    top: 50%;
    left: 50%;
    max-width: none;
  }
  .pixels {
    image-rendering: pixelated;
  }
  p {
    margin: 24px;
    color: var(--muted);
    text-align: center;
  }
</style>
