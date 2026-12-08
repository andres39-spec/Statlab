import { useEffect, useId, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from 'react'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import type { MenuEntry, MenuLeaf, MenuNode, Phase, Submenu } from './menus'
import { ariaShortcut, formatShortcut } from './shortcuts'

/** Index path into the menu tree: [top menu, item, sub-item, ...]. */
type Path = readonly number[]

/**
 * How long the pointer must rest on an item before the open submenu changes, so a
 * diagonal move toward an open submenu does not close it on the way across.
 */
const HOVER_DELAY_MS = 150

const pathKey = (path: Path) => path.join('-')

const isNode = (entry: MenuEntry | undefined): entry is MenuNode =>
  entry !== undefined && entry.kind !== 'separator'

const startsWith = (path: Path, prefix: Path) =>
  prefix.length <= path.length && prefix.every((value, i) => path[i] === value)

/** Entries of the menu opened by the node at `path`. The empty path gives the top menus. */
function entriesAt(menus: readonly Submenu[], path: Path): readonly MenuEntry[] {
  let entries: readonly MenuEntry[] = menus
  for (const index of path) {
    const node = entries[index]
    if (node?.kind !== 'submenu') return []
    entries = node.children
  }
  return entries
}

function nodeAt(menus: readonly Submenu[], path: Path): MenuNode | undefined {
  const entry = entriesAt(menus, path.slice(0, -1))[path[path.length - 1]]
  return isNode(entry) ? entry : undefined
}

/** The next item after `from` in direction `step`, wrapping and skipping separators; -1 if none. */
function nextFocusable(entries: readonly MenuEntry[], from: number, step: 1 | -1): number {
  const n = entries.length
  for (let k = 1; k <= n; k++) {
    const i = (((from + step * k) % n) + n) % n
    if (isNode(entries[i])) return i
  }
  return -1
}

const firstFocusable = (entries: readonly MenuEntry[]) => nextFocusable(entries, -1, 1)
const lastFocusable = (entries: readonly MenuEntry[]) => nextFocusable(entries, entries.length, -1)

/** Lowercase and strip accents, so typing "a" finds "Análisis". */
const fold = (text: string) => text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()

const isTypeAhead = (event: KeyboardEvent) =>
  event.key.length === 1 && event.key !== ' ' && !event.ctrlKey && !event.metaKey && !event.altKey

/** The next item after `from` whose label starts with `char`, wrapping; -1 if none. */
function matchFirstChar(
  entries: readonly MenuEntry[],
  from: number,
  char: string,
  labelOf: (node: MenuNode) => string,
): number {
  const target = fold(char)
  const n = entries.length
  for (let k = 1; k <= n; k++) {
    const i = (from + k) % n
    const entry = entries[i]
    if (isNode(entry) && fold(labelOf(entry)).startsWith(target)) return i
  }
  return -1
}

export interface MenuBarProps {
  menus: readonly Submenu[]
  /** Accessible name of the menu bar. */
  label: string
  /** Called with the chosen command and the menus that lead to it, top menu first. */
  onSelect: (leaf: MenuLeaf, trail: readonly MenuNode[]) => void
}

/**
 * Application menu bar following the WAI-ARIA menubar pattern: one tab stop,
 * arrow keys between and within menus, Home/End, Escape, type-ahead, and
 * submenus that open on hover or with the Right arrow.
 */
export function MenuBar({ menus, label, onSelect }: MenuBarProps) {
  const { t } = useI18n()
  const idBase = useId()
  const barRef = useRef<HTMLUListElement>(null)
  const hoverTimer = useRef<number | undefined>(undefined)

  /** Open menus: [] none, [i] top menu i, [i, j] also its submenu at j, and so on. */
  const [openPath, setOpenPathState] = useState<Path>([])
  /** The menu bar item that holds the menu bar's single tab stop. */
  const [activeTop, setActiveTop] = useState(0)
  /** Focus moves after render, once the menu holding the target exists. */
  const [focusRequest, setFocusRequest] = useState<{ path: Path } | null>(null)

  const isOpen = openPath.length > 0
  const itemId = (path: Path) => `${idBase}-${pathKey(path)}`
  const labelOf = (node: MenuNode) => t(node.label)

  /** Open-path key a running hover timer will apply, so pointer moves within one item don't restart it. */
  const pendingHover = useRef<string | null>(null)

  /** A submenu closed by clicking it again, which resting on it must not reopen until the pointer moves on. */
  const closedByClick = useRef<string | null>(null)

  const cancelHover = () => {
    window.clearTimeout(hoverTimer.current)
    pendingHover.current = null
  }
  const setOpenPath = (path: Path) => {
    cancelHover()
    setOpenPathState(path)
  }
  const focusPath = (path: Path) => setFocusRequest({ path })

  useEffect(() => {
    if (!focusRequest) return
    const key = pathKey(focusRequest.path)
    barRef.current?.querySelector<HTMLElement>(`[data-menu-path="${key}"]`)?.focus()
  }, [focusRequest])

  // A press anywhere outside the menu bar closes its menus.
  useEffect(() => {
    if (!isOpen) return
    const onPointerDown = (event: globalThis.PointerEvent) => {
      if (event.target instanceof Node && barRef.current?.contains(event.target)) return
      window.clearTimeout(hoverTimer.current)
      pendingHover.current = null
      setOpenPathState([])
    }
    document.addEventListener('pointerdown', onPointerDown)
    return () => document.removeEventListener('pointerdown', onPointerDown)
  }, [isOpen])

  useEffect(() => {
    const timer = hoverTimer
    return () => window.clearTimeout(timer.current)
  }, [])

  const neighbourTop = (top: number, step: 1 | -1) => (top + step + menus.length) % menus.length

  /** Open the menu of the submenu at `path` and focus its first or last item. */
  const openMenu = (path: Path, focus: 'first' | 'last') => {
    const entries = entriesAt(menus, path)
    const index = focus === 'first' ? firstFocusable(entries) : lastFocusable(entries)
    setOpenPath(path)
    setActiveTop(path[0])
    if (index >= 0) focusPath([...path, index])
  }

  const closeAll = (focusTop?: number) => {
    setOpenPath([])
    if (focusTop !== undefined) focusPath([focusTop])
  }

  /** Close the submenu holding the item at `path` and focus the item that opened it. */
  const closeSubmenuOf = (path: Path) => {
    const opener = path.slice(0, -1)
    setOpenPath(opener.slice(0, -1))
    focusPath(opener)
  }

  const activate = (path: Path) => {
    const trail = path.map((_, depth) => nodeAt(menus, path.slice(0, depth + 1))).filter(isNode)
    const chosen = trail[trail.length - 1]
    if (chosen?.kind !== 'leaf') return
    closeAll(path[0])
    onSelect(chosen, trail)
  }

  // ---- Menu bar items -------------------------------------------------------

  const onTopClick = (event: MouseEvent, top: number) => {
    setActiveTop(top)
    if (openPath[0] === top) closeAll()
    // detail is 0 when Enter or Space produced the click: move into the menu.
    else if (event.detail === 0) openMenu([top], 'first')
    else setOpenPath([top])
  }

  const onTopKeyDown = (event: KeyboardEvent, top: number) => {
    const moveTo = (next: number) => {
      if (isOpen) {
        openMenu([next], 'first')
      } else {
        setActiveTop(next)
        focusPath([next])
      }
    }
    switch (event.key) {
      case 'ArrowRight':
        moveTo(neighbourTop(top, 1))
        break
      case 'ArrowLeft':
        moveTo(neighbourTop(top, -1))
        break
      case 'Home':
        moveTo(0)
        break
      case 'End':
        moveTo(menus.length - 1)
        break
      case 'ArrowDown':
        openMenu([top], 'first')
        break
      case 'ArrowUp':
        openMenu([top], 'last')
        break
      case 'Escape':
        if (!isOpen) return
        closeAll(top)
        break
      default: {
        if (!isTypeAhead(event)) return
        const match = matchFirstChar(menus, top, event.key, labelOf)
        if (match < 0) return
        moveTo(match)
      }
    }
    event.preventDefault()
  }

  // Hover reacts to pointer *movement*, not pointerenter: browsers also fire enter
  // events when a menu opens under a resting pointer, which would steal focus from
  // someone using the keyboard.
  const onTopPointerMove = (event: PointerEvent<HTMLButtonElement>, top: number) => {
    if (event.pointerType === 'touch' || !isOpen || openPath[0] === top) return
    setOpenPath([top])
    setActiveTop(top)
    event.currentTarget.focus()
  }

  // ---- Items inside menus ---------------------------------------------------

  const onItemClick = (event: MouseEvent, path: Path) => {
    if (nodeAt(menus, path)?.kind !== 'submenu') {
      activate(path)
    } else if (event.detail === 0) {
      openMenu(path, 'first')
    } else if (startsWith(openPath, path)) {
      // A second click closes the submenu again, as a second click on the menu bar does.
      closedByClick.current = pathKey(path)
      setOpenPath(path.slice(0, -1))
    } else {
      closedByClick.current = null
      setOpenPath(path)
    }
  }

  const onItemKeyDown = (event: KeyboardEvent, path: Path) => {
    const parent = path.slice(0, -1)
    const entries = entriesAt(menus, parent)
    const index = path[path.length - 1]
    const top = path[0]
    const moveTo = (next: number) => {
      if (next < 0) return
      setOpenPath(parent)
      focusPath([...parent, next])
    }
    switch (event.key) {
      case 'ArrowDown':
        moveTo(nextFocusable(entries, index, 1))
        break
      case 'ArrowUp':
        moveTo(nextFocusable(entries, index, -1))
        break
      case 'Home':
        moveTo(firstFocusable(entries))
        break
      case 'End':
        moveTo(lastFocusable(entries))
        break
      case 'ArrowRight':
        if (nodeAt(menus, path)?.kind === 'submenu') openMenu(path, 'first')
        else openMenu([neighbourTop(top, 1)], 'first')
        break
      case 'ArrowLeft':
        if (path.length > 2) closeSubmenuOf(path)
        else openMenu([neighbourTop(top, -1)], 'first')
        break
      case 'Escape':
        if (path.length > 2) closeSubmenuOf(path)
        else closeAll(top)
        break
      case 'Tab':
        // Let the browser move focus on, out of the menu bar.
        closeAll()
        return
      default: {
        if (!isTypeAhead(event)) return
        const match = matchFirstChar(entries, index, event.key, labelOf)
        if (match < 0) return
        moveTo(match)
      }
    }
    event.preventDefault()
  }

  const onItemPointerMove = (event: PointerEvent<HTMLButtonElement>, path: Path) => {
    if (event.pointerType === 'touch') return
    if (document.activeElement !== event.currentTarget) event.currentTarget.focus()
    if (closedByClick.current === pathKey(path)) return
    closedByClick.current = null
    // Resting on a submenu opens it; resting on a command closes its open siblings.
    const target = nodeAt(menus, path)?.kind === 'submenu' ? path : path.slice(0, -1)
    const key = pathKey(target)
    if (key === pathKey(openPath)) {
      // Back on the open branch (e.g. reached the submenu diagonally): keep it.
      cancelHover()
      return
    }
    if (key === pendingHover.current) return
    cancelHover()
    pendingHover.current = key
    hoverTimer.current = window.setTimeout(() => {
      pendingHover.current = null
      setOpenPathState(target)
    }, HOVER_DELAY_MS)
  }

  // ---- Rendering ------------------------------------------------------------

  const renderMenu = (opener: Path) => (
    <ul role="menu" aria-labelledby={itemId(opener)} className="menu">
      {entriesAt(menus, opener).map((entry, index) => {
        if (entry.kind === 'separator') {
          return <li key={`separator-${index}`} role="separator" className="menu__separator" />
        }
        const path = [...opener, index]
        const isSubmenu = entry.kind === 'submenu'
        const expanded = isSubmenu && startsWith(openPath, path)
        return (
          <li key={entry.id} role="none" className="menu__entry">
            <button
              type="button"
              role="menuitem"
              id={itemId(path)}
              data-menu-path={pathKey(path)}
              tabIndex={-1}
              className="menu__item"
              aria-haspopup={isSubmenu ? 'menu' : undefined}
              aria-expanded={isSubmenu ? expanded : undefined}
              aria-keyshortcuts={entry.kind === 'leaf' && entry.shortcut ? ariaShortcut(entry.shortcut) : undefined}
              onClick={(event) => onItemClick(event, path)}
              onKeyDown={(event) => onItemKeyDown(event, path)}
              onPointerMove={(event) => onItemPointerMove(event, path)}
            >
              <span className="menu__label">{t(entry.label)}</span>
              {isSubmenu ? (
                <span className="menu__chevron" aria-hidden="true">
                  ›
                </span>
              ) : entry.phase ? (
                <PhaseBadge phase={entry.phase} />
              ) : entry.shortcut ? (
                <span className="menu__shortcut" aria-hidden="true">
                  {formatShortcut(entry.shortcut)}
                </span>
              ) : null}
            </button>
            {expanded && renderMenu(path)}
          </li>
        )
      })}
    </ul>
  )

  return (
    <ul ref={barRef} role="menubar" aria-label={label} className="menubar">
      {menus.map((menu, top) => {
        const expanded = openPath[0] === top
        return (
          <li key={menu.id} role="none" className="menubar__entry">
            <button
              type="button"
              role="menuitem"
              id={itemId([top])}
              data-menu-path={pathKey([top])}
              tabIndex={top === activeTop ? 0 : -1}
              className="menubar__item"
              aria-haspopup="menu"
              aria-expanded={expanded}
              onClick={(event) => onTopClick(event, top)}
              onKeyDown={(event) => onTopKeyDown(event, top)}
              onPointerMove={(event) => onTopPointerMove(event, top)}
            >
              {t(menu.label)}
            </button>
            {expanded && renderMenu([top])}
          </li>
        )
      })}
    </ul>
  )
}

/** Shows which build phase delivers a command that is not built yet. */
function PhaseBadge({ phase }: { phase: Phase }) {
  const { t } = useI18n()
  const later = phase === 'Later'
  return (
    <>
      <span className="menu__phase" aria-hidden="true">
        {later ? t(ui.laterBadge) : phase}
      </span>
      <span className="sr-only">, {later ? t(ui.laterComing) : t(ui.phaseComing, { phase })}</span>
    </>
  )
}
