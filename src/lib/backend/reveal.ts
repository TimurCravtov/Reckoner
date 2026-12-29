// "Show in folder" of other apps (src-tauri/src/reveal.rs).
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

/** Null where there is no Explorer to do it instead of. */
export const revealIsOn = () => invoke<boolean | null>('reveal_is_on')
export const turnReveal = (on: boolean) => invoke<void>('reveal_turn', { on })
/** The file that another app wants to show, once. */
export const takeRevealed = () => invoke<string | null>('reveal_take')
export const onReveal = (tell: () => void) => listen('reveal', tell)
