// Seeded random inputs for the differential tests of the worksheet's Rust (R5): text someone might
// type, doubles and timestamps of every size, and random worksheets. Only the tests use them.
import type { Random } from './random'
import type { Regional } from './regional'
import type { CellValue, Column, ColumnType, Worksheet } from './worksheet'

export const REGIONALS: Regional[] = [
  { decimal: '.', dateOrder: 'mdy' },
  { decimal: ',', dateOrder: 'dmy' },
  { decimal: '.', dateOrder: 'ymd' },
  { decimal: ',', dateOrder: 'mdy' },
]

export const pick = <T>(random: Random, items: readonly T[]): T => items[Math.floor(random.next() * items.length)]
export const int = (random: Random, low: number, high: number) => low + Math.floor(random.next() * (high - low + 1))
const digits = (random: Random, count: number) => Array.from({ length: count }, () => String(int(random, 0, 9))).join('')

/** Text someone might type: numbers in either convention, dates in any order, and anything else. */
export function typedText(random: Random): string {
  const kind = random.next()
  if (kind < 0.3) {
    const [point, thousands] = random.next() < 0.5 ? ['.', ','] : [',', '.']
    let whole = digits(random, int(random, 1, 7))
    if (random.next() < 0.3) whole = `${digits(random, int(random, 1, 3))}${Array.from({ length: int(random, 1, 3) }, () => thousands + digits(random, pick(random, [3, 3, 3, 2, 4]))).join('')}`
    let text = random.next() < 0.1 ? '' : whole
    if (random.next() < 0.5) text += point + digits(random, int(random, 0, 6))
    if (random.next() < 0.15) text += pick(random, ['e', 'E']) + pick(random, ['', '+', '-']) + digits(random, int(random, 0, 3))
    return pick(random, ['', '', '-', '+', '−', ' ', ' ', '　']) + text + pick(random, ['', '', ' ', '﻿', '\u0085'])
  }
  if (kind < 0.6) {
    const separator = pick(random, ['/', '.', '-', '-', '/'])
    const year = pick(random, [digits(random, 4), digits(random, 2), String(int(random, 1900, 2100)), digits(random, 3), digits(random, 1)])
    const [a, b] = [String(int(random, 0, 32)).padStart(pick(random, [1, 2]), '0'), String(int(random, 0, 13)).padStart(pick(random, [1, 2]), '0')]
    let text = pick(random, [`${year}${separator}${b}${separator}${a}`, `${a}${separator}${b}${separator}${year}`, `${b}${separator}${a}${separator}${year}`, `${year}-${b}-${a}`])
    if (random.next() < 0.3) {
      text += pick(random, [' ', 'T', '  ', '\t', ' ']) + `${int(random, 0, 25)}:${String(int(random, 0, 61)).padStart(pick(random, [2, 2, 1]), '0')}`
      if (random.next() < 0.5) text += `:${String(int(random, 0, 61)).padStart(2, '0')}`
    }
    return text
  }
  if (kind < 0.7) return pick(random, ['', '*', ' * ', 'n/a', 'Line 2', 'TRUE', 'Infinity', '1e400', '0x10', '١٢', 'ﬁ', 'Ab😀', '1,2,3', '.5', ',5', '1.', '1,'])
  const alphabet = '0123456789.,-+/:eE T*− aZ'
  return Array.from({ length: int(random, 0, 10) }, () => alphabet[int(random, 0, alphabet.length - 1)]).join('')
}

/** A double of any size, with ties, round numbers and edge values among them. */
export function anyNumber(random: Random): number {
  const kind = random.next()
  const sign = random.next() < 0.3 ? -1 : 1
  if (kind < 0.25) return sign * random.next() * 10 ** int(random, -12, 16)
  if (kind < 0.45) return sign * int(random, 0, 100000) / 10 ** int(random, 0, 6)
  if (kind < 0.55) return sign * (int(random, 0, 999) + 0.5) / 10 ** int(random, 0, 4)
  if (kind < 0.7) return sign * random.next() * 10 ** int(random, -330, 308)
  if (kind < 0.8) return sign * 10 ** int(random, -25, 25) * pick(random, [1, 0.9999999999999999, 1.0000000000000002, 9.999999999999998])
  return pick(random, [0, 5e-324, 1.7976931348623157e308, 2 ** 53, 2 ** 53 + 2, 0.1 + 0.2, 1.005, 123456789012345680000, 1e21, 1e-7, 999999999999.9999, 9999999999999.998])
}

/** A timestamp, inside and past the dates JavaScript holds, with and without a time of day. */
export function anyTimestamp(random: Random): number {
  const kind = random.next()
  if (kind < 0.4) return int(random, -800_000, 800_000) * 86_400_000
  if (kind < 0.8) return Math.round((random.next() - 0.5) * 2 * 8.64e15)
  if (kind < 0.9) return (random.next() - 0.5) * 2e16
  return pick(random, [8.64e15, -8.64e15, 8.64e15 + 1, -1.5, 0.5, -62198755200000, 253402300799999])
}

export function randomColumn(random: Random): Column {
  const type: ColumnType = pick(random, ['numeric', 'numeric', 'text', 'date'])
  const rows = int(random, 0, 10)
  const values: CellValue[] = Array.from({ length: rows }, () => {
    if (random.next() < 0.15) return null
    if (type === 'numeric') return anyNumber(random) || 0
    if (type === 'date') return random.next() < 0.7 ? int(random, -40000, 40000) * 86_400_000 : int(random, -1e9, 1e9) * 60_000
    return typedText(random).trim() || 'x'
  })
  return { name: pick(random, ['', '', 'Width', 'width', 'Line', 'Lot code', 'Width_2', 'C1']), type, values }
}

export function randomWorksheet(random: Random): Worksheet {
  return { columns: Array.from({ length: int(random, 0, 5) }, () => randomColumn(random)) }
}
