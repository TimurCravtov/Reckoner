<script lang="ts">
  interface Props {
    label: string
    /** From 0 to 100. */
    value: number
    onset: (to: number) => void
  }

  let { label, value, onset }: Props = $props()
</script>

<input type="range" aria-label={label} min="0" max="100" {value} style:--done="{value}%" oninput={(e) => onset(e.currentTarget.valueAsNumber)} />

<style>
  input {
    width: 100%;
    height: 22px;
    margin: 0;
    appearance: none;
    background: none;
  }
  input::-webkit-slider-runnable-track {
    height: 10px;
    border-radius: 5px;
    background: linear-gradient(90deg, var(--ink) var(--done), rgb(from var(--ink) r g b / 0.18) var(--done));
    transition: height 140ms ease;
  }
  input:hover::-webkit-slider-runnable-track {
    height: 14px;
    border-radius: 7px;
  }
  input::-webkit-slider-thumb {
    width: 1px;
    height: 14px;
    appearance: none;
    opacity: 0;
  }
</style>
