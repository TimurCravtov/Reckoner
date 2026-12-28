import { readdirSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { defineConfig, type Plugin } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

const version = JSON.parse(readFileSync(resolve('package.json'), 'utf8')).version as string

/** Serves the fonts and decoders that pdf.js loads by name (src/lib/preview/pdf.ts) and puts them in the build. */
function pdfFiles(): Plugin {
  const root = resolve('node_modules/pdfjs-dist')
  const files = ['cmaps', 'standard_fonts', 'wasm', 'iccs'].flatMap((dir) => readdirSync(resolve(root, dir)).map((name) => `${dir}/${name}`))
  return {
    name: 'pdf-files',
    configureServer(server) {
      server.middlewares.use('/pdfjs', (req, res, next) => {
        const file = files.find((f) => `/${f}` === req.url)
        if (!file) return next()
        if (file.endsWith('.wasm')) res.setHeader('Content-Type', 'application/wasm')
        if (file.endsWith('.js')) res.setHeader('Content-Type', 'text/javascript')
        res.end(readFileSync(resolve(root, file)))
      })
    },
    generateBundle() {
      for (const file of files) this.emitFile({ type: 'asset', fileName: `pdfjs/${file}`, source: readFileSync(resolve(root, file)) })
    },
  }
}

// Tauri expects a fixed dev port and must not clear the terminal.
export default defineConfig({
  plugins: [svelte(), pdfFiles()],
  // Found only when the first PDF is opened, which would reload the page.
  optimizeDeps: { include: ['pdfjs-dist/legacy/build/pdf.mjs'] },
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
