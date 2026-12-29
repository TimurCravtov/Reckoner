import { getCurrentWindow } from '@tauri-apps/api/window'
import { mount, type Component } from 'svelte'
import './style.css'
import './lib/platform/platform'

// Three windows share this page: Reckoner itself, the island at the edge of the screen, and the island's settings.
const pages: Record<string, () => Promise<{ default: Component }>> = {
  isle: () => import('./lib/isle/Isle.svelte'),
  'isle-settings': () => import('./lib/isle/SettingsWindow.svelte'),
}
const { default: Page } = await (pages[getCurrentWindow().label] ?? (() => import('./App.svelte')))()

export default mount(Page, { target: document.getElementById('app')! })
