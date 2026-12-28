<script lang="ts">
  const PATHS = {
    folder: 'M3 6a1 1 0 0 1 1-1h5l2 2h9a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z',
    file: 'M6 3h8l5 5v12a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM14 3v5h5',
    back: 'M19 12H5M11 6l-6 6 6 6',
    forward: 'M5 12h14M13 6l6 6-6 6',
    up: 'M12 19V5M6 11l6-6 6 6',
    refresh: 'M20 11a8 8 0 1 0-2 6M20 4v7h-7',
    newFolder: 'M3 6a1 1 0 0 1 1-1h5l2 2h9a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1zM12 10v6M9 13h6',
    eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
    theme: 'M12 3a9 9 0 1 0 0 18zM12 3a9 9 0 0 1 0 18',
    rename: 'M4 20h4L19 9l-4-4L4 16zM13 7l4 4',
    delete: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13',
    minimize: 'M6 12h12',
    maximize: 'M7 7h10v10H7z',
    restore: 'M7 9h8v8H7zM9 9V7h8v8h-2',
    close: 'M7 7l10 10M17 7L7 17',
  }

  let { name }: { name: keyof typeof PATHS } = $props()
</script>

<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={PATHS[name]} />
</svg>
