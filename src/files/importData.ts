import { parseInput } from '../data/parse'
import type { DateOrder, Regional } from '../data/regional'
import { emptyWorksheet, pasteBlock, usedColumnCount, writeBlock, type EditResult, type Worksheet } from '../data/worksheet'
import { largest } from '../data/extent'

export interface ImportOptions {
  /** The first row holds column names. */
  header: boolean
  decimal: Regional['decimal']
  dateOrder: DateOrder
  /** Replace the worksheet, or add the new columns after the last used one. */
  mode: 'replace' | 'append'
  /** Columns (0 = the file's first) to keep as text, such as Excel cells stored as text. */
  textColumns?: readonly number[]
}

const isBlankRow = (row: readonly string[]) => row.every((cell) => cell.trim() === '')

/** Put a file's rows into the worksheet. Blank rows at the end of the file are ignored. */
export function importRows(worksheet: Worksheet, rows: readonly (readonly string[])[], options: ImportOptions): EditResult {
  let end = rows.length
  while (end > 0 && isBlankRow(rows[end - 1])) end--
  const block = rows.slice(0, end)

  const base = options.mode === 'replace' ? emptyWorksheet() : worksheet
  const left = options.mode === 'replace' ? 0 : usedColumnCount(worksheet)
  const regional: Regional = { decimal: options.decimal, dateOrder: options.dateOrder }
  const textColumns = options.textColumns ?? []
  if (block.length === 0) return { worksheet: base, conversions: [] }
  if (options.header) return pasteBlock(base, -1, left, block, regional, undefined, textColumns)
  return writeBlock(base, 0, left, block, regional, textColumns)
}

/** Whether the first row looks like column names: some text, and no numbers or dates. */
export function suggestHeader(rows: readonly (readonly string[])[], regional: Regional): boolean {
  const first = rows[0]
  if (!first || isBlankRow(first)) return false
  return first.every((cell) => cell.trim() === '' || parseInput(cell, regional).kind === 'text')
}

/** How many data rows and columns a file holds, for summaries. Blank rows at the end are not counted. */
export function countData(rows: readonly (readonly string[])[], header: boolean): { rows: number; columns: number } {
  let end = rows.length
  while (end > 0 && isBlankRow(rows[end - 1])) end--
  return {
    rows: Math.max(0, end - (header ? 1 : 0)),
    columns: largest(rows.slice(0, end).map((row) => row.length), 0),
  }
}
