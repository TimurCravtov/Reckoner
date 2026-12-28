import { mount } from 'svelte'
import './style.css'
import './lib/platform/platform'
import './lib/settings/settings.svelte' // applies the saved theme
import App from './App.svelte'

export default mount(App, { target: document.getElementById('app')! })
