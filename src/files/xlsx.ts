import { columnLabel, formatDate } from '../data/format'
import type { Regional } from '../data/regional'
import { rowCount, usedColumnCount, type Worksheet } from '../data/worksheet'
import { largest } from '../data/extent'

/**
 * Formats of the text readWorkbook produces: decimal points and ISO dates,
 * whatever the user's locale. Import workbook rows with these.
 */
export const XLSX_FORMATS = { decimal: '.', dateOrder: 'ymd' } as const satisfies Regional

export interface WorkbookSheet {
  name: string
  /** Every cell as text, in XLSX_FORMATS. */
  rows: string[][]
  /** Columns holding numbers stored as text in Excel ('0012'), which should stay text. */
  textColumns: number[]
}

const looksNumeric = (text: string) => /^\s*[+-]?(\d|\.\d)/.test(text)

function cellText(value: unknown): string {
  if (value === null || value === undefined) return ''
  if (typeof value === 'number') return Number.isFinite(value) ? String(value) : ''
  if (typeof value === 'boolean') return value ? 'TRUE' : 'FALSE'
  if (value instanceof Date) return Number.isNaN(value.getTime()) ? '' : formatDate(value.getTime(), XLSX_FORMATS)
  return String(value)
}

/** Read every sheet of an .xlsx workbook. The reader is loaded only when needed. */
export async function readWorkbook(input: Blob | ArrayBuffer): Promise<WorkbookSheet[]> {
  const { default: readXlsxFile } = await import('read-excel-file/universal')
  const sheets = await readXlsxFile(input, { trim: false })
  return sheets.map(({ sheet, data }) => {
    const width = largest(data.map((row) => row.length), 0)
    const rows = data.map((row) => Array.from({ length: width }, (_, c) => cellText(row[c])))
    const textColumns: number[] = []
    for (let c = 0; c < width; c++) {
      // Below the first row (which may be names), any numeric-looking text cell marks the column.
      if (data.slice(1).some((row) => typeof row[c] === 'string' && looksNumeric(row[c] as string))) textColumns.push(c)
    }
    return { name: sheet, rows, textColumns }
  })
}

const hasTime = (timestamp: number) => timestamp % 86_400_000 !== 0

/**
 * The worksheet as an .xlsx workbook with one sheet, "Data": a bold header row of
 * column names, then real number, text and date cells. The writer is loaded only when needed.
 */
export async function worksheetToXlsx(worksheet: Worksheet): Promise<Blob> {
  const { default: writeExcelFile } = await import('write-excel-file/universal')
  const columns = worksheet.columns.slice(0, usedColumnCount(worksheet))
  const header = columns.map((column, i) => ({ value: column.name || columnLabel(i), type: String, fontWeight: 'bold' as const }))
  const rows = Array.from({ length: rowCount(worksheet) }, (_, row) =>
    columns.map((column) => {
      const value = column.values[row] ?? null
      if (value === null) return null
      if (typeof value === 'string') return { value, type: String }
      if (column.type === 'date') {
        return { value: new Date(value), type: Date, format: hasTime(value) ? 'yyyy-mm-dd hh:mm:ss' : 'yyyy-mm-dd' }
      }
      return { value, type: Number }
    }),
  )
  return writeExcelFile([header, ...rows], {
    sheet: 'Data',
    columns: columns.map(() => ({ width: 14 })),
    stickyRowsCount: 1,
  }).toBlob()
}
