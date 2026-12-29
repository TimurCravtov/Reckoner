// The person's own scripts (src-tauri/src/scripts.rs).
import { invoke } from '@tauri-apps/api/core'

/** Asks for files. None, if the person changes their mind. */
export const pickScripts = () => invoke<string[]>('script_pick')
/** Runs it in a terminal of its own. */
export const runScript = (path: string) => invoke<void>('script_run', { path })
