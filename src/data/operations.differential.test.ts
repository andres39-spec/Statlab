// @vitest-environment node
//
// The differential check for the Data and Calc operations' Rust (crates/statlab-data, R5): every
// operation of v1's operations.ts runs in the TypeScript and in the Rust on seeded random
// worksheets and settings, inside and past the ends of the worksheet, and must give the same
// worksheet, to the last bit.
import { describe, expect, it } from 'vitest'
import { differences, runData } from '../node/rustData'
import {
  changeColumnType,
  deleteColumns,
  deleteRows,
  extractDatePart,
  filterRows,
  insertColumns,
  insertRows,
  parseRowList,
  patternedValues,
  recodeColumn,
  sortRows,
  stackColumns,
  storeColumn,
  unstackColumn,
  type DatePart,
  type RecodeRule,
  type SortKey,
} from './operations'
import { createRandom, type Random } from './random'
import type { ColumnType, Worksheet } from './worksheet'
import { anyNumber, anyTimestamp, int, pick, randomWorksheet, REGIONALS, typedText } from './differentialInputs'

const SEED = Number(process.env.SEED ?? 20261207)
const CASES = 3_000

const same = (label: string, typescript: unknown, rust: unknown) => expect(differences(typescript, rust), label).toEqual([])

/** A column index: one of the worksheet's, or just past its end. */
const columnIndex = (random: Random, worksheet: Worksheet) => int(random, 0, worksheet.columns.length + 1)
/** A worksheet with repeated values and text such as Line 2 and Line 10, so sorting has ties. */
function sortable(random: Random): Worksheet {
  const worksheet = randomWorksheet(random)
  const rows = int(random, 0, 12)
  const kind = pick(random, ['numeric', 'text', 'date'] as const)
  const values = Array.from({ length: rows }, () => {
    if (random.next() < 0.15) return null
    if (kind === 'numeric') return pick(random, [1, 2, 2, 3, -0, 0, 10, 1e300, -1e-300])
    if (kind === 'date') return pick(random, [0, 86_400_000, -86_400_000, 1.5e12])
    return pick(random, ['Line 2', 'Line 10', 'line 2', 'a', 'B', 'b', 'É', 'e', '', 'x1', 'x01', '10', '9', 'ß'])
  })
  return { columns: [...worksheet.columns, { name: 'Key', type: kind, values }] }
}

describe('rows', () => {
  it(`agrees on ${CASES} seeded random sorts`, () => {
    const random = createRandom(SEED + 20)
    for (let k = 0; k < CASES; k++) {
      const worksheet = sortable(random)
      const n = worksheet.columns.length
      const columns = Array.from({ length: n }, (_, i) => i).filter(() => random.next() < 0.7)
      const keys: SortKey[] = Array.from({ length: int(random, 1, 3) }, () => ({ column: int(random, 0, n), descending: random.next() < 0.5 }))
      same(`sortRows ${k}`, sortRows(worksheet, columns, keys), runData('operations.sortRows', { worksheet, columns, keys }))
    }
  }, 120_000)

  it(`agrees on ${CASES} seeded random filters, deletions and insertions`, () => {
    const random = createRandom(SEED + 21)
    for (let k = 0; k < CASES; k++) {
      const worksheet = randomWorksheet(random)
      const rows = [...new Set(Array.from({ length: int(random, 0, 8) }, () => int(random, 0, 12)))].sort((a, b) => a - b)
      same(`filterRows ${k}`, filterRows(worksheet, (row) => rows.includes(row)), runData('operations.filterRows', { worksheet, rows }))
      const first = int(random, 0, 12)
      const last = first + int(random, 0, 5)
      same(`deleteRows ${k}`, deleteRows(worksheet, first, last), runData('operations.deleteRows', { worksheet, first, last }))
      const [at, count] = [int(random, 0, 12), int(random, 0, 4)]
      same(`insertRows ${k}`, insertRows(worksheet, at, count), runData('operations.insertRows', { worksheet, at, count }))
    }
  }, 120_000)

  it('agrees on 20,000 typed row lists', () => {
    const random = createRandom(SEED + 22)
    const part = () => {
      const kind = random.next()
      if (kind < 0.5) return String(int(random, 0, 30))
      if (kind < 0.8) return `${int(random, 0, 30)}:${int(random, 0, 30)}`
      if (kind < 0.85) return pick(random, ['9007199254740991', '9007199254740992', '9007199254740993', '1:1000002', '2:1000003', '9007199254740990:9007199254740991', '99999999999999999999'])
      return pick(random, ['', '-1', '1-3', '1.5', 'a', ':3', '3:', '1::2', '０', '١', '1e2', '+2', ' '])
    }
    for (let k = 0; k < 20_000; k++) {
      const text =
        random.next() < 0.05
          ? typedText(random)
          : Array.from({ length: int(random, 0, 4) }, part).join(pick(random, [',', ', ', ';', ' ', '\t', ' ,', '\n', '  ']))
      same(`parseRowList ${JSON.stringify(text)}`, parseRowList(text), runData('operations.parseRowList', { text }))
    }
    // The longest ranges a list may hold, a million rows apart, and one row more.
    for (const text of ['1:1000001', '1000001:1', '1:1000002', '5, 1:1000001', '9007198254740991:9007199254740991']) {
      same(`parseRowList ${text}`, parseRowList(text), runData('operations.parseRowList', { text }))
    }
  }, 120_000)
})

