import { formatValue } from './format'
import { inferType, parseInput, type ParsedCell } from './parse'
import type { Regional } from './regional'
import { largest } from './extent'

export type ColumnType = 'numeric' | 'text' | 'date'

/** A number (numeric column), a UTC timestamp (date column), a string (text column), or missing. */
export type CellValue = number | string | null

export interface Column {
  name: string
  type: ColumnType
  /**
   * The column's rows. Missing values (null) inside it are part of it, at its end too, so
   * they count as missing (N*); cells past the end are outside the column and show blank.
   */
  values: readonly CellValue[]
}

/** Columns are addressed by position (C1 is index 0). Worksheets are never mutated. */
export interface Worksheet {
  columns: readonly Column[]
}

/** Inclusive cell range. Row -1 is the column-name row. */
export interface Range {
  top: number
  left: number
  bottom: number
  right: number
}

/** A column whose type changed because of an edit, so the interface can say so. */
export interface Conversion {
  column: number
  from: ColumnType
  to: ColumnType
}

export interface EditResult {
  worksheet: Worksheet
  conversions: Conversion[]
  error?: 'duplicate-name'
}

const EMPTY_COLUMN: Column = { name: '', type: 'numeric', values: [] }

export const emptyWorksheet = (): Worksheet => ({ columns: [] })

export const rowCount = (worksheet: Worksheet): number =>
  worksheet.columns.reduce((rows, column) => Math.max(rows, column.values.length), 0)

export const cellAt = (worksheet: Worksheet, row: number, column: number): CellValue =>
  worksheet.columns[column]?.values[row] ?? null

export const hasData = (column: Column): boolean => column.values.some((value) => value !== null)

/** Columns up to the last one that has rows (even if all missing) or a name. */
export function usedColumnCount(worksheet: Worksheet): number {
  let count = worksheet.columns.length
  while (count > 0 && worksheet.columns[count - 1].values.length === 0 && !worksheet.columns[count - 1].name) count--
  return count
}

const unchanged = (worksheet: Worksheet): EditResult => ({ worksheet, conversions: [] })

/** Drop missing values from the end of `values` while `drop(row)` allows it. */
function trimEnd(values: CellValue[], drop: (row: number) => boolean): CellValue[] {
  let end = values.length
  while (end > 0 && values[end - 1] === null && drop(end - 1)) end--
  return end === values.length ? values : values.slice(0, end)
}

/** The worksheet's columns, padded with empty ones up to `count`. */
function columnsUpTo(worksheet: Worksheet, count: number): Column[] {
  const columns = [...worksheet.columns]
  while (columns.length < count) columns.push(EMPTY_COLUMN)
  return columns
}

const fits = (cells: readonly ParsedCell[], type: ColumnType) =>
  cells.every((cell) => cell.kind === 'missing' || (type === 'numeric' ? cell.kind === 'number' : cell.kind === 'date'))

function cellValue(text: string, parsed: ParsedCell, type: ColumnType): CellValue {
  if (type === 'text') {
    const trimmed = text.trim()
    return trimmed === '' ? null : trimmed // In text columns only a blank is missing; * is text.
  }
  if (type === 'numeric') return parsed.kind === 'number' ? parsed.value : null
  return parsed.kind === 'date' ? parsed.value : null
}

/**
 * Write a block of typed or pasted text with its top-left cell at (top, left).
 * An empty column takes its type from what is written. Text written into a numeric
 * or date column turns it into a text column (reported in `conversions`); numbers
 * written into a text column are kept as text.
 */
export function writeBlock(
  worksheet: Worksheet,
  top: number,
  left: number,
  block: readonly (readonly string[])[],
  regional: Regional,
  /** Block columns (0 = the block's first column) to keep as text, such as Excel cells stored as text ('0012'). */
  textColumns: readonly number[] = [],
): EditResult {
  const width = largest(block.map((row) => row.length), 0)
  if (block.length === 0 || width === 0) return unchanged(worksheet)
  const columns = columnsUpTo(worksheet, left + width)
  const conversions: Conversion[] = []

  for (let c = 0; c < width; c++) {
    const index = left + c
    const column = columns[index]
    const raw = block.map((row) => row[c] ?? '')
    const parsed = raw.map((text) => parseInput(text, regional))

    let type = column.type
    let values: CellValue[] = [...column.values]
    const forceText = textColumns.includes(c) && parsed.some((cell) => cell.kind !== 'missing')
    if (!hasData(column)) {
      type = forceText ? 'text' : (inferType(parsed) ?? column.type)
    } else if (type !== 'text' && (forceText || !fits(parsed, type))) {
      conversions.push({ column: index, from: type, to: 'text' })
      values = values.map((value) => (value === null ? null : formatValue(value, type, regional)))
      type = 'text'
    }

    const length = column.values.length
    for (let r = 0; r < raw.length; r++) values[top + r] = cellValue(raw[r], parsed[r], type)
    for (let i = 0; i < values.length; i++) if (values[i] === undefined) values[i] = null
    // The column now ends at its old end or at the last cell written with something in it, a * included.
    // Blank cells clear: written at the end, they shorten the column; past the end, they never lengthen it.
    const blank = (row: number) => (row >= top && row < top + raw.length ? raw[row - top].trim() === '' : row >= length)
    columns[index] = { ...column, type, values: trimEnd(values, blank) }
  }
  return { worksheet: { columns }, conversions }
}

