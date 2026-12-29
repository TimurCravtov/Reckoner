<script module lang="ts">
  import type { Category } from '../explorer/format'

  export type Kind = 'folder' | 'drive' | 'home' | 'desktop' | 'documents' | 'downloads' | 'pictures' | 'computer' | 'cloud' | 'google' | 'tasks' | 'settings' | Category
</script>

<script lang="ts">
  let { kind, size = 16 }: { kind: Kind; size?: number } = $props()

  // What a file's page is marked with.
  const MARKS: Record<Category, [string, string]> = {
    text: ['#5f7d99', 'M5 7h6M5 9.5h6M5 12h4'],
    code: ['#7c5cc4', 'M6.5 7.5L4.5 10l2 2.5M9.5 7.5l2 2.5-2 2.5'],
    image: ['#1d8fe1', 'M4.5 12.5l2.5-3 2 2 1-1 1.5 2zM9.5 7h.1'],
    audio: ['#d9467a', 'M7 12V7l4-1v5M7 12H6M11 11h-1'],
    video: ['#8a4fd0', 'M6 7l5 3-5 3z'],
    archive: ['#c78a1a', 'M8 3v2M8 7v2M8 11v2'],
    pdf: ['#d13438', 'M5 12c4-2 4-8 2.5-6s1 5 4 4.5'],
    app: ['#2a7de1', 'M4.5 7h7v6h-7zM4.5 9h7'],
    other: ['', ''],
  }
</script>

<svg viewBox="0 0 16 16" width={size} height={size} aria-hidden="true">
  {#if kind === 'folder'}
    <path fill="#d9961c" d="M1 3.5a1 1 0 0 1 1-1h4L7.5 4H14a1 1 0 0 1 1 1v2H1z" />
    <path fill="#fccb4a" d="M1 5.5h14v7a1 1 0 0 1-1 1H2a1 1 0 0 1-1-1z" />
    <path fill="#ffe08a" d="M1 5.5h14v1H1z" />
  {:else if kind === 'drive'}
    <rect x="1" y="5" width="14" height="6.5" rx="1.5" fill="#8d949e" />
    <rect x="2" y="6" width="12" height="2.5" rx="1" fill="#c9ced6" />
    <circle cx="12.5" cy="10" r=".8" fill="#4fd06a" />
  {:else if kind === 'home'}
    <path fill="#e8a33a" d="M2.5 7.5L8 3l5.5 4.5V14h-4v-4h-3v4h-4z" />
    <path fill="none" stroke="#c5582f" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" d="M1.5 7.7L8 2.3l6.5 5.4" />
  {:else if kind === 'desktop'}
    <rect x="1" y="2.5" width="14" height="10" rx="1.2" fill="#2f8fe8" />
    <path stroke="#1b5fa8" stroke-width="1.5" d="M5 14.5h6" />
  {:else if kind === 'documents'}
    <rect x="3" y="1.5" width="10" height="13" rx="1.2" fill="#6f8bab" />
    <path stroke="#fff" d="M5 5h6M5 7.5h6M5 10h4" />
  {:else if kind === 'downloads'}
    <path fill="none" stroke="#2faa6a" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M8 2v8M4.5 7L8 10.5 11.5 7M3 14h10" />
  {:else if kind === 'pictures'}
    <rect x="1" y="2.5" width="14" height="11" rx="1.5" fill="#2f9be0" />
    <path fill="#dff1fd" d="M2.5 12l4-5 3 3.5L11 9l2.5 3z" />
  {:else if kind === 'computer'}
    <rect x="1.5" y="2.5" width="13" height="9" rx="1" fill="#3d8fd9" />
    <path fill="#8d949e" d="M5 13h6v1.5H5z" />
  {:else if kind === 'cloud'}
    <path fill="#2f8fe8" d="M4.3 13a3.3 3.3 0 0 1-.5-6.55A4.4 4.4 0 0 1 12.2 7 3 3 0 0 1 12 13z" />
  {:else if kind === 'tasks'}
    <rect x="1" y="2" width="14" height="12" rx="1.8" fill="#2b7a78" />
    <path fill="none" stroke="#d5f5ee" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" d="M3 9h2.2L6.8 5l2.4 6 1.5-3H13" />
  {:else if kind === 'settings'}
    <circle cx="8" cy="8" r="6" fill="none" stroke="#7d8896" stroke-width="2.6" stroke-dasharray="2.356" />
    <circle cx="8" cy="8" r="3.9" fill="none" stroke="#7d8896" stroke-width="2.8" />
  {:else if kind === 'google'}
    <path fill="#2faa5a" d="M5.6 2L8 6.2 3.4 14 1 9.9z" />
    <path fill="#fbbc2c" d="M5.6 2h4.8L15 9.9h-4.8z" />
    <path fill="#3b82f0" d="M5.8 9.9H15L12.6 14H3.4z" />
  {:else}
    <path fill="#f4f6f8" stroke="#8b929c" stroke-width=".8" d="M3 1.5h6.5L13 5v9.5H3z" />
    <path fill="#cfd5dd" d="M9.5 1.5V5H13z" />
    {#if MARKS[kind][0]}
      <path fill={kind === 'video' ? MARKS[kind][0] : 'none'} stroke={MARKS[kind][0]} stroke-linecap="round" stroke-linejoin="round" d={MARKS[kind][1]} />
    {/if}
  {/if}
</svg>
