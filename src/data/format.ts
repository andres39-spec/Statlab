import type { Regional } from './regional'
import type { CellValue, Column, ColumnType } from './worksheet'

function numberText(value: number, regional: Regional, digits: number): string {
  const text = String(Number(value.toPrecision(digits)))
  return regional.decimal === ',' ? text.replace('.', ',') : text
}

/**
 * A number as entered, minus binary floating-point noise (0.1 + 0.2 shows as 0.3).
 * Editing, copying and export use this, so no precision is lost.
 */
export const formatNumber = (value: number, regional: Regional): string => numberText(value, regional, 15)

/** Significant digits a cell shows. */
const SHOWN_DIGITS = 12

/**
 * A number as a cell shows it: at most 12 significant digits, so a calculated
 * 10.2 − 10 shows as 0.2 rather than 0.199999999999999, but never fewer than
 * the digits before the decimal point.
 */
export function displayNumber(value: number, regional: Regional): string {
  const whole = Math.floor(Math.log10(Math.abs(value))) + 1
  return numberText(value, regional, Math.min(15, Math.max(SHOWN_DIGITS, whole)))
}

const pad = (n: number, width = 2) => String(n).padStart(width, '0')

/** A UTC timestamp as a numeric date in the locale's order, with the time if it has one. */
export function formatDate(timestamp: number, regional: Regional): string {
  const d = new Date(timestamp)
  const [y, m, day] = [pad(d.getUTCFullYear(), 4), pad(d.getUTCMonth() + 1), pad(d.getUTCDate())]
  const date =
    regional.dateOrder === 'ymd' ? `${y}-${m}-${day}` : regional.dateOrder === 'dmy' ? `${day}/${m}/${y}` : `${m}/${day}/${y}`
  const [h, min, s] = [d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds()]
  if (h === 0 && min === 0 && s === 0) return date
  return `${date} ${pad(h)}:${pad(min)}${s ? `:${pad(s)}` : ''}`
}

/** A cell's value as text, in full. Missing numbers and dates show as *, missing text as blank. */
export function formatValue(value: CellValue, type: ColumnType, regional: Regional): string {
  if (value === null) return type === 'text' ? '' : '*'
  if (typeof value === 'string') return value
  return type === 'date' ? formatDate(value, regional) : formatNumber(value, regional)
}

/** How a cell shows in the worksheet: as formatValue, with numbers shortened by displayNumber. */
export function displayValue(value: CellValue, type: ColumnType, regional: Regional): string {
  return typeof value === 'number' && type === 'numeric' ? displayNumber(value, regional) : formatValue(value, type, regional)
}

/** Column label: C1, C2... with -T for text and -D for date columns that hold data. */
export function columnLabel(index: number, column?: Column): string {
  const base = `C${index + 1}`
  if (!column || column.values.every((value) => value === null)) return base
  return column.type === 'text' ? `${base}-T` : column.type === 'date' ? `${base}-D` : base
}
