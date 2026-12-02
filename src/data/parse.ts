import type { DateOrder, Regional } from './regional'
import type { ColumnType } from './worksheet'

export type ParsedCell =
  | { kind: 'missing' }
  | { kind: 'number'; value: number }
  | { kind: 'date'; value: number }
  | { kind: 'text'; value: string }

/** Decimal point, optional comma thousands: 1234.5, 1,234.5, .5, 2.5e3 */
const POINT_DECIMAL = /^[+-]?(?:(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/
/** Decimal comma, optional point thousands: 1234,5, 1.234,5, ,5 */
const COMMA_DECIMAL = /^[+-]?(?:(?:\d{1,3}(?:\.\d{3})+|\d+)(?:,\d*)?|,\d+)(?:[eE][+-]?\d+)?$/

/** The decimal separator a number can only be read with ('1,5' → ','), or null if either works or it is not a number. */
export function decimalHint(text: string): Regional['decimal'] | null {
  const s = text.trim().replace(/\u2212/g, '-')
  const point = POINT_DECIMAL.test(s)
  const comma = COMMA_DECIMAL.test(s)
  return point === comma ? null : point ? '.' : ','
}

/**
 * Read a number written with either decimal convention. When the text fits both
 * (1,234 or 1.234), `preferred` decides; when it fits only one (1,5 or 1,234.5),
 * that one wins. Returns null for anything that is not a finite number.
 */
export function parseNumber(text: string, preferred: Regional['decimal']): number | null {
  const s = text.trim().replace(/−/g, '-')
  const point = POINT_DECIMAL.test(s)
  const comma = COMMA_DECIMAL.test(s)
  if (!point && !comma) return null
  const useComma = comma && (!point || preferred === ',')
  const value = useComma ? Number(s.replace(/\./g, '').replace(',', '.')) : Number(s.replace(/,/g, ''))
  return Number.isFinite(value) ? value : null
}

const ISO_DATE = /^(\d{4})-(\d{1,2})-(\d{1,2})(?:[ T](\d{1,2}):(\d{2})(?::(\d{2}))?)?$/
const SEPARATED_DATE = /^(\d{1,4})([/.-])(\d{1,2})\2(\d{1,4})(?:\s+(\d{1,2}):(\d{2})(?::(\d{2}))?)?$/

function utcTimestamp(y: number, m: number, d: number, h: number, min: number, s: number): number | null {
  if (m < 1 || m > 12 || h > 23 || min > 59 || s > 59) return null
  const daysInMonth = new Date(Date.UTC(2000, m, 0)).getUTCDate() // Leap day handled below.
  const leap = (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0
  const maxDay = m === 2 ? (leap ? 29 : 28) : daysInMonth
  if (d < 1 || d > maxDay) return null
  const date = new Date(0)
  date.setUTCFullYear(y, m - 1, d) // setUTCFullYear keeps years below 100 literal, unlike Date.UTC.
  date.setUTCHours(h, min, s, 0)
  return date.getTime()
}

const fullYear = (text: string) => {
  const y = Number(text)
  if (text.length === 2) return y < 70 ? 2000 + y : 1900 + y
  return text.length === 4 ? y : NaN
}

/**
 * Read a date, with an optional time, as a UTC timestamp. Worksheet dates have no
 * time zone: storing them as UTC keeps them stable across daylight-saving changes.
 * Accepts ISO (2026-12-02 14:30) everywhere, and d/m/y or m/d/y by `order`,
 * with /, . or - between parts and two- or four-digit years.
 */
export function parseDate(text: string, order: DateOrder): number | null {
  const s = text.trim()
  const iso = ISO_DATE.exec(s)
  if (iso) {
    const [, y, m, d, h = '0', min = '0', sec = '0'] = iso
    return utcTimestamp(Number(y), Number(m), Number(d), Number(h), Number(min), Number(sec))
  }
  const parts = SEPARATED_DATE.exec(s)
  if (!parts) return null
  const [, a, , b, c, h = '0', min = '0', sec = '0'] = parts
  let y: number, m: number, d: number
  if (a.length === 4) {
    if (c.length > 2) return null
    ;[y, m, d] = [Number(a), Number(b), Number(c)]
  } else {
    if (a.length > 2) return null
    y = fullYear(c)
    ;[m, d] = order === 'mdy' ? [Number(a), Number(b)] : [Number(b), Number(a)]
  }
  if (Number.isNaN(y)) return null
  return utcTimestamp(y, m, d, Number(h), Number(min), Number(sec))
}

/** Read what someone typed or pasted into a cell: missing, a number, a date, or text. */
export function parseInput(text: string, regional: Regional): ParsedCell {
  const s = text.trim()
  if (s === '' || s === '*') return { kind: 'missing' }
  const number = parseNumber(s, regional.decimal)
  if (number !== null) return { kind: 'number', value: number }
  const date = parseDate(s, regional.dateOrder)
  if (date !== null) return { kind: 'date', value: date }
  return { kind: 'text', value: s }
}

/** The column type that holds every cell: numeric, date, or text for anything mixed. Null if all missing. */
export function inferType(cells: readonly ParsedCell[]): ColumnType | null {
  let type: ColumnType | null = null
  for (const cell of cells) {
    if (cell.kind === 'missing') continue
    const cellType: ColumnType = cell.kind === 'number' ? 'numeric' : cell.kind
    if (cellType === 'text') return 'text'
    if (type !== null && type !== cellType) return 'text'
    type = cellType
  }
  return type
}
