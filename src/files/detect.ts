import { parseDelimited, type Delimiter } from '../data/delimited'
import { decimalHint, parseInput } from '../data/parse'
import type { DateOrder, Regional } from '../data/regional'

const DELIMITERS: readonly Delimiter[] = [',', ';', '\t', '|']
/** Enough text to judge a file's layout without parsing all of it. */
const SAMPLE_CHARS = 64 * 1024
/** Enough rows to judge number and date conventions. */
const SAMPLE_ROWS = 5000

function mode(values: readonly number[]): number {
  const counts = new Map<number, number>()
  let best = 0
  let bestCount = 0
  for (const value of values) {
    const count = (counts.get(value) ?? 0) + 1
    counts.set(value, count)
    if (count > bestCount) [best, bestCount] = [value, count]
  }
  return best
}

/**
 * Guess the delimiter. The best candidate splits every line into the same number
 * of cells (two or more), produces cells that read as numbers or dates, and does
 * not leave stray quotes behind.
 *
 * One column, with no delimiter at all, is a candidate too: otherwise a single
 * column of decimal commas (10,02) from Spanish-language Excel would be split in
 * two. When both readings fit equally well, `decimal` (the user's locale) decides.
 * For one column, the result is a delimiter that does not occur in the text.
 */
export function detectDelimiter(text: string, decimal: Regional['decimal'] = '.'): Delimiter {
  const sample = text.slice(0, SAMPLE_CHARS)
  const truncated = text.length > SAMPLE_CHARS
  let best: Delimiter = ','
  let bestScore = 0
  for (const delimiter of DELIMITERS) {
    // Unpadded, so a line the delimiter does not split stays one cell wide.
    let rows = parseDelimited(sample, delimiter, { pad: false })
    if (truncated) rows = rows.slice(0, -1) // The last line may be cut off.
    rows = rows.filter((row) => row.some((cell) => cell.trim() !== ''))
    if (rows.length === 0) continue
    const widths = rows.map((row) => row.length)
    const width = mode(widths)
    if (width < 2) continue
    const consistency = widths.filter((w) => w === width).length / rows.length
    const cells = rows.flat().map((cell) => cell.trim()).filter(Boolean)
    const regional: Regional = { decimal: delimiter === ';' ? ',' : '.', dateOrder: 'dmy' }
    const typed = cells.filter((cell) => parseInput(cell, regional).kind !== 'text').length / cells.length
    const strayQuotes = cells.filter((cell) => cell.includes('"')).length / cells.length
    const score = consistency + 0.5 * typed - 0.5 * strayQuotes
    if (score > bestScore) [best, bestScore] = [delimiter, score]
  }

  let lines = sample.split(/\r\n|\n|\r/)
  if (truncated) lines = lines.slice(0, -1)
  lines = lines.map((line) => line.trim()).filter(Boolean)
  if (lines.length === 0) return best
  const regional: Regional = { decimal, dateOrder: 'dmy' }
  const typed = lines.filter((line) => parseInput(line, regional).kind !== 'text').length / lines.length
  // A header holding a comma (a,b) points to a comma-separated file, not one column.
  const headerHasComma = parseInput(lines[0], regional).kind === 'text' && lines[0].includes(',')
  const oneColumn = 1 + 0.5 * typed - (headerHasComma ? 0.25 : 0)
  const oneColumnWins = oneColumn > bestScore || (oneColumn === bestScore && typed > 0 && decimal === ',')
  if (!oneColumnWins) return best
  return ([';', '\t', '|', ','] as const).find((candidate) => !sample.includes(candidate)) ?? best
}

/** The decimal separator most numbers can only be read with; `fallback` when none settles it. */
export function detectDecimal(rows: readonly (readonly string[])[], fallback: Regional['decimal']): Regional['decimal'] {
  let point = 0
  let comma = 0
  for (const row of rows.slice(0, SAMPLE_ROWS)) {
    for (const cell of row) {
      const hint = decimalHint(cell)
      if (hint === '.') point++
      else if (hint === ',') comma++
    }
  }
  return point > comma ? '.' : comma > point ? ',' : fallback
}

const SLASH_DATE = /^\s*(\d{1,2})[/.-](\d{1,2})[/.-](\d{2}|\d{4})(?:\s|$)/

/** Day-first or month-first, from dates whose day is above 12; `fallback` when none settles it. */
export function detectDateOrder(rows: readonly (readonly string[])[], fallback: DateOrder): DateOrder {
  let dayFirst = 0
  let monthFirst = 0
  for (const row of rows.slice(0, SAMPLE_ROWS)) {
    for (const cell of row) {
      const match = SLASH_DATE.exec(cell)
      if (!match) continue
      const [a, b] = [Number(match[1]), Number(match[2])]
      if (a > 12 && b <= 12) dayFirst++
      else if (b > 12 && a <= 12) monthFirst++
    }
  }
  return dayFirst > monthFirst ? 'dmy' : monthFirst > dayFirst ? 'mdy' : fallback
}

/** Number and date conventions for a block of text cells, starting from the user's locale. */
export const detectRegional = (rows: readonly (readonly string[])[], regional: Regional): Regional => ({
  decimal: detectDecimal(rows, regional.decimal),
  dateOrder: detectDateOrder(rows, regional.dateOrder),
})

export type TextEncoding = 'utf-8' | 'utf-16le' | 'utf-16be' | 'windows-1252'

/**
 * Decode a text file. UTF-16 is recognized by its byte-order mark (Excel's
 * "Unicode Text"); otherwise UTF-8 if the bytes are valid UTF-8, else
 * Windows-1252, which Excel uses for plain "CSV" on Windows. Byte-order marks
 * are dropped.
 */
export function decodeText(bytes: Uint8Array): { text: string; encoding: TextEncoding } {
  if (bytes[0] === 0xff && bytes[1] === 0xfe) return { text: new TextDecoder('utf-16le').decode(bytes), encoding: 'utf-16le' }
  if (bytes[0] === 0xfe && bytes[1] === 0xff) return { text: new TextDecoder('utf-16be').decode(bytes), encoding: 'utf-16be' }
  try {
    return { text: new TextDecoder('utf-8', { fatal: true }).decode(bytes), encoding: 'utf-8' }
  } catch {
    return { text: new TextDecoder('windows-1252').decode(bytes), encoding: 'windows-1252' }
  }
}
