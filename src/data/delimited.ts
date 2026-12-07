/**
 * Delimited text: CSV, semicolon-separated files from Spanish-language Excel, and
 * the tab-separated text spreadsheets put on the clipboard. Follows RFC 4180 as
 * Excel and Google Sheets write it: a cell holding the delimiter, a quote or a
 * line break is wrapped in quotes, with quotes doubled.
 */

import { largest } from './extent'

export type Delimiter = ',' | ';' | '\t' | '|'

/** Parse delimited text into rows of cells. Ragged rows are padded with blanks unless `pad` is false. */
export function parseDelimited(text: string, delimiter: string, { pad = true } = {}): string[][] {
  if (text === '') return []
  const isBreak = (ch: string | undefined) => ch === delimiter || ch === '\n' || ch === '\r' || ch === undefined
  const fieldEnd = (from: number) => {
    let i = from
    while (i < text.length && !isBreak(text[i])) i++
    return i
  }

  const rows: string[][] = []
  let row: string[] = []
  let i = 0
  for (;;) {
    let field: string | null = null
    if (text[i] === '"') {
      // Quoted cell: read to the closing quote, turning "" into ".
      let value = ''
      let j = i + 1
      while (j < text.length) {
        if (text[j] !== '"') {
          value += text[j++]
        } else if (text[j + 1] === '"') {
          value += '"'
          j += 2
        } else {
          if (isBreak(text[j + 1])) {
            field = value
            i = j + 1
          }
          break
        }
      }
    }
    if (field === null) {
      // Plain cell, or a quote that never closes properly: take the text as it is.
      const end = fieldEnd(i)
      field = text.slice(i, end)
      i = end
    }
    row.push(field)

    if (i >= text.length) {
      rows.push(row)
      break
    }
    if (text[i] === delimiter) {
      i++
      continue
    }
    i += text[i] === '\r' && text[i + 1] === '\n' ? 2 : 1
    rows.push(row)
    row = []
    if (i >= text.length) break // A trailing line break does not start another row.
  }

  if (!pad) return rows
  const width = largest(rows.map((r) => r.length))
  return rows.map((r) => (r.length < width ? [...r, ...Array<string>(width - r.length).fill('')] : r))
}

/** Join rows into delimited text with CRLF line breaks, quoting only cells that need it. */
export function toDelimited(rows: readonly (readonly string[])[], delimiter: string): string {
  const needsQuotes = (cell: string) => cell.includes(delimiter) || /["\n\r]/.test(cell)
  const quote = (cell: string) => (needsQuotes(cell) ? `"${cell.replace(/"/g, '""')}"` : cell)
  return rows.map((row) => row.map(quote).join(delimiter)).join('\r\n')
}
