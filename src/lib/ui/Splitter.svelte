<script lang="ts">
  // The edge of a pane, dragged to make it wider or narrower.
  interface Props {
    width: number
    /** Which side of the edge the pane is on. */
    side: 'left' | 'right'
    /** How wide the pane may get. */
    most?: number
    onresize: (width: number) => void
  }

  let { width, side, most = 420, onresize }: Props = $props()

  function start(e: PointerEvent) {
    const node = e.currentTarget as HTMLElement
    const from = e.clientX
    const at = width
    node.setPointerCapture(e.pointerId)
    node.onpointermove = (move) => {
      const by = (move.clientX - from) * (side === 'left' ? 1 : -1)
      onresize(Math.min(most, Math.max(150, at + by)))
    }
    node.onlostpointercapture = () => (node.onpointermove = null)
  }
</script>

<div role="separator" aria-orientation="vertical" onpointerdown={start}></div>

<style>
  div {
    flex: none;
    width: 8px;
    cursor: col-resize;
  }
  div:hover {
    background: linear-gradient(90deg, transparent 3px, var(--accent) 3px, var(--accent) 5px, transparent 5px);
  }
</style>