/** `name`, or `name_2`, `name_3`... if a column already uses it (`taken` holds lower-case names). */
export function uniqueName(name: string, taken: ReadonlySet<string>): string {
  if (!taken.has(name.toLowerCase())) return name
  for (let n = 2; ; n++) {
    const candidate = `${name}_${n}`
    if (!taken.has(candidate.toLowerCase())) return candidate
  }
}

/** Set the names of consecutive columns from `left`, making each unique (ignoring case). */
function writeNames(worksheet: Worksheet, left: number, names: readonly string[]): Worksheet {
  const columns = columnsUpTo(worksheet, left + names.length)
  const inRange = (j: number) => j >= left && j < left + names.length
  const taken = new Set(columns.filter((c, j) => !inRange(j) && c.name).map((c) => c.name.toLowerCase()))
  names.forEach((raw, i) => {
    let name = raw.trim()
    if (name) {
      name = uniqueName(name, taken)
      taken.add(name.toLowerCase())
    }
    columns[left + i] = { ...columns[left + i], name }
  })
  return { columns }
}

/** A first row of text sitting above at least one column of numbers or dates. */
function looksLikeHeader(block: readonly (readonly string[])[], regional: Regional): boolean {
  if (block.length < 2) return false
  const width = largest(block.map((row) => row.length))
  const first = block[0]
  for (let c = 0; c < width; c++) {
    if (parseInput(first[c] ?? '', regional).kind !== 'text') return false
  }
  for (let c = 0; c < width; c++) {
    const below = inferType(block.slice(1).map((row) => parseInput(row[c] ?? '', regional)))
    if (below === 'numeric' || below === 'date') return true
  }
  return false
}

/**
 * Paste a block at (top, left). Pasting into the name row (top = -1) takes names
 * from the block's first row. Pasting at the top of empty columns does the same
 * when the first row looks like a header. A single value pasted over a larger
 * selection (`fill`) fills it.
 */
export function pasteBlock(
  worksheet: Worksheet,
  top: number,
  left: number,
  block: readonly (readonly string[])[],
  regional: Regional,
  fill?: { rows: number; cols: number },
  textColumns: readonly number[] = [],
): EditResult {
  if (block.length === 0) return unchanged(worksheet)
  let data = block
  if (fill && top >= 0 && block.length === 1 && block[0].length === 1 && (fill.rows > 1 || fill.cols > 1)) {
    data = Array.from({ length: fill.rows }, () => Array<string>(fill.cols).fill(block[0][0]))
  }
  const width = largest(data.map((row) => row.length))
  const targetsEmpty = () => worksheet.columns.slice(left, left + width).every((column) => !hasData(column))

  let names: readonly string[] | null = null
  let start = top
  if (top === -1) {
    names = data[0]
    data = data.slice(1)
    start = 0
  } else if (top === 0 && targetsEmpty() && looksLikeHeader(data, regional)) {
    names = data[0]
    data = data.slice(1)
  }

  const result = writeBlock(worksheet, start, left, data, regional, textColumns)
  return names ? { ...result, worksheet: writeNames(result.worksheet, left, names) } : result
}

/** Clear a range of cells (and names, if it includes the name row). Column types stay. */
export function clearRange(worksheet: Worksheet, range: Range): Worksheet {
  let changed = false
  const columns = worksheet.columns.map((column, index) => {
    if (index < range.left || index > range.right) return column
    let next = column
    const from = Math.max(range.top, 0)
    const to = Math.min(range.bottom, column.values.length - 1)
    if (from <= to && column.values.slice(from, to + 1).some((value) => value !== null)) {
      const values = [...column.values]
      values.fill(null, from, to + 1)
      // Cleared cells at the end leave the column; a missing value above them stays.
      next = { ...next, values: trimEnd(values, (row) => row >= from && row <= to) }
    }
    if (range.top === -1 && next.name !== '') next = { ...next, name: '' }
    if (next !== column) changed = true
    return next
  })
  return changed ? { columns } : worksheet
}

/** Name one column. Names are unique, ignoring case; a clash leaves the worksheet as it was. */
export function renameColumn(worksheet: Worksheet, index: number, raw: string): EditResult {
  const name = raw.trim()
  const lower = name.toLowerCase()
  const clash = name !== '' && worksheet.columns.some((c, j) => j !== index && c.name.toLowerCase() === lower)
  if (clash) return { ...unchanged(worksheet), error: 'duplicate-name' }
  if (name === (worksheet.columns[index]?.name ?? '')) return unchanged(worksheet)
  const columns = columnsUpTo(worksheet, index + 1)
  columns[index] = { ...columns[index], name }
  return unchanged({ columns })
}
