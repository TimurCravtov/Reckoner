import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

const version = JSON.parse(readFileSync(resolve('package.json'), 'utf8')).version as string

// Tauri expects a fixed dev port and must not clear the terminal.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  define: { __APP_VERSION__: JSON.stringify(version) },
  server: {
    // IPv4 loopback: `adb reverse` (the phone's dev app) reaches the dev server there, and `localhost` may mean IPv6 only.
    host: '127.0.0.1',
    // Not Tauri's usual 1420, so another app's dev server can run at the same time.
    port: 1430,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**', '**/dist/**'] },
  },
  build: { target: 'es2022' },
})
