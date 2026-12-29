<script lang="ts">
  import { write } from './widgets.svelte'

  let { id, text }: { id: string; text: string } = $props()
</script>

<!-- The strip above the text is there to drag it by. -->
<div class="strip"></div>
<textarea aria-label="Note" placeholder="Write a note" spellcheck="false" value={text} oninput={(e) => write(id, e.currentTarget.value)}></textarea>

<style>
  .strip {
    height: 14px;
  }
  .strip::after {
    display: block;
    width: 28px;
    height: 3px;
    margin: 0 auto;
    border-radius: 2px;
    background: var(--line);
    content: '';
    translate: 0 6px;
  }
  textarea {
    display: block;
    width: 100%;
    height: calc(100% - 14px);
    padding: 4px 14px 10px;
    border: none;
    outline: none;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 13px;
    line-height: 1.45;
    resize: none;
    user-select: text;
  }
  textarea::placeholder {
    color: var(--muted);
  }
</style>
