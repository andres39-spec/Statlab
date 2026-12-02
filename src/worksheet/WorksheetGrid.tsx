import { useVirtualizer } from '@tanstack/react-virtual'
import {
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type MouseEvent,
  type PointerEvent,
} from 'react'
import { columnLabel, displayValue, formatValue } from '../data/format'
import type { Regional } from '../data/regional'
import { parseTsv, toTsv } from '../data/tsv'
import {
  clearRange,
  pasteBlock,
  renameColumn,
  rowCount,
  writeBlock,
  type EditResult,
  type Range,
  type Worksheet,
} from '../data/worksheet'
import { detectRegional } from '../files/detect'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'

export const ROW_HEIGHT = 24
export const COL_WIDTH = 104
export const ROW_HEADER_WIDTH = 52
/** Column labels (C1, C2...) plus column names. */
const HEADER_HEIGHT = 2 * ROW_HEIGHT
const MAX_ROWS = 1_000_000
const MAX_COLS = 4_000

/** Row -1 is the column-name row. */
interface Cell {
  row: number
  col: number
}

interface Editing extends Cell {
  value: string
  original: string
  /** Typing over a cell ("replace") lets arrow keys commit and move, as in Excel; F2 or double-click ("edit") leaves them to the caret. */
  mode: 'replace' | 'edit'
}

export interface WorksheetGridProps {
  worksheet: Worksheet
  regional: Regional
  /** Id of the element that names the grid. */
  labelledBy: string
  /** Apply an edit to the current worksheet and record it for undo. */
  onEdit: (edit: (worksheet: Worksheet) => EditResult) => EditResult
  onUndo: () => void
  onRedo: () => void
  onDuplicateName: (name: string) => void
  /** The selected cells, whenever they change. */
  onSelectionChange?: (range: Range) => void
}

const clamp = ({ row, col }: Cell): Cell => ({
  row: Math.min(Math.max(row, -1), MAX_ROWS - 1),
  col: Math.min(Math.max(col, 0), MAX_COLS - 1),
})

/** A key that types a character: plain, Shift, Option (Mac) and AltGr (Ctrl+Alt) count; Ctrl or Cmd shortcuts do not. */
const isPrintable = (event: KeyboardEvent) =>
  event.key.length === 1 && !event.metaKey && !(event.ctrlKey && !event.altKey)

/**
 * The worksheet: a spreadsheet-style grid that only renders the cells in view.
 * Follows the WAI-ARIA grid pattern: one tab stop, aria-activedescendant for the
 * current cell, arrow keys to move, Shift to extend the selection.
 */
