import { useCallback, useId, useState, type DragEvent } from 'react'
import { undoKeys } from '../app/shortcuts'
import { columnLabel } from '../data/format'
import type { Regional } from '../data/regional'
import type { EditResult, Range, Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import type { WorksheetState } from './useWorksheet'
import { WorksheetGrid } from './WorksheetGrid'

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
  const { t } = useI18n()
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
        <WorksheetGrid
          worksheet={sheet.worksheet}
          regional={regional}
          labelledBy={titleId}
          onEdit={handleEdit}
          onUndo={sheet.undo}
          onRedo={sheet.redo}
          onDuplicateName={(name) => setNotice(t(ui.duplicateName, { name }))}
          onSelectionChange={onSelectionChange}
        />
        {dropping && (
          <div className="pane__drop" aria-hidden="true">
            {t(ui.dropHint)}
          </div>
        )}
      </div>
    </section>
  )
}
