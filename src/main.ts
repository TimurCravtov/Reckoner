import { getCurrentWindow } from '@tauri-apps/api/window'
import { mount } from 'svelte'
import './style.css'
import './lib/platform/platform'

// Two windows share this page: Reckoner itself, and the island at the top of the screen.
const { default: Page } = await (getCurrentWindow().label === 'isle' ? import('./lib/isle/Isle.svelte') : import('./App.svelte'))

export default mount(Page, { target: document.getElementById('app')! })
