<script lang="ts">
  // The tab with a month. A click on a day tells how far away it is.
  import { untrack } from 'svelte'
  import Icon from '../ui/Icon.svelte'
  import { daysBetween, daysOf, weekStart } from './month'

  interface Props {
    now: Date
    /** Each time the island opens, it begins with today. */
    open: boolean
    /** Only the days. */
    brief?: boolean
  }

  let { now, open, brief = false }: Props = $props()

  const first = weekStart(Intl.DateTimeFormat().resolvedOptions().locale)
  const away = new Intl.RelativeTimeFormat([], { numeric: 'auto' })

  /** How many months from this one. */
  let shift = $state(0)
  let forward = $state(true)
  let picked = $state.raw<Date | null>(null)

  // `now` is another every second, and these are not.
  const year = $derived(now.getFullYear())
  const month = $derived(now.getMonth())
  const today = $derived(now.toDateString())
  const shown = $derived(new Date(year, month + shift, 1))
  const days = $derived(daysOf(year, month + shift, first))
  const day = $derived(picked ?? new Date(today))

  $effect(() => {
    if (open) untrack(reset)
  })

  function reset() {
    forward = shift < 0
    shift = 0
    picked = null
  }
  function go(by: number) {
    forward = by > 0
    shift += by
    picked = null
  }
  function pick(date: Date) {
    const by = (date.getFullYear() - shown.getFullYear()) * 12 + date.getMonth() - shown.getMonth()
    if (by) go(by)
    picked = date.toDateString() === today ? null : date
  }

  let rolled = 0
  function wheel(e: WheelEvent) {
    rolled += e.deltaY
    if (Math.abs(rolled) < 60) return
    go(Math.sign(rolled))
    rolled = 0
  }
</script>

<div class={['calendar', { brief }]} onwheel={wheel}>
  {#if !brief}<div class="about">
    <span>{day.toLocaleDateString([], { weekday: 'long' })}</span>
    <strong>{day.getDate()}</strong>
    <span class="away">{away.format(daysBetween(new Date(today), day), 'day')}</span>
    <div class="turn">
      <button title="Previous month" aria-label="Previous month" onclick={() => go(-1)}><Icon name="chevronLeft" size={13} /></button>
      <button class="month" title="Back to today" aria-live="polite" onclick={reset}>{shown.toLocaleDateString([], { month: 'short', year: 'numeric' })}</button>
      <button title="Next month" aria-label="Next month" onclick={() => go(1)}><Icon name="chevron" size={13} /></button>
    </div>
  </div>{/if}
  {#key shown.getTime()}
    <div class="days" style:--from={forward ? '10px' : '-10px'}>
      {#each days.slice(0, 7) as date (date.getDay())}
        <span title={date.toLocaleDateString([], { weekday: 'long' })}>{date.toLocaleDateString([], { weekday: 'narrow' })}</span>
      {/each}
      {#each days as date (date.getTime())}
        <button
          class={{ other: date.getMonth() !== shown.getMonth(), today: date.toDateString() === today, picked: date.getTime() === picked?.getTime() }}
          title={brief ? `${date.toLocaleDateString([], { dateStyle: 'long' })}, ${away.format(daysBetween(new Date(today), date), 'day')}` : undefined}
          aria-label={date.toLocaleDateString([], { dateStyle: 'full' })}
          aria-current={date.toDateString() === today ? 'date' : undefined}
          onclick={() => pick(date)}>{date.getDate()}</button
        >
      {/each}
    </div>
  {/key}
</div>

<style>
  .calendar {
    display: flex;
    flex: 1;
    gap: 14px;
    min-height: 0;
  }
  .about {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    color: var(--faint);
    font-size: 12px;
    line-height: 16px;
  }
  .about strong {
    color: var(--ink);
    font-size: 34px;
    font-variant-numeric: tabular-nums;
    font-weight: 700;
    line-height: 40px;
  }
  .about span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .turn {
    display: flex;
    margin: auto 0 0 -4px;
  }
  .turn button {
    display: grid;
    flex: none;
    width: 18px;
    height: 20px;
    padding: 0;
    border-radius: 7px;
    color: var(--soft);
    font-size: 11px;
    place-items: center;
  }
  .turn .month {
    flex: 1;
    width: auto;
    white-space: nowrap;
  }
  .days {
    display: grid;
    flex: none;
    grid-template-rows: repeat(7, 1fr);
    grid-template-columns: repeat(7, 27px);
    animation: turn 260ms cubic-bezier(0.2, 0.8, 0.2, 1);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
  .brief .days {
    flex: 1;
    grid-template-columns: repeat(7, 1fr);
  }
  .brief .days button {
    margin: 0;
  }
  @keyframes turn {
    from {
      opacity: 0;
      translate: var(--from);
    }
  }
  .days span {
    align-self: center;
    color: var(--faint);
    font-size: 10px;
  }
  .days button {
    margin: 0 2px;
    padding: 0;
    border-radius: 7px;
    color: var(--ink);
    font-size: 11px;
    line-height: 1;
  }
  .turn button:enabled:hover,
  .days button:enabled:hover {
    background: rgb(from var(--ink) r g b / 0.14);
  }
  .days .other {
    color: var(--faint);
    opacity: 0.55;
  }
  .days .picked {
    box-shadow: inset 0 0 0 1.5px var(--tint);
  }
  .days .today,
  .days .today:enabled:hover {
    background: var(--tint);
    color: var(--on-tint);
    font-weight: 700;
    opacity: 1;
    text-shadow: none;
  }
</style>
