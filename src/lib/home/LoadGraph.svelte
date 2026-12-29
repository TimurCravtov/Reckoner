<script lang="ts">
  import { cubicOut } from 'svelte/easing'
  import { Tween } from 'svelte/motion'
  import { size } from '../explorer/format'
  import History from '../tasks/History.svelte'
  import { time } from '../ui/motion'
  import { EVERY, KEPT, load, watchLoad } from './load.svelte'

  let { of }: { of: 'cpu' | 'memory' } = $props()

  $effect(watchLoad)

  const values = $derived(load[of])
  const last = $derived(values.at(-1))
  /** Counts on to the last value, rather than jumping there. */
  const counted = new Tween(0, { easing: cubicOut })
  $effect(() => void counted.set(last ?? 0, { duration: time(600) }))
</script>

<History
  fill
  label={of === 'cpu' ? 'CPU' : 'Memory'}
  {values}
  now={last === undefined ? '…' : `${Math.round(counted.current * 100)}%`}
  note={of === 'memory' && last !== undefined ? `${size(last * load.total)} of ${size(load.total)}` : ''}
  room={KEPT}
  every={EVERY}
/>
