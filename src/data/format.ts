import type { Regional } from './regional'
import type { CellValue, Column, ColumnType } from './worksheet'

/** A number as entered, minus binary floating-point noise (0.1 + 0.2 shows as 0.3). */
export function formatNumber(value: number, regional: Regional): string {
  const text = String(Number(value.toPrecision(15)))
  return regional.decimal === ',' ? text.replace('.', ',') : text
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

/** How a cell shows in the worksheet. Missing numbers and dates show as *, missing text as blank. */
export function formatValue(value: CellValue, type: ColumnType, regional: Regional): string {
  if (value === null) return type === 'text' ? '' : '*'
  if (typeof value === 'string') return value
  return type === 'date' ? formatDate(value, regional) : formatNumber(value, regional)
}

/** Column label: C1, C2... with -T for text and -D for date columns that hold data. */
export function columnLabel(index: number, column?: Column): string {
  const base = `C${index + 1}`
  if (!column || column.values.every((value) => value === null)) return base
  return column.type === 'text' ? `${base}-T` : column.type === 'date' ? `${base}-D` : base
}
