import { useId, useMemo, useState } from 'react'
import { Dialog } from '../app/Dialog'
import { parseDelimited, type Delimiter } from '../data/delimited'
import { columnLabel, displayValue } from '../data/format'
import type { DateOrder, Regional } from '../data/regional'
import { emptyWorksheet, rowCount } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { detectDelimiter, detectRegional } from './detect'
import { countData, importRows, suggestHeader, type ImportOptions } from './importData'
import { XLSX_FORMATS, type WorkbookSheet } from './xlsx'

export type ImportSource =
  | { kind: 'text'; name: string; text: string }
  | { kind: 'workbook'; name: string; sheets: WorkbookSheet[] }

interface ImportDialogProps {
  source: ImportSource
  /** The user's formats: the starting point for detection, and how the preview shows values. */
  regional: Regional
  worksheetHasData: boolean
  onImport: (rows: string[][], options: ImportOptions) => void
  onCancel: () => void
}

const PREVIEW_ROWS = 10

const DELIMITER_LABELS: [Delimiter, Localized][] = [
  [',', ui.delimiterComma],
  [';', ui.delimiterSemicolon],
  ['\t', ui.delimiterTab],
  ['|', ui.delimiterPipe],
]
const DATE_LABELS: [DateOrder, Localized][] = [
  ['dmy', ui.dateDmy],
  ['mdy', ui.dateMdy],
  ['ymd', ui.dateYmd],
]

/** The file's rows for a delimiter (text files) or sheet (workbooks). */
const rowsOf = (source: ImportSource, delimiter: Delimiter, sheet: number): string[][] =>
  source.kind === 'text' ? parseDelimited(source.text, delimiter) : (source.sheets[sheet]?.rows ?? [])

/** Layout and formats detected for a set of rows, used as the dialog's starting choices. */
function detected(rows: string[][], regional: Regional, isText: boolean) {
  const formats = isText ? detectRegional(rows, regional) : XLSX_FORMATS
  return { formats, header: suggestHeader(rows, formats) }
}

/**
 * Preview a data file and confirm how to read it. Starts from what the file itself
 * suggests (delimiter, decimal separator, date order, header row); every choice
 * can be changed and the preview follows.
 */
