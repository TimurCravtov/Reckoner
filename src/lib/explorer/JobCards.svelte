<script lang="ts">
  import { flip } from 'svelte/animate'
  import { cubicOut } from 'svelte/easing'
  import { fly } from 'svelte/transition'
  import Icon from '../ui/Icon.svelte'
  import { time } from '../ui/motion'
  import { cancel, dismiss, jobs, reveal } from './jobs.svelte'
</script>

<div class="jobs" role="status">
  {#each jobs as job (job.id)}
    <div class="job" animate:flip={{ duration: time(200) }} transition:fly={{ y: 20, duration: time(200), easing: cubicOut }}>
      <span class="title" title={job.title}>{job.title}</span>
      {#if job.state === 'running'}
        <span class="note">{job.percent}%</span>
        <button onclick={() => cancel(job)}>Cancel</button>
        <span class="bar"><i style:scale="{job.percent / 100} 1"></i></span>
      {:else}
        {#if job.state === 'done'}<button onclick={() => reveal(job)}>Show</button>{/if}
        <button class="close" title="Close" aria-label="Close" onclick={() => dismiss(job.id)}><Icon name="close" size={14} /></button>
        {#if job.error}<p>{job.error}</p>{/if}
      {/if}
    </div>
  {/each}
</div>

<style>
  .jobs {
    position: fixed;
    right: 20px;
    bottom: 44px;
    z-index: 20;
    display: grid;
    gap: 8px;
    width: min(340px, calc(100vw - 40px));
    pointer-events: none;
  }
  .job {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    padding: 8px 8px 10px 14px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
    box-shadow: var(--shadow);
    pointer-events: auto;
  }
  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .note {
    color: var(--muted);
  }
  button {
    height: 26px;
    padding: 0 10px;
  }
  .close {
    display: grid;
    width: 26px;
    padding: 0;
    place-items: center;
  }
  .bar {
    width: 100%;
    height: 4px;
    margin-right: 6px;
    overflow: hidden;
    border-radius: 2px;
    background: var(--line);
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--accent);
    transform-origin: left;
    transition: scale 150ms linear;
  }
  p {
    width: 100%;
    margin: 0 6px 2px 0;
    color: var(--danger);
  }
</style>
