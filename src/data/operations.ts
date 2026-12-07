import { columnLabel, formatValue } from './format'
import { parseDate, parseNumber } from './parse'
import type { Regional } from './regional'
import { rowCount, uniqueName, writeBlock, type CellValue, type Column, type ColumnType, type Worksheet } from './worksheet'

/**
 * The Data and Calc menu operations. Every function returns a new worksheet and
 * leaves the one it was given unchanged, so each operation is one undo step.
 */

const EMPTY: Column = { name: '', type: 'numeric', values: [] }
const DAY_MS = 86_400_000
/** Excel's day number for 1970-01-01 (its dates count days from 1899-12-30). */
const EXCEL_EPOCH_OFFSET = 25569

/**
 * A column's values at `rows`, in that order. Rows past the column's end are not part of
 * it: at the end of the result they are left out, elsewhere they become missing values.
 * Missing values that were in the column stay, at the end too.
 */
function pick(values: readonly CellValue[], rows: readonly number[]): CellValue[] {
  let end = rows.length
  while (end > 0 && rows[end - 1] >= values.length) end--
  return rows.slice(0, end).map((row) => values[row] ?? null)
}

const withColumns = (worksheet: Worksheet, count: number): Column[] => {
  const columns = [...worksheet.columns]
  while (columns.length < count) columns.push(EMPTY)
  return columns
}

/**
 * Put a column at `index`, creating empty columns before it if needed. A name
 * already used by another column gets a number added (Width_2).
 */
export function storeColumn(worksheet: Worksheet, index: number, column: Column): Worksheet {
  const columns = withColumns(worksheet, index + 1)
  const taken = new Set(columns.filter((c, j) => j !== index && c.name).map((c) => c.name.toLowerCase()))
  const name = column.name ? uniqueName(column.name, taken) : ''
  columns[index] = { ...column, name, values: [...column.values] }
  return { columns }
}

// ---- Sort ---------------------------------------------------------------------------

export interface SortKey {
  column: number
  descending: boolean
}

const collator = new Intl.Collator(undefined, { numeric: true })

/**
 * Reorder the rows of `columns` by the key columns. Stable; missing values go last
 * in either direction; text sorts naturally (Line 2 before Line 10).
 */
export function sortRows(worksheet: Worksheet, columns: readonly number[], keys: readonly SortKey[]): Worksheet {
  const involved = [...columns, ...keys.map((k) => k.column)]
  const rows = Math.max(0, ...involved.map((i) => worksheet.columns[i]?.values.length ?? 0))
  const order = Array.from({ length: rows }, (_, i) => i)
  const cell = (column: number, row: number) => worksheet.columns[column]?.values[row] ?? null
  order.sort((a, b) => {
    for (const key of keys) {
      const [x, y] = [cell(key.column, a), cell(key.column, b)]
      if (x === null || y === null) {
        if (x !== y) return x === null ? 1 : -1
        continue
      }
      const c = typeof x === 'string' || typeof y === 'string' ? collator.compare(String(x), String(y)) : x - y
      if (c !== 0) return key.descending ? -c : c
    }
    return a - b
  })
  const result = [...worksheet.columns]
  for (const index of new Set(columns)) {
    const column = worksheet.columns[index]
    if (!column) continue
    result[index] = { ...column, values: pick(column.values, order) }
  }
  return { columns: result }
}

// ---- Rows ---------------------------------------------------------------------------

/** Keep only the rows `keep` accepts (0-based), across every column. */
export function filterRows(worksheet: Worksheet, keep: (row: number) => boolean): Worksheet {
  const rows = rowCount(worksheet)
  const kept = Array.from({ length: rows }, (_, row) => row).filter(keep)
  return {
    columns: worksheet.columns.map((column) => ({
      ...column,
      values: pick(column.values, kept),
    })),
  }
}

/** Delete rows first..last (0-based, inclusive). */
export const deleteRows = (worksheet: Worksheet, first: number, last: number): Worksheet =>
  filterRows(worksheet, (row) => row < first || row > last)

/** Insert `count` empty rows before row `at` (0-based). */
export function insertRows(worksheet: Worksheet, at: number, count: number): Worksheet {
  return {
    columns: worksheet.columns.map((column) => {
      if (column.values.length <= at) return column
      const values = [...column.values]
      values.splice(at, 0, ...Array<CellValue>(count).fill(null))
      return { ...column, values }
    }),
  }
}

/**
 * Row numbers typed by a person, 1-based: "1:5, 8, 10:12" (commas, semicolons or
 * spaces between parts). Returns sorted 0-based rows, or null if it cannot be read.
 */