export function ImportDialog({ source, regional, worksheetHasData, onImport, onCancel }: ImportDialogProps) {
  const { t, lang } = useI18n()
  const ids = useId()
  const isText = source.kind === 'text'

  const [delimiter, setDelimiter] = useState<Delimiter>(() =>
    source.kind === 'text' ? detectDelimiter(source.text, regional.decimal) : ',',
  )
  const [sheet, setSheet] = useState(0)
  const rows = useMemo(() => rowsOf(source, delimiter, sheet), [source, delimiter, sheet])
  const [choices, setChoices] = useState(() => detected(rows, regional, isText))
  const [mode, setMode] = useState<ImportOptions['mode']>('replace')

  // A new layout re-detects formats and header.
  const changeLayout = (nextDelimiter: Delimiter, nextSheet: number) => {
    setDelimiter(nextDelimiter)
    setSheet(nextSheet)
    setChoices(detected(rowsOf(source, nextDelimiter, nextSheet), regional, isText))
  }

  const textColumns = source.kind === 'workbook' ? source.sheets[sheet]?.textColumns : undefined
  const { header, formats } = choices
  const options: ImportOptions = { header, decimal: formats.decimal, dateOrder: formats.dateOrder, mode, textColumns }

  const { rows: dataRows, columns: columnCount } = useMemo(() => countData(rows, header), [rows, header])
  // A header alone still creates named columns; with no header there must be data.
  const empty = columnCount === 0 || (dataRows === 0 && !header)

  const preview = useMemo(
    () =>
      importRows(emptyWorksheet(), rows.slice(0, PREVIEW_ROWS + (header ? 1 : 0)), {
        header,
        decimal: formats.decimal,
        dateOrder: formats.dateOrder,
        mode: 'replace',
        textColumns,
      }).worksheet,
    [rows, header, formats.decimal, formats.dateOrder, textColumns],
  )
  const previewRows = Math.min(PREVIEW_ROWS, rowCount(preview))
  const count = (n: number) => new Intl.NumberFormat(lang).format(n)

  return (
    <Dialog
      title={`${t(ui.importTitle)}: ${source.name}`}
      onClose={onCancel}
      className="dialog--wide"
      footer={
        <>
          <span className="dialog__summary">
            {empty ? t(ui.importEmpty) : t(ui.importSummary, { rows: count(dataRows), columns: count(columnCount) })}
          </span>
          <button type="button" className="button" onClick={onCancel}>
            {t(ui.cancel)}
          </button>
          <button type="button" className="button button--primary" disabled={empty} onClick={() => onImport(rows, options)}>
            {t(ui.importButton)}
          </button>
        </>
      }
    >
      <div className="import__options">
        {source.kind === 'workbook' && source.sheets.length > 1 && (
          <label className="field">
            <span className="field__label">{t(ui.importSheet)}</span>
            <select value={sheet} onChange={(event) => changeLayout(delimiter, Number(event.target.value))}>
              {source.sheets.map((s, i) => (
                <option key={s.name} value={i}>
                  {s.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {isText && (
          <>
            <label className="field">
              <span className="field__label">{t(ui.importDelimiter)}</span>
              <select
                value={delimiter}
                onChange={(event) => {
                  const next = DELIMITER_LABELS.find(([value]) => value === event.target.value)?.[0]
                  if (next) changeLayout(next, sheet)
                }}
              >
                {DELIMITER_LABELS.map(([value, label]) => (
                  <option key={value} value={value}>
                    {t(label)}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span className="field__label">{t(ui.importDecimal)}</span>
              <select
                value={choices.formats.decimal}
                onChange={(event) =>
                  setChoices({ ...choices, formats: { ...choices.formats, decimal: event.target.value === ',' ? ',' : '.' } })
                }
              >
                <option value=".">{t(ui.decimalPoint)}</option>
                <option value=",">{t(ui.decimalComma)}</option>
              </select>
            </label>
            <label className="field">
              <span className="field__label">{t(ui.importDates)}</span>
              <select
                value={choices.formats.dateOrder}
                onChange={(event) => {
                  const order = DATE_LABELS.find(([value]) => value === event.target.value)?.[0]
                  if (order) setChoices({ ...choices, formats: { ...choices.formats, dateOrder: order } })
                }}
              >
                {DATE_LABELS.map(([value, label]) => (
                  <option key={value} value={value}>
                    {t(label)}
                  </option>
                ))}
              </select>
            </label>
          </>
        )}
        <label className="field field--check">
          <input
            type="checkbox"
            checked={choices.header}
            onChange={(event) => setChoices({ ...choices, header: event.target.checked })}
          />
          <span>{t(ui.importHeader)}</span>
        </label>
        {worksheetHasData && (
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.importWhere)}</legend>
            <label>
              <input type="radio" name={`${ids}-mode`} checked={mode === 'replace'} onChange={() => setMode('replace')} />
              {t(ui.importReplace)}
            </label>
            <label>
              <input type="radio" name={`${ids}-mode`} checked={mode === 'append'} onChange={() => setMode('append')} />
              {t(ui.importAppend)}
            </label>
          </fieldset>
        )}
      </div>

      {!empty && (
        <div className="import__preview" tabIndex={0} role="region" aria-labelledby={`${ids}-preview`}>
          <table className="preview">
            <caption id={`${ids}-preview`}>{t(ui.importPreview, { count: String(previewRows) })}</caption>
            <thead>
              <tr>
                <td />
                {preview.columns.map((column, c) => (
                  <th key={c} scope="col" className="preview__label">
                    {columnLabel(c, column)}
                  </th>
                ))}
              </tr>
              <tr>
                <td />
                {preview.columns.map((column, c) => (
                  <th key={c} scope="col" className="preview__name">
                    {column.name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {Array.from({ length: previewRows }, (_, r) => (
                <tr key={r}>
                  <th scope="row" className="preview__row">
                    {r + 1}
                  </th>
                  {preview.columns.map((column, c) => {
                    const value = column.values[r] ?? null
                    const text = r < column.values.length ? displayValue(value, column.type, regional) : ''
                    return (
                      <td key={c} className={column.type === 'text' ? '' : 'preview__num'}>
                        {text}
                      </td>
                    )
                  })}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Dialog>
  )
}