describe('columns', () => {
  it(`agrees on ${CASES} seeded random stores, insertions and deletions`, () => {
    const random = createRandom(SEED + 23)
    for (let k = 0; k < CASES; k++) {
      const worksheet = randomWorksheet(random)
      const column = randomWorksheet(random).columns[0] ?? { name: 'Width', type: 'numeric' as ColumnType, values: [1, null, 3] }
      if (random.next() < 0.3) column.name = pick(random, ['Width', 'width', 'Line', 'C1', ''])
      const index = columnIndex(random, worksheet)
      same(`storeColumn ${k}`, storeColumn(worksheet, index, column), runData('operations.storeColumn', { worksheet, index, column }))
      const [at, count] = [columnIndex(random, worksheet), int(random, 0, 3)]
      same(`insertColumns ${k}`, insertColumns(worksheet, at, count), runData('operations.insertColumns', { worksheet, at, count }))
      const first = columnIndex(random, worksheet)
      const last = first + int(random, 0, 3)
      same(`deleteColumns ${k}`, deleteColumns(worksheet, first, last), runData('operations.deleteColumns', { worksheet, first, last }))
    }
  }, 120_000)

  it(`agrees on ${CASES} seeded random stacks and unstacks`, () => {
    const random = createRandom(SEED + 24)
    for (let k = 0; k < CASES; k++) {
      const worksheet = sortable(random)
      const regional = pick(random, REGIONALS)
      const n = worksheet.columns.length
      const sources = Array.from({ length: n }, (_, i) => i).filter(() => random.next() < 0.5)
      const target = int(random, 0, n + 1)
      const options = {
        target,
        subscripts: random.next() < 0.6 ? target + int(random, 0, 2) : null,
        names: [pick(random, ['Stacked', 'Width', '', 'Key']), pick(random, ['Subscripts', 'Key', '', 'Stacked'])] as [string, string],
      }
      same(`stackColumns ${k}`, stackColumns(worksheet, sources, options, regional), runData('operations.stackColumns', { worksheet, sources, options, regional }))
      const [values, by, at] = [int(random, 0, n - 1), int(random, 0, n - 1), int(random, 0, n + 1)]
      same(`unstackColumn ${k}`, unstackColumn(worksheet, values, by, at, regional), runData('operations.unstackColumn', { worksheet, values, by, at, regional }))
    }
  }, 120_000)
})

