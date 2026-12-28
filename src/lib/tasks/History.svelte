<script lang="ts">
  // One number as it is now, and its last minutes as a line. The scale is always 0 to 100 %, so that heights mean something.
  interface Props {
    label: string
    /** Shares of the whole, 0 to 1, the newest last. */
    values: number[]
    /** What stands beside the label, large. */
    now: string
    note?: string
    /** How many values the full width holds, and the seconds between two. */
    room: number
    every: number
  }

  let { label, values, now, note = '', room, every }: Props = $props()

  const HEIGHT = 56
  let width = $state(0)
  let over = $state<number | null>(null)

  const x = (i: number) => width - ((values.length - 1 - i) * width) / (room - 1)
  // Room for the line's own thickness at both ends.
  const y = (value: number) => HEIGHT - 1 - Math.min(1, Math.max(0, value)) * (HEIGHT - 3)
  const line = $derived(values.map((value, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(value).toFixed(1)}`).join(''))
  const at = $derived(over === null || !values.length ? null : Math.min(values.length - 1, Math.max(0, over)))
  const ago = $derived(at === null ? 0 : Math.round((values.length - 1 - at) * every))

  function move(e: PointerEvent) {
    const from = (e.currentTarget as Element).getBoundingClientRect()
    over = values.length - 1 - Math.round(((from.right - e.clientX) / width) * (room - 1))
  }
</script>

<section>
  <header>
    <span class="label">{label}</span>
    <strong>{now}</strong>
    <span class="note">{note}</span>
  </header>
  <div class="plot" bind:clientWidth={width} role="img" aria-label="{label} over the last {Math.round((room * every) / 60)} minutes, now {now}" onpointermove={move} onpointerleave={() => (over = null)}>
    <svg {width} height={HEIGHT}>
      <path class="base" d="M0 {HEIGHT - 0.5}H{width}" />
      {#if values.length > 1}
        <path class="area" d="{line}L{width} {HEIGHT}L{x(0)} {HEIGHT}Z" />
        <path class="line" d={line} />
      {/if}
      {#if at !== null}
        <path class="cross" d="M{x(at)} 0V{HEIGHT}" />
        <circle cx={x(at)} cy={y(values[at]!)} r="4" />
      {/if}
    </svg>
    {#if at !== null}
      <span class="tip" style:left="{Math.min(width - 60, Math.max(60, x(at)))}px"><b>{Math.round(values[at]! * 100)}%</b> {ago ? `${ago} s ago` : 'now'}</span>
    {/if}
  </div>
</section>

<style>
  section {
    flex: 1;
    min-width: 0;
    padding: 10px 14px 12px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--panel);
  }
  header {
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin-bottom: 8px;
    white-space: nowrap;
  }
  strong {
    font-size: 20px;
    font-weight: 600;
  }
  .label,
  .note {
    color: var(--muted);
  }
  .note {
    margin-left: auto;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .plot {
    position: relative;
    height: 56px;
  }
  svg {
    display: block;
    overflow: visible;
  }
  .base,
  .cross {
    fill: none;
    stroke: var(--line);
  }
  .cross {
    stroke: var(--muted);
  }
  .area {
    fill: var(--accent);
    opacity: 0.12;
  }
  .line {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linejoin: round;
  }
  circle {
    fill: var(--accent);
    stroke: var(--panel);
    stroke-width: 2;
  }
  .tip {
    position: absolute;
    bottom: calc(100% + 4px);
    padding: 3px 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--menu);
    box-shadow: var(--shadow);
    color: var(--muted);
    pointer-events: none;
    translate: -50% 0;
    white-space: nowrap;
  }
  .tip b {
    color: var(--text);
  }
</style>