export function parseRowList(text: string): number[] | null {
  const parts = text.split(/[,;\s]+/).filter(Boolean)
  if (parts.length === 0) return null
  const rows = new Set<number>()
  for (const part of parts) {
    const match = /^(\d+)(?::(\d+))?$/.exec(part)
    if (!match) return null
    const [a, b] = [Number(match[1]), Number(match[2] ?? match[1])]
    // Past 2^53, row++ no longer moves on, so such numbers are not read.
    if (a < 1 || b < 1 || !Number.isSafeInteger(a) || !Number.isSafeInteger(b) || Math.abs(b - a) > 1_000_000) return null
    for (let row = Math.min(a, b); row <= Math.max(a, b); row++) rows.add(row - 1)
  }
  return [...rows].sort((x, y) => x - y)
}

// ---- Columns ------------------------------------------------------------------------

export function insertColumns(worksheet: Worksheet, at: number, count: number): Worksheet {
  const columns = withColumns(worksheet, at)
  columns.splice(at, 0, ...Array<Column>(count).fill(EMPTY))
  return { columns }
}

export const deleteColumns = (worksheet: Worksheet, first: number, last: number): Worksheet => ({
  columns: worksheet.columns.filter((_, index) => index < first || index > last),
})

// ---- Stack and unstack ---------------------------------------------------------------

/** A column's name, or its label (C3) if it has none. */
const nameOf = (worksheet: Worksheet, index: number) => worksheet.columns[index]?.name || columnLabel(index)

/**
 * Stack columns into one, top to bottom, at `target`; optionally a `subscripts`
 * column records which column each value came from. Mixed types stack as text.
 */
export function stackColumns(
  worksheet: Worksheet,
  sources: readonly number[],
  options: { target: number; subscripts: number | null; names: [string, string] },
  regional: Regional,
): Worksheet {
  const columns = sources.map((i) => worksheet.columns[i] ?? EMPTY)
  const types = new Set(columns.filter((c) => c.values.some((v) => v !== null)).map((c) => c.type))
  const type: ColumnType = types.size === 1 ? [...types][0] : types.size === 0 ? 'numeric' : 'text'
  const stacked: CellValue[] = []
  const subscripts: CellValue[] = []
  columns.forEach((column, k) => {
    for (const value of column.values) {
      stacked.push(type === 'text' && value !== null && column.type !== 'text' ? formatValue(value, column.type, regional) : value)
      subscripts.push(nameOf(worksheet, sources[k]))
    }
  })
  let result = storeColumn(worksheet, options.target, { name: options.names[0], type, values: stacked })
  if (options.subscripts !== null) {
    result = storeColumn(result, options.subscripts, { name: options.names[1], type: 'text', values: subscripts })
  }
  return result
}

/**
 * Split one column into a column per subscript value, in order of first appearance,
 * from `at` onward. Rows whose subscript is missing are left out.
 */
export function unstackColumn(worksheet: Worksheet, valuesIndex: number, byIndex: number, at: number, regional: Regional): Worksheet {
  const source = worksheet.columns[valuesIndex] ?? EMPTY
  const by = worksheet.columns[byIndex] ?? EMPTY
  const groups = new Map<string, CellValue[]>()
  const rows = Math.max(source.values.length, by.values.length)
  for (let row = 0; row < rows; row++) {
    const key = by.values[row] ?? null
    if (key === null) continue
    const label = formatValue(key, by.type, regional)
    if (!groups.has(label)) groups.set(label, [])
    groups.get(label)?.push(source.values[row] ?? null)
  }
  let result = worksheet
  let index = at
  for (const [label, values] of groups) {
    result = storeColumn(result, index++, { name: `${nameOf(worksheet, valuesIndex)}_${label}`, type: source.type, values })
  }
  return result
}

// ---- Recode ---------------------------------------------------------------------------

export interface RecodeRule {
  /** A value, a range "low:high" (numbers and dates), or * for missing. */
  from: string
  to: string
}

/**
 * Replace values by rules into column `target` (which may be the column itself).
 * Values no rule matches are kept. The result is typed from what it holds, as
 * if typed in: all numbers make a numeric column, any text makes a text column.
 */
export function recodeColumn(
  worksheet: Worksheet,
  index: number,
  rules: readonly RecodeRule[],
  target: number,
  regional: Regional,
): { worksheet: Worksheet } {
  const column = worksheet.columns[index] ?? EMPTY
  const read = (text: string): number | null =>
    column.type === 'date' ? parseDate(text, regional.dateOrder) : parseNumber(text, regional.decimal)
  const matchers = rules.map((rule) => {
    const from = rule.from.trim()
    if (from === '*') return (value: CellValue) => value === null
    if (column.type === 'text') return (value: CellValue) => value === from
    const range = /^(.+?):(.+)$/.exec(from)
    const [low, high] = range ? [read(range[1]), read(range[2])] : [read(from), read(from)]
    if (low === null || high === null) return () => false
    return (value: CellValue) => typeof value === 'number' && value >= Math.min(low, high) && value <= Math.max(low, high)
  })
  const rows = column.values.length
  const texts = Array.from({ length: rows }, (_, row) => {
    const value = column.values[row] ?? null
    const rule = matchers.findIndex((matches) => matches(value))
    if (rule >= 0) return [rules[rule].to]
    return [value === null ? '' : formatValue(value, column.type, regional)]
  })
  const name = target === index ? column.name : ''
  const cleared = storeColumn(worksheet, target, { name, type: 'numeric', values: [] })
  return { worksheet: writeBlock(cleared, 0, target, texts, regional).worksheet }
}

