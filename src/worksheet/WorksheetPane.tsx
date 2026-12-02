import { useCallback, useId, useMemo, useState } from 'react'
import { columnLabel } from '../data/format'
import { regionalFor, type Regional } from '../data/regional'
import { browserStore, type WorksheetStore } from '../data/storage'
import type { EditResult, Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import { useWorksheet } from './useWorksheet'
import { WorksheetGrid } from './WorksheetGrid'

const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.userAgent)

interface WorksheetPaneProps {
  /** Where the worksheet is kept between visits. Defaults to the browser's IndexedDB. */
  store?: WorksheetStore
  /** Number and date conventions. Default: the browser's locale. */
  regional?: Regional
}

export function WorksheetPane({ store, regional }: WorksheetPaneProps) {
  const { t } = useI18n()
  const titleId = useId()
  const activeStore = useMemo(() => store ?? browserStore(), [store])
  const formats = useMemo(() => regional ?? regionalFor(navigator.language), [regional])
  const sheet = useWorksheet(activeStore)
  const [notice, setNotice] = useState('')

  const { edit } = sheet
  const handleEdit = useCallback(
    (change: (worksheet: Worksheet) => EditResult) => {
      const result = edit(change)
      const conversion = result.conversions[0]
      if (conversion) setNotice(t(ui.convertedToText, { column: columnLabel(conversion.column), undo: isMac ? '⌘Z' : 'Ctrl+Z' }))
      else if (!result.error) setNotice('')
      return result
    },
    [edit, t],
  )

  return (
    <section className="pane" aria-labelledby={titleId}>
      <header className="pane__header">
        <h2 id={titleId} className="pane__title">
          {t(ui.worksheet)}
        </h2>
        <p className="pane__note">{t(ui.worksheetHint, { undo: isMac ? '⌘Z' : 'Ctrl+Z' })}</p>
        <p className="pane__notice" role="status">
          {notice}
        </p>
      </header>
      <div className="pane__body pane__body--grid">
        <WorksheetGrid
          worksheet={sheet.worksheet}
          regional={formats}
          labelledBy={titleId}
          onEdit={handleEdit}
          onUndo={sheet.undo}
          onRedo={sheet.redo}
          onDuplicateName={(name) => setNotice(t(ui.duplicateName, { name }))}
        />
      </div>
    </section>
  )
}
