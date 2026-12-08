// The interface shell in Rust (crates/statlab-web/src/ui/, built by `cargo xtask wasm` into
// src/app/rust/): the app bar with the menus, the status bar, the keyboard shortcuts, and the
// page's language and title. React mounts its parts where v1 drew them, until R10 brings the rest
// of the page into Rust. `loadShell` must finish before the first Shell is made.
import { LANG_STORAGE_KEY } from '../i18n/i18n'
import init, { Shell, type CalcPad, type DialogFrame, type Grid, type Mounted, type OutputPane } from './rust/statlab_interface'

export { Shell, type CalcPad, type DialogFrame, type Grid, type Mounted, type OutputPane }

/** Load the shell's WebAssembly, once. */
export const loadShell = (() => {
  let loading: Promise<unknown> | null = null
  return () => (loading ??= init())
})()

/**
 * What the page says when the shell's WebAssembly could not load (an old browser, a broken
 * download): in the saved language or the browser's, as the shell would choose.
 */
export function showStartFailure(root: HTMLElement, saved: string | null, browser: string): void {
  const spanish = saved === 'es' || (saved !== 'en' && browser.toLowerCase().startsWith('es'))
  const message = document.createElement('p')
  message.className = 'start-failure'
  message.setAttribute('role', 'alert')
  message.textContent = spanish
    ? 'StatLab no pudo iniciar. Recarga la página; si sigue igual, prueba con una versión reciente de Chrome, Edge, Firefox o Safari.'
    : "StatLab couldn't start. Reload the page; if it still fails, try a recent version of Chrome, Edge, Firefox or Safari."
  root.replaceChildren(message)
}

/** The saved language, if storage can be read. */
export function savedLanguage(): string | null {
  try {
    return localStorage.getItem(LANG_STORAGE_KEY)
  } catch {
    return null
  }
}
