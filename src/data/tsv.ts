/**
 * Tab-separated text, the format spreadsheets put on the clipboard. Follows what
 * Excel and Google Sheets write: cells holding a tab, newline or quote are wrapped
 * in quotes, with quotes doubled.
 */

const isBreak = (ch: string | undefined) => ch === '\t' || ch === '\n' || ch === '\r' || ch === undefined

/** Index of the next tab or line break at or after `from`. */
function fieldEnd(text: string, from: number): number {
  let i = from
  while (i < text.length && !isBreak(text[i])) i++
  return i
}

export function parseTsv(text: string): string[][] {
  if (text === '') return []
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
      const end = fieldEnd(text, i)
      field = text.slice(i, end)
      i = end
    }
    row.push(field)

    if (i >= text.length) {
      rows.push(row)
      break
    }
    if (text[i] === '\t') {
      i++
      continue
    }
    i += text[i] === '\r' && text[i + 1] === '\n' ? 2 : 1
    rows.push(row)
    row = []
    if (i >= text.length) break // A trailing line break does not start another row.
  }

  const width = Math.max(...rows.map((r) => r.length))
  return rows.map((r) => (r.length < width ? [...r, ...Array<string>(width - r.length).fill('')] : r))
}

const quote = (cell: string) => (/[\t\n\r"]/.test(cell) ? `"${cell.replace(/"/g, '""')}"` : cell)

export function toTsv(rows: readonly (readonly string[])[]): string {
  return rows.map((row) => row.map(quote).join('\t')).join('\r\n')
}
