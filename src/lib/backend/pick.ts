// Windows' own window for choosing files (src-tauri/src/pick.rs).
import { invoke } from '@tauri-apps/api/core'

/** The paths of what was chosen. None, if the person changes their mind. */
export const pick = (what: 'scripts' | 'files' | 'folders') => invoke<string[]>('pick', { what })
