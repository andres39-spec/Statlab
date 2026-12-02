import { useId } from 'react'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'

const COLUMNS = 12
const ROWS = 30

/**
 * Empty, read-only grid that holds the worksheet's place in the layout.
 * The real worksheet (typed columns, paste, import) replaces it later in P0.
 */
export function WorksheetPreview() {
  const { t } = useI18n()
  const titleId = useId()
  const columns = Array.from({ length: COLUMNS }, (_, i) => `C${i + 1}`)
  const rows = Array.from({ length: ROWS }, (_, i) => i + 1)

  return (
    <section className="pane" aria-labelledby={titleId}>
      <header className="pane__header">
        <h2 id={titleId} className="pane__title">
          {t(ui.worksheet)}
        </h2>
        <p className="pane__note">{t(ui.worksheetNote)}</p>
      </header>
      {/* Focusable so keyboard users can scroll the grid. */}
      <div className="pane__body worksheet" tabIndex={0}>
        <table className="grid" aria-labelledby={titleId}>
          <thead>
            <tr>
              <th scope="col" className="grid__corner">
                <span className="sr-only">{t(ui.row)}</span>
              </th>
              {columns.map((name) => (
                <th key={name} scope="col">
                  {name}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row}>
                <th scope="row">{row}</th>
                {columns.map((name) => (
                  <td key={name} />
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  )
}