describe('values', () => {
  const rule = (random: Random): RecodeRule => {
    const from = pick(random, [
      () => typedText(random),
      () => `${anyNumber(random)}:${anyNumber(random)}`,
      () => `${int(random, -5, 5)}:${int(random, -5, 10)}`,
      () => '*',
      () => pick(random, ['Line 2', 'line 2', 'A', '1', '1.0', '1,0', '2026-12-01', '12/1/2026', '2026-12-01:2026-12-31', ' A ', 'a']),
    ])()
    const to = pick(random, [() => typedText(random), () => '*', () => '', () => pick(random, ['Good', 'Bad', '0', '1', '2026-01-01'])])()
    return { from, to }
  }

  it(`agrees on ${CASES} seeded random recodes and type changes`, () => {
    const random = createRandom(SEED + 25)
    for (let k = 0; k < CASES; k++) {
      const worksheet = sortable(random)
      const regional = pick(random, REGIONALS)
      const n = worksheet.columns.length
      const index = int(random, 0, n - 1)
      const rules = Array.from({ length: int(random, 0, 4) }, () => rule(random))
      const target = random.next() < 0.5 ? index : int(random, 0, n + 1)
      same(
        `recodeColumn ${k} ${JSON.stringify(rules)}`,
        recodeColumn(worksheet, index, rules, target, regional),
        runData('operations.recodeColumn', { worksheet, index, rules, target, regional }),
      )
      const to = pick(random, ['numeric', 'text', 'date'] as const)
      same(`changeColumnType ${k}`, changeColumnType(worksheet, index, to, regional), runData('operations.changeColumnType', { worksheet, index, to, regional }))
    }
  }, 120_000)

  it(`agrees on ${CASES} seeded random date parts, inside and past the dates JavaScript holds`, () => {
    const random = createRandom(SEED + 26)
    const parts: DatePart[] = ['year', 'quarter', 'month', 'day', 'weekday', 'week', 'hour', 'minute', 'second', 'date']
    for (let k = 0; k < CASES; k++) {
      const dates = Array.from({ length: int(random, 0, 12) }, () => (random.next() < 0.1 ? null : anyTimestamp(random)))
      const worksheet: Worksheet = { columns: [...randomWorksheet(random).columns, { name: 'When', type: 'date', values: dates }] }
      const n = worksheet.columns.length
      const index = random.next() < 0.7 ? n - 1 : int(random, 0, n - 1)
      const part = pick(random, parts)
      const target = int(random, 0, n + 1)
      same(`extractDatePart ${k} ${part}`, extractDatePart(worksheet, index, part, target), runData('operations.extractDatePart', { worksheet, index, part, target }))
    }
  }, 120_000)

  it('agrees on 20,000 seeded random patterns', () => {
    const random = createRandom(SEED + 27)
    const number = () =>
      pick(random, [
        () => int(random, -20, 20),
        () => int(random, -200, 200) / 10,
        () => int(random, -2000, 2000) / 1000,
        () => anyNumber(random),
        () => pick(random, [0.1, 0.2, 0.3, 1e-7, 1e21, 1.005, 0.5, 2.5, Number.NaN, Number.POSITIVE_INFINITY, 1 / 3]),
      ])()
    for (let k = 0; k < 20_000; k++) {
      const pattern = {
        first: number(),
        last: number(),
        step: random.next() < 0.1 ? 0 : number(),
        eachTimes: pick(random, [1, 1, 2, 3, 0, -1, 1.5]),
        listTimes: pick(random, [1, 1, 2, 3, 0, 1.5]),
      }
      // JSON writes NaN and ∞ as null, which no Pattern holds: the dialog never sends them.
      if (![pattern.first, pattern.last, pattern.step].every(Number.isFinite)) continue
      same(`patternedValues ${JSON.stringify(pattern)}`, patternedValues(pattern), runData('operations.patternedValues', { pattern }))
    }
  }, 120_000)
})