// ---- Change data type ------------------------------------------------------------------

/**
 * Convert a column to another type. Text becomes numbers or dates where it reads as
 * one (the rest become missing and are counted in `failed`). Dates and numbers
 * convert through Excel's day numbers, so 46358.5 is 2 Dec 2026, 12:00.
 */
export function changeColumnType(
  worksheet: Worksheet,
  index: number,
  to: ColumnType,
  regional: Regional,
): { worksheet: Worksheet; failed: number } {
  const column = worksheet.columns[index] ?? EMPTY
  if (column.type === to) return { worksheet, failed: 0 }
  let failed = 0
  const convert = (value: CellValue): CellValue => {
    if (value === null) return null
    if (to === 'text') return formatValue(value, column.type, regional)
    if (typeof value === 'number') {
      return to === 'numeric' ? value / DAY_MS + EXCEL_EPOCH_OFFSET : Math.round((value - EXCEL_EPOCH_OFFSET) * DAY_MS)
    }
    const read = to === 'numeric' ? parseNumber(value, regional.decimal) : parseDate(value, regional.dateOrder)
    if (read === null) failed++
    return read
  }
  const values = column.values.map(convert)
  return { worksheet: storeColumn(worksheet, index, { ...column, type: to, values }), failed }
}

// ---- Dates ----------------------------------------------------------------------------

export type DatePart = 'year' | 'quarter' | 'month' | 'day' | 'weekday' | 'week' | 'hour' | 'minute' | 'second' | 'date'

/** ISO 8601 week number: weeks start on Monday, and week 1 holds the year's first Thursday. */
function isoWeek(date: Date): number {
  const thursday = new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate()))
  thursday.setUTCDate(thursday.getUTCDate() + 3 - ((thursday.getUTCDay() + 6) % 7))
  const yearStart = Date.UTC(thursday.getUTCFullYear(), 0, 1)
  return Math.floor((thursday.getTime() - yearStart) / DAY_MS / 7) + 1
}

const PARTS: Record<Exclude<DatePart, 'date'>, (d: Date) => number> = {
  year: (d) => d.getUTCFullYear(),
  quarter: (d) => Math.floor(d.getUTCMonth() / 3) + 1,
  month: (d) => d.getUTCMonth() + 1,
  day: (d) => d.getUTCDate(),
  weekday: (d) => ((d.getUTCDay() + 6) % 7) + 1,
  week: isoWeek,
  hour: (d) => d.getUTCHours(),
  minute: (d) => d.getUTCMinutes(),
  second: (d) => d.getUTCSeconds(),
}

/** Take one part of a date column into column `target`: numbers, or the date without its time. */
export function extractDatePart(worksheet: Worksheet, index: number, part: DatePart, target: number): Worksheet {
  const column = worksheet.columns[index] ?? EMPTY
  const values = column.values.map((value) => {
    if (typeof value !== 'number') return null
    return part === 'date' ? Math.floor(value / DAY_MS) * DAY_MS : PARTS[part](new Date(value))
  })
  return storeColumn(worksheet, target, { name: '', type: part === 'date' ? 'date' : 'numeric', values })
}

// ---- Patterned data -------------------------------------------------------------------

export interface Pattern {
  first: number
  last: number
  step: number
  /** How many times each value repeats in a row. */
  eachTimes: number
  /** How many times the whole list repeats. */
  listTimes: number
}

const MAX_PATTERN = 1_000_000

/** A sequence like 1 1 2 2 3 3 1 1 2 2 3 3, or null if the pattern is invalid or too long. */
export function patternedValues({ first, last, step, eachTimes, listTimes }: Pattern): number[] | null {
  const valid = [first, last, step].every(Number.isFinite) && step !== 0 && (last - first) * step >= 0
  if (!valid || !Number.isInteger(eachTimes) || !Number.isInteger(listTimes) || eachTimes < 1 || listTimes < 1) return null
  const count = Math.floor(Math.abs(last - first) / Math.abs(step) + 1e-9) + 1
  if (count * eachTimes * listTimes > MAX_PATTERN) return null
  // first + k·step, rounded to the step's decimals so 0.1 steps do not drift (0.30000000000000004).
  const decimals = Math.max(...[first, step].map((x) => (String(x).split('.')[1] ?? '').length))
  const list = Array.from({ length: count }, (_, k) => Number((first + k * step).toFixed(Math.min(decimals, 15))))
  const repeated = list.flatMap((value) => Array<number>(eachTimes).fill(value))
  return Array.from({ length: listTimes }, () => repeated).flat()
}
