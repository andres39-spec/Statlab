import { toDelimited } from '../data/delimited'
import { columnLabel, formatValue } from '../data/format'
import type { Regional } from '../data/regional'
import { rowCount, usedColumnCount, type Worksheet } from '../data/worksheet'

export interface CsvOptions {
  delimiter: ',' | ';'
  decimal: Regional['decimal']
}

/**
 * CSV the way Excel in the user's region reads it: commas and decimal points where
 * people write 1.5, semicolons and decimal commas where they write 1,5.
 */
export const csvOptionsFor = (regional: Regional): CsvOptions =>
  regional.decimal === ',' ? { delimiter: ';', decimal: ',' } : { delimiter: ',', decimal: '.' }

/**
 * The worksheet as CSV text: a header row of column names (the column label where a
 * column has none), then the data. Missing values are blank; dates are ISO
 * (2026-12-02), which every spreadsheet reads the same way.
 */
export function worksheetToCsv(worksheet: Worksheet, options: CsvOptions): string {
  const columns = worksheet.columns.slice(0, usedColumnCount(worksheet))
  if (columns.length === 0) return ''
  const formats: Regional = { decimal: options.decimal, dateOrder: 'ymd' }
  const lines = [columns.map((column, i) => column.name || columnLabel(i))]
  const rows = rowCount(worksheet)
  for (let row = 0; row < rows; row++) {
    lines.push(
      columns.map((column) => {
        const value = column.values[row] ?? null
        return value === null ? '' : formatValue(value, column.type, formats)
      }),
    )
  }
  return `${toDelimited(lines, options.delimiter)}\r\n`
}

/** A CSV file. The byte-order mark makes Excel read it as UTF-8, so accents survive. */
export const csvBlob = (csv: string): Blob => new Blob(['﻿', csv], { type: 'text/csv;charset=utf-8' })
