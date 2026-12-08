// The interface shell in Rust (crates/statlab-web/src/ui/, built by `cargo xtask wasm` into
// src/app/rust/): the app bar with the menus, the status bar, the keyboard shortcuts, and the
// page's language and title. React mounts its parts where v1 drew them, until R10 brings the rest
// of the page into Rust. `loadShell` must finish before the first Shell is made.
import init, { Shell, type DialogFrame, type Mounted } from './rust/statlab_interface'

export { Shell, type DialogFrame, type Mounted }

/** Load the shell's WebAssembly, once. */
export const loadShell = (() => {
  let loading: Promise<unknown> | null = null
  return () => (loading ??= init())
})()