export function WorksheetGrid({
  worksheet,
  regional,
  labelledBy,
  onEdit,
  onUndo,
  onRedo,
  onDuplicateName,
  onSelectionChange,
}: WorksheetGridProps) {
  const { t } = useI18n()
  const idBase = useId()
  const gridRef = useRef<HTMLDivElement>(null)
  const [active, setActive] = useState<Cell>({ row: 0, col: 0 })
  const [anchor, setAnchor] = useState<Cell>({ row: 0, col: 0 })
  const [editing, setEditingState] = useState<Editing | null>(null)
  // Blur and key handlers must see the latest edit synchronously.
  const editingRef = useRef<Editing | null>(null)
  const dragging = useRef(false)

  const setEditing = (next: Editing | null) => {
    editingRef.current = next
    setEditingState(next)
  }

  const dataRows = rowCount(worksheet)
  const lastRow = Math.max(dataRows - 1, 0)
  const lastCol = Math.max(worksheet.columns.length - 1, 0)
  const rowsShown = Math.min(MAX_ROWS, Math.max(dataRows + 100, 200, active.row + 50))
  const colsShown = Math.min(MAX_COLS, Math.max(worksheet.columns.length + 10, 26, active.col + 5))
  const contentWidth = ROW_HEADER_WIDTH + colsShown * COL_WIDTH

  // TanStack Virtual returns fresh functions each render, which the React Compiler cannot memoize.
  // StatLab does not use the React Compiler, so the warning does not apply.
  // eslint-disable-next-line react/incompatible-library
  const rows = useVirtualizer({
    count: rowsShown,
    getScrollElement: () => gridRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 8,
    scrollMargin: HEADER_HEIGHT,
  })
  // eslint-disable-next-line react/incompatible-library
  const cols = useVirtualizer({
    horizontal: true,
    count: colsShown,
    getScrollElement: () => gridRef.current,
    estimateSize: () => COL_WIDTH,
    overscan: 3,
    scrollMargin: ROW_HEADER_WIDTH,
  })

  const selection: Range = {
    top: Math.min(anchor.row, active.row),
    bottom: Math.max(anchor.row, active.row),
    left: Math.min(anchor.col, active.col),
    right: Math.max(anchor.col, active.col),
  }
  const { top, bottom, left, right } = selection
  useEffect(() => {
    onSelectionChange?.({ top, bottom, left, right })
  }, [onSelectionChange, top, bottom, left, right])
  const inSelection = (row: number, col: number) =>
    row >= selection.top && row <= selection.bottom && col >= selection.left && col <= selection.right
  const cellId = (row: number, col: number) => `${idBase}-${row}-${col}`

  /** What a cell shows: blank past the end of its column, * for a missing number or date. */
  const cellText = useCallback(
    (row: number, col: number) => {
      const column = worksheet.columns[col]
      if (!column || row >= column.values.length) return ''
      return displayValue(column.values[row], column.type, regional)
    },
    [worksheet, regional],
  )

  const select = (cell: Cell, extend = false) => {
    const next = clamp(cell)
    setActive(next)
    if (!extend) setAnchor(next)
  }

  // Keep the current cell in view, below the sticky headers and right of the row numbers.
  useLayoutEffect(() => {
    const grid = gridRef.current
    if (!grid) return
    if (active.row >= 0) {
      const top = HEADER_HEIGHT + active.row * ROW_HEIGHT
      if (top < grid.scrollTop + HEADER_HEIGHT) grid.scrollTop = top - HEADER_HEIGHT
      else if (top + ROW_HEIGHT > grid.scrollTop + grid.clientHeight) grid.scrollTop = top + ROW_HEIGHT - grid.clientHeight
    }
    const left = ROW_HEADER_WIDTH + active.col * COL_WIDTH
    if (left < grid.scrollLeft + ROW_HEADER_WIDTH) grid.scrollLeft = left - ROW_HEADER_WIDTH
    else if (left + COL_WIDTH > grid.scrollLeft + grid.clientWidth) grid.scrollLeft = left + COL_WIDTH - grid.clientWidth
  }, [active])

  // ---- Editing ----------------------------------------------------------------

  const startEdit = (cell: Cell, mode: Editing['mode'], initial?: string) => {
    const column = worksheet.columns[cell.col]
    // The editor holds the value in full, not shortened as the cell shows it.
    const shown =
      cell.row === -1
        ? (column?.name ?? '')
        : !column || cell.row >= column.values.length
          ? ''
          : formatValue(column.values[cell.row], column.type, regional)
    const original = shown === '*' ? '' : shown
    setActive(cell)
    setAnchor(cell)
    setEditing({ ...cell, mode, original, value: initial ?? original })
  }

  const commit = (move?: { rows: number; cols: number }) => {
    const current = editingRef.current
    if (!current) return
    setEditing(null)
    if (current.value !== current.original) {
      if (current.row === -1) {
        const result = onEdit((ws) => renameColumn(ws, current.col, current.value))
        if (result.error === 'duplicate-name') onDuplicateName(current.value.trim())
      } else {
        onEdit((ws) => writeBlock(ws, current.row, current.col, [[current.value]], regional))
      }
    }
    if (move) select({ row: current.row + move.rows, col: current.col + move.cols })
    gridRef.current?.focus()
  }

  const cancelEdit = () => {
    setEditing(null)
    gridRef.current?.focus()
  }

  const editorRef = useCallback((input: HTMLInputElement | null) => {
    if (input && document.activeElement !== input) {
      input.focus()
      input.setSelectionRange(input.value.length, input.value.length)
    }
  }, [])

  const onEditorKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    const current = editingRef.current
    if (!current || event.nativeEvent.isComposing) return // Let an input method finish composing first.
    const arrows: Record<string, { rows: number; cols: number }> = {
      ArrowUp: { rows: -1, cols: 0 },
      ArrowDown: { rows: 1, cols: 0 },
      ArrowLeft: { rows: 0, cols: -1 },
      ArrowRight: { rows: 0, cols: 1 },
    }
    if (event.key === 'Enter') commit({ rows: event.shiftKey ? -1 : 1, cols: 0 })
    else if (event.key === 'Tab') commit({ rows: 0, cols: event.shiftKey ? -1 : 1 })
    else if (event.key === 'Escape') cancelEdit()
    else if (event.key in arrows && current.mode === 'replace') commit(arrows[event.key])
    else return
    event.preventDefault()
  }

  // ---- Keyboard ---------------------------------------------------------------

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.target !== event.currentTarget) return // Keys typed into the cell editor.
    const mod = event.ctrlKey || event.metaKey
    const extend = event.shiftKey
    const { row, col } = active

    if (mod && !event.altKey) {
      const key = event.key.toLowerCase()
      if (key === 'z' || key === 'y' || key === 'a') {
        if (key === 'a') {
          setAnchor({ row: 0, col: 0 })
          setActive({ row: lastRow, col: lastCol })
        } else if (key === 'y' || event.shiftKey) {
          onRedo()
        } else {
          onUndo()
        }
        event.preventDefault()
        return
      }
      // Ctrl/Cmd with arrows, Home or End jumps (below); other shortcuts such as copy and paste pass through.
      if (!event.key.startsWith('Arrow') && event.key !== 'Home' && event.key !== 'End') return
    }

    const page = Math.max(1, Math.floor((gridRef.current?.clientHeight ?? 0) / ROW_HEIGHT) - 3)
    const columnEnd = Math.max((worksheet.columns[col]?.values.length ?? 1) - 1, 0)
    switch (event.key) {
      case 'ArrowDown':
        select({ row: mod ? columnEnd : row + 1, col }, extend)
        break
      case 'ArrowUp':
        select({ row: mod ? 0 : row - 1, col }, extend)
        break
      case 'ArrowRight':
        select({ row, col: mod ? lastCol : col + 1 }, extend)
        break
      case 'ArrowLeft':
        select({ row, col: mod ? 0 : col - 1 }, extend)
        break
      case 'Home':
        select({ row: mod ? 0 : row, col: 0 }, extend)
        break
      case 'End':
        select({ row: mod ? lastRow : row, col: lastCol }, extend)
        break
      case 'PageDown':
        select({ row: row + page, col }, extend)
        break
      case 'PageUp':
        select({ row: row - page, col }, extend)
        break
      case 'Enter':
        select({ row: row + (event.shiftKey ? -1 : 1), col })
        break
      case 'F2':
        startEdit(active, 'edit')
        break
      case 'Delete':
      case 'Backspace':
        onEdit((ws) => ({ worksheet: clearRange(ws, selection), conversions: [] }))
        break
      case 'Escape':
        setAnchor(active)
        break
      default:
        if (mod || !isPrintable(event)) return
        startEdit(active, 'replace', event.key)
    }
    event.preventDefault()
  }

  // ---- Mouse --------------------------------------------------------------------

  const hitCell = (target: EventTarget): Cell | null => {
    const element = target instanceof Element ? target.closest('[data-row]') : null
    if (!element || !gridRef.current?.contains(element)) return null
    return { row: Number(element.getAttribute('data-row')), col: Number(element.getAttribute('data-col')) }
  }

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return
    const hit = hitCell(event.target)
    if (!hit) return
    const current = editingRef.current
    if (current && hit.row === current.row && hit.col === current.col) return // Clicking inside the editor.
    if (hit.row === -2) {
      // Column label: select the whole column (Shift extends across columns).
      setAnchor({ row: lastRow, col: event.shiftKey ? anchor.col : hit.col })
      setActive({ row: 0, col: hit.col })
    } else if (hit.col === -1) {
      // Row number: select the whole row.
      setAnchor({ row: event.shiftKey ? anchor.row : hit.row, col: lastCol })
      setActive({ row: hit.row, col: 0 })
    } else {
      select(hit, event.shiftKey)
      dragging.current = true
    }
  }

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!dragging.current) return
    if ((event.buttons & 1) === 0) {
      dragging.current = false
      return
    }
    const hit = hitCell(event.target)
    if (hit && hit.row >= -1 && hit.col >= 0 && (hit.row !== active.row || hit.col !== active.col)) setActive(hit)
  }

  useEffect(() => {
    const stop = () => {
      dragging.current = false
    }
    window.addEventListener('pointerup', stop)
    return () => window.removeEventListener('pointerup', stop)
  }, [])

  const onDoubleClick = (event: MouseEvent<HTMLDivElement>) => {
    const hit = hitCell(event.target)
    if (hit && hit.row >= -1 && hit.col >= 0) startEdit(hit, 'edit')
  }

  // ---- Clipboard ------------------------------------------------------------------

  // Latest values for the document-level clipboard listeners.
  const clipboardState = useRef({ worksheet, selection, regional, onEdit })
  useLayoutEffect(() => {
    clipboardState.current = { worksheet, selection, regional, onEdit }
  })

  useEffect(() => {
    const ownsFocus = () => document.activeElement === gridRef.current

    const selectionText = () => {
      const { worksheet: ws, selection: range } = clipboardState.current
      const lines: string[][] = []
      for (let row = range.top; row <= range.bottom; row++) {
        const line: string[] = []
        for (let col = range.left; col <= range.right; col++) {
          if (row === -1) {
            line.push(ws.columns[col]?.name ?? '')
          } else {
            const column = ws.columns[col]
            const value = column?.values[row] ?? null
            line.push(value === null || !column ? '' : formatValue(value, column.type, clipboardState.current.regional))
          }
        }
        lines.push(line)
      }
      return toTsv(lines)
    }

    const onCopy = (event: ClipboardEvent) => {
      if (!ownsFocus() || !event.clipboardData) return
      event.clipboardData.setData('text/plain', selectionText())
      event.preventDefault()
    }
    const onCut = (event: ClipboardEvent) => {
      if (!ownsFocus() || !event.clipboardData) return
      onCopy(event)
      const { selection: range } = clipboardState.current
      clipboardState.current.onEdit((ws) => ({ worksheet: clearRange(ws, range), conversions: [] }))
    }
    const onPaste = (event: ClipboardEvent) => {
      if (!ownsFocus()) return
      const text = event.clipboardData?.getData('text/plain')
      if (!text) return
      event.preventDefault()
      const { selection: range, regional: reg } = clipboardState.current
      const block = parseTsv(text)
      // Read numbers and dates the way the pasted block itself writes them (1,5 from a Spanish Excel).
      const formats = detectRegional(block, reg)
      const fill = { rows: range.bottom - range.top + 1, cols: range.right - range.left + 1 }
      clipboardState.current.onEdit((ws) => pasteBlock(ws, range.top, range.left, block, formats, fill))
      const corner = { row: range.top, col: range.left }
      setActive(corner)
      setAnchor(corner)
    }

    // Safari only offers copy, cut and paste for a non-editable element when the
    // matching before* event is cancelled; other browsers ignore this.
    const enableCommand = (event: Event) => {
      if (ownsFocus()) event.preventDefault()
    }

    const listeners: [string, (event: never) => void][] = [
      ['copy', onCopy],
      ['cut', onCut],
      ['paste', onPaste],
      ['beforecopy', enableCommand],
      ['beforecut', enableCommand],
      ['beforepaste', enableCommand],
    ]
    for (const [type, listener] of listeners) document.addEventListener(type, listener as EventListener)
    return () => {
      for (const [type, listener] of listeners) document.removeEventListener(type, listener as EventListener)
    }
  }, [])

  // ---- Rendering --------------------------------------------------------------------

  const virtualRows = rows.getVirtualItems()
  const virtualCols = cols.getVirtualItems()

  const renderEditor = (row: number, col: number) =>
    editing && editing.row === row && editing.col === col ? (
      <input
        ref={editorRef}
        className="ws__editor"
        aria-label={row === -1 ? t(ui.columnNameOf, { column: columnLabel(col) }) : `${columnLabel(col)}, ${t(ui.row)} ${row + 1}`}
        value={editing.value}
        spellCheck={false}
        autoComplete="off"
        onChange={(event) => {
          const current = editingRef.current
          if (current) setEditing({ ...current, value: event.target.value })
        }}
        onKeyDown={onEditorKeyDown}
        onBlur={() => commit()}
      />
    ) : null

  return (
    <div
      ref={gridRef}
      role="grid"
      className="ws"
      tabIndex={0}
      aria-labelledby={labelledBy}
      aria-rowcount={rowsShown + 2}
      aria-colcount={colsShown + 1}
      aria-multiselectable="true"
      aria-activedescendant={editing ? undefined : cellId(active.row, active.col)}
      onKeyDown={onKeyDown}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onDoubleClick={onDoubleClick}
    >
      <div className="ws__content" style={{ width: contentWidth, height: HEADER_HEIGHT + rowsShown * ROW_HEIGHT }}>
        <div role="rowgroup" className="ws__head" style={{ width: contentWidth }}>
          <div role="row" aria-rowindex={1} className="ws__row">
            <div role="columnheader" aria-colindex={1} className="ws__corner">
              <span className="sr-only">{t(ui.row)}</span>
            </div>
            {virtualCols.map(({ index, start }) => (
              <div
                key={index}
                role="columnheader"
                aria-colindex={index + 2}
                data-row={-2}
                data-col={index}
                className={`ws__label${index >= selection.left && index <= selection.right ? ' is-marked' : ''}`}
                style={{ left: start }}
              >
                {columnLabel(index, worksheet.columns[index])}
              </div>
            ))}
          </div>
          <div role="row" aria-rowindex={2} className="ws__row">
            <div role="rowheader" aria-colindex={1} className="ws__corner ws__corner--names">
              <span className="sr-only">{t(ui.columnNames)}</span>
            </div>
            {virtualCols.map(({ index, start }) => {
              const selected = inSelection(-1, index)
              const isActive = active.row === -1 && active.col === index
              return (
                <div
                  key={index}
                  id={cellId(-1, index)}
                  role="columnheader"
                  aria-colindex={index + 2}
                  aria-selected={selected}
                  data-row={-1}
                  data-col={index}
                  className={`ws__name${selected ? ' is-selected' : ''}${isActive ? ' is-active' : ''}`}
                  style={{ left: start }}
                >
                  {renderEditor(-1, index) ?? worksheet.columns[index]?.name}
                </div>
              )
            })}
          </div>
        </div>

        <div role="rowgroup" className="ws__body" style={{ width: contentWidth, height: rowsShown * ROW_HEIGHT }}>
          {virtualRows.map(({ index: row, start }) => (
            <div
              key={row}
              role="row"
              aria-rowindex={row + 3}
              className="ws__row"
              style={{ top: start - HEADER_HEIGHT, width: contentWidth }}
            >
              <div
                role="rowheader"
                aria-colindex={1}
                data-row={row}
                data-col={-1}
                className={`ws__rowhead${row >= selection.top && row <= selection.bottom ? ' is-marked' : ''}`}
              >
                {row + 1}
              </div>
              {virtualCols.map(({ index: col, start: left }) => {
                const column = worksheet.columns[col]
                const text = cellText(row, col)
                const selected = inSelection(row, col)
                const isActive = active.row === row && active.col === col
                const kind = text === '*' ? 'missing' : column?.type === 'text' ? 'text' : 'num'
                return (
                  <div
                    key={col}
                    id={cellId(row, col)}
                    role="gridcell"
                    aria-colindex={col + 2}
                    aria-selected={selected}
                    data-row={row}
                    data-col={col}
                    className={`ws__cell ws__cell--${kind}${selected ? ' is-selected' : ''}${isActive ? ' is-active' : ''}`}
                    style={{ left }}
                  >
                    {renderEditor(row, col) ?? text}
                  </div>
                )
              })}
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}
