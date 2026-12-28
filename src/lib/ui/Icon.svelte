<script module lang="ts">
  const PATHS = {
    back: 'M19 12H5M11 6l-6 6 6 6',
    forward: 'M5 12h14M13 6l6 6-6 6',
    up: 'M12 19V5M6 11l6-6 6 6',
    refresh: 'M19 12a7 7 0 1 1-2.5-5.4M17 3v4h-4',
    search: 'M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.5 15.5L20 20',
    chevron: 'M9 6l6 6-6 6',
    chevronLeft: 'M15 6l-6 6 6 6',
    chevronDown: 'M7 10l5 5 5-5',
    chevronUp: 'M7 14l5-5 5 5',
    check: 'M5 12.5l4.5 4.5L19 7.5',
    plus: 'M12 5v14M5 12h14',
    extract: 'M4 14v5h16v-5M12 15V4M8 8l4-4 4 4',
    minus: 'M5 12h14',
    add: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 8v8M8 12h8',
    rename: 'M4 7h9M4 17h9M4 7v10M17 4v16M14.5 4h5M14.5 20h5',
    delete: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13',
    sort: 'M8 19V5M4 9l4-4 4 4M16 5v14M12 15l4 4 4-4',
    view: 'M4 6h16M4 12h16M4 18h16',
    grid: 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z',
    minimize: 'M6 12h12',
    maximize: 'M7 7h10v10H7z',
    restore: 'M7 9h8v8H7zM9 9V7h8v8h-2',
    close: 'M7 7l10 10M17 7L7 17',
  }

  export type IconName = keyof typeof PATHS
</script>

<script lang="ts">
  let { name, size = 16 }: { name: IconName; size?: number } = $props()
</script>

<svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={PATHS[name]} />
</svg>
