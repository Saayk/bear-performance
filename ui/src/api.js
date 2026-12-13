// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Calls into the Rust backend. Outside Tauri (plain `vite` in a browser) it falls back to sample
// data so the interface can be previewed and tested without Windows changes.
import { invoke } from '@tauri-apps/api/core'

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

let mock
export async function call(command, args) {
  if (inTauri) return invoke(command, args)
  mock ??= (await import('./mock.js')).default
  return mock(command, args)
}

export async function windowAction(action) {
  if (!inTauri) return
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const w = getCurrentWindow()
  if (action === 'minimize') return w.minimize()
  if (action === 'maximize') return w.toggleMaximize()
  if (action === 'close') return w.close()
}
