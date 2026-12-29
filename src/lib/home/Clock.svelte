<script lang="ts">
  import { cubicOut } from 'svelte/easing'
  import { fly } from 'svelte/transition'
  import { time } from '../ui/motion'

  let now = $state(new Date())
  $effect(() => {
    const timer = setInterval(() => (now = new Date()), 1000)
    return () => clearInterval(timer)
  })

  const text = $derived(now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }))
  const roll = (y: string) => ({ y, duration: time(420), easing: cubicOut })
</script>

<div>
  <!-- A digit that changes rolls on to the next. -->
  <strong aria-label={text}>{#each text as sign}<span class="sign" aria-hidden="true">{#key sign}<i in:fly={roll('-90%')} out:fly={roll('90%')}>{sign === ' ' ? '\u00a0' : sign}</i>{/key}</span>{/each}</strong>
  <span class="date">{now.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long' })}</span>
</div>

<style>
  div {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 4px;
    height: 100%;
    overflow: hidden;
    white-space: nowrap;
  }
  strong {
    display: flex;
    font-size: clamp(20px, min(38cqh, 22cqw), 110px);
    font-variant-numeric: tabular-nums;
    font-weight: 300;
    line-height: 1.05;
  }
  .sign {
    display: grid;
  }
  .sign i {
    grid-area: 1 / 1;
    font-style: normal;
  }
  .date {
    color: var(--muted);
    font-size: clamp(11px, min(10cqh, 6cqw), 22px);
  }
</style>
