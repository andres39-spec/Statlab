import { useCallback, useId, useLayoutEffect, useRef, useState, type DragEvent } from 'react'
import type { Grid } from '../app/shell'
import { undoKeys } from '../app/shortcuts'
import { useMounted } from '../app/useMounted'
import { columnLabel } from '../data/format'
import type { Regional } from '../data/regional'
import type { EditResult, Range, Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import { applyGridEdit, type GridEdit } from './gridEdit'
import type { WorksheetState } from './useWorksheet'

interface WorksheetPaneProps {
  sheet: WorksheetState
  /** Number and date conventions for typing and display. */
  regional: Regional
  /** A file dropped on the worksheet, to open or import. */
  onDropFile?: (file: File) => void
  /** The selected cells, whenever they change. */
  onSelectionChange?: (range: Range) => void
}

const carriesFiles = (event: DragEvent) => event.dataTransfer.types.includes('Files')

export function WorksheetPane({ sheet, regional, onDropFile, onSelectionChange }: WorksheetPaneProps) {
  const { t, shell } = useI18n()
  const titleId = useId()
  const [notice, setNotice] = useState('')
  const [dropping, setDropping] = useState(false)

  const { edit } = sheet
  const handleEdit = useCallback(
    (change: (worksheet: Worksheet) => EditResult) => {
      const result = edit(change)
      const conversion = result.conversions[0]
      if (conversion) setNotice(t(ui.convertedToText, { column: columnLabel(conversion.column), undo: undoKeys() }))
      else if (!result.error) setNotice('')
      return result
    },
    [edit, t],
  )

  // The grid is the Rust shell's; it reaches the latest worksheet, conventions and callbacks
  // through refs, and is told when the worksheet or the conventions change.
  const latest = useRef({ sheet, regional, handleEdit, onSelectionChange, t })
  useLayoutEffect(() => {
    latest.current = { sheet, regional, handleEdit, onSelectionChange, t }
  })
  const grid = useRef<Grid | null>(null)
  const host = useMounted((parent) => {
    const mounted = shell.mountGrid(parent, titleId, latest.current.sheet.worksheet, latest.current.regional, {
      edit: (edit: GridEdit) => latest.current.handleEdit((ws) => applyGridEdit(ws, edit, latest.current.regional)),
      undo: () => latest.current.sheet.undo(),
      redo: () => latest.current.sheet.redo(),
      duplicateName: (name: string) => setNotice(latest.current.t(ui.duplicateName, { name })),
      selectionChange: (range: Range) => latest.current.onSelectionChange?.(range),
    })
    grid.current = mounted
    return {
      unmount: () => {
        grid.current = null
        mounted.free()
      },
    }
  })
  useLayoutEffect(() => grid.current?.setWorksheet(sheet.worksheet), [sheet.worksheet])
  useLayoutEffect(() => grid.current?.setRegional(regional), [regional])

  const dropHandlers = onDropFile && {
    onDragOver: (event: DragEvent) => {
      if (!carriesFiles(event)) return
      event.preventDefault()
      event.dataTransfer.dropEffect = 'copy'
      setDropping(true)
    },
    onDragLeave: (event: DragEvent) => {
      if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setDropping(false)
    },
    onDrop: (event: DragEvent) => {
      if (!carriesFiles(event)) return
      event.preventDefault()
      setDropping(false)
      const file = event.dataTransfer.files[0]
      if (file) onDropFile(file)
    },
  }

  return (
    <section className={`pane${dropping ? ' pane--dropping' : ''}`} aria-labelledby={titleId} {...dropHandlers}>
      <header className="pane__header">
        <h2 id={titleId} className="pane__title">
          {t(ui.worksheet)}
        </h2>
        <p className="pane__note">{t(ui.worksheetHint, { undo: undoKeys() })}</p>
        <p className="pane__notice" role="status">
          {notice}
        </p>
      </header>
      <div className="pane__body pane__body--grid">
        <div className="shell-part" ref={host} />
        {dropping && (
          <div className="pane__drop" aria-hidden="true">
            {t(ui.dropHint)}
          </div>
        )}
      </div>
    </section>
  )
}
