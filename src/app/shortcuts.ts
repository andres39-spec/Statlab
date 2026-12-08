// Since R8 the menus' shortcuts are shown, announced and matched by the Rust shell
// (crates/statlab-web/src/shell.rs); what is left here serves the help texts of v1's React parts.

/** A Ctrl shortcut (Cmd on a Mac), such as Ctrl+S or Ctrl+Shift+S. */
export interface Shortcut {
  key: string
  shift?: boolean
}

export const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.userAgent)

/** Undo shortcut for help text. */
export const undoKeys = (mac = isMac) => (mac ? '⌘Z' : 'Ctrl+Z')
