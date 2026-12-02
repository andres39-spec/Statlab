/** A Ctrl shortcut (Cmd on a Mac), such as Ctrl+S or Ctrl+Shift+S. */
export interface Shortcut {
  key: string
  shift?: boolean
}

export const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.userAgent)

/** As shown in a menu: "Ctrl+Shift+S", or "⇧⌘S" on a Mac. */
export const formatShortcut = (shortcut: Shortcut, mac = isMac): string =>
  mac ? `${shortcut.shift ? '⇧' : ''}⌘${shortcut.key.toUpperCase()}` : `Ctrl+${shortcut.shift ? 'Shift+' : ''}${shortcut.key.toUpperCase()}`

/** As announced through aria-keyshortcuts: "Control+Shift+S" or "Meta+Shift+S". */
export const ariaShortcut = (shortcut: Shortcut, mac = isMac): string =>
  `${mac ? 'Meta' : 'Control'}+${shortcut.shift ? 'Shift+' : ''}${shortcut.key.toUpperCase()}`

export const matchesShortcut = (event: KeyboardEvent, shortcut: Shortcut, mac = isMac): boolean =>
  (mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey) &&
  !event.altKey &&
  event.shiftKey === Boolean(shortcut.shift) &&
  event.key.toLowerCase() === shortcut.key.toLowerCase()

/** Undo shortcut for help text. */
export const undoKeys = (mac = isMac) => (mac ? '⌘Z' : 'Ctrl+Z')
