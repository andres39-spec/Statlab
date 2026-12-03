// A data file given to the command line, read into a worksheet the way File › Import data and
// File › Open project read it in the app: the delimiter, decimal mark, date order and column names
// of a text file detected, an Excel sheet's cells as they are, a project's worksheet and results.
import { parseDelimited } from '../data/delimited'
import type { Regional } from '../data/regional'
import { emptyWorksheet, type Worksheet } from '../data/worksheet'
import { decodeText, detectDelimiter, detectRegional } from '../files/detect'
import { importRows, suggestHeader } from '../files/importData'
import { parseProject, type OpenedProject, type ProjectError } from '../files/project'
import { readWorkbook, XLSX_FORMATS } from '../files/xlsx'

export interface DataFile {
  worksheet: Worksheet
  /** The project, when the file is one: its details, results and report settings. */
  project?: OpenedProject
}

export type DataError =
  | { kind: 'data-kind' }
  | { kind: 'sheet-option' }
  | { kind: 'no-sheet'; sheet: string; sheets: string[] }
  | { kind: 'project'; error: ProjectError }
  | { kind: 'unreadable'; detail: string }

export interface DataOptions {
  /** The user's formats: the starting point for detecting a text file's. */
  regional: Regional
  /** The Excel sheet to read; the first when not given. */
  sheet?: string
  /** Whether the first row holds column names; detected when not given. */
  header?: boolean
}

const TEXT = ['.csv', '.tsv', '.txt']

const extension = (name: string) => /\.[^./\\]+$/.exec(name)?.[0].toLowerCase() ?? ''

function rowsToWorksheet(rows: string[][], formats: Regional, header: boolean | undefined, textColumns?: readonly number[]): Worksheet {
  const withNames = header ?? suggestHeader(rows, formats)
  return importRows(emptyWorksheet(), rows, { header: withNames, decimal: formats.decimal, dateOrder: formats.dateOrder, mode: 'replace', textColumns }).worksheet
}

export async function readDataFile(name: string, bytes: Uint8Array, options: DataOptions): Promise<DataFile | { error: DataError }> {
  const kind = extension(name)
  if (kind === '.xlsx') {
    let sheets
    try {
      sheets = await readWorkbook(bytes.slice().buffer)
    } catch (error) {
      return { error: { kind: 'unreadable', detail: error instanceof Error ? error.message : String(error) } }
    }
    const sheet = options.sheet === undefined ? sheets[0] : sheets.find((each) => each.name === options.sheet)
    if (!sheet) return { error: { kind: 'no-sheet', sheet: options.sheet ?? '', sheets: sheets.map((each) => each.name) } }
    return { worksheet: rowsToWorksheet(sheet.rows, XLSX_FORMATS, options.header, sheet.textColumns) }
  }
  if (options.sheet !== undefined && (kind === '.statlab' || TEXT.includes(kind))) return { error: { kind: 'sheet-option' } }
  if (kind === '.statlab') {
    const opened = parseProject(decodeText(bytes).text)
    if ('error' in opened) return { error: { kind: 'project', error: opened.error } }
    return { worksheet: opened.worksheet, project: opened }
  }
  if (!TEXT.includes(kind)) return { error: { kind: 'data-kind' } }
  const { text } = decodeText(bytes)
  const rows = parseDelimited(text, detectDelimiter(text, options.regional.decimal))
  return { worksheet: rowsToWorksheet(rows, detectRegional(rows, options.regional), options.header) }
}
