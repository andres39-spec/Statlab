// @vitest-environment node
//
// The differential check for the worksheet's Rust (crates/statlab-data, R5): reading and writing
// cells, and the edits that write, paste, clear and rename, run in v1's TypeScript and in the Rust
// on generated text and seeded random worksheets, must give the same results to the last bit.
import { describe, expect, it } from 'vitest'
import { differences, runData } from '../node/rustData'
import { columnLabel, displayNumber, displayValue, formatDate, formatNumber, formatValue } from './format'
import { decimalHint, parseDate, parseInput, parseNumber } from './parse'
import { anyNumber, anyTimestamp, int, pick, randomColumn, randomWorksheet, REGIONALS, typedText } from './differentialInputs'
import { createRandom, type Random } from './random'
import { clearRange, pasteBlock, renameColumn, writeBlock } from './worksheet'

const SEED = Number(process.env.SEED ?? 20261207)

const same = (label: string, typescript: unknown, rust: unknown) => expect(differences(typescript, rust), label).toEqual([])

describe('reading cells', () => {
  it('agrees on 20,000 generated texts', () => {
    const random = createRandom(SEED)
    for (let k = 0; k < 20_000; k++) {
      const text = typedText(random)
      const regional = pick(random, REGIONALS)
      same(`parseInput ${JSON.stringify(text)}`, parseInput(text, regional), runData('parse.input', { text, regional }))
      same(`parseNumber ${JSON.stringify(text)}`, parseNumber(text, regional.decimal), runData('parse.number', { text, preferred: regional.decimal }))
      same(`parseDate ${JSON.stringify(text)}`, parseDate(text, regional.dateOrder), runData('parse.date', { text, order: regional.dateOrder }))
      same(`decimalHint ${JSON.stringify(text)}`, decimalHint(text), runData('parse.decimalHint', { text }))
    }
  }, 120_000)
})

describe('writing cells', () => {
  it('agrees on 20,000 numbers, to the last digit', () => {
    const random = createRandom(SEED + 1)
    for (let k = 0; k < 20_000; k++) {
      const value = anyNumber(random)
      const regional = pick(random, REGIONALS)
      same(`formatNumber ${value}`, formatNumber(value, regional), runData('format.number', { value, regional }))
      same(`displayNumber ${value}`, displayNumber(value, regional), runData('format.display', { value, regional }))
    }
  }, 120_000)

  it('agrees on 20,000 dates, inside and past those JavaScript holds', () => {
    const random = createRandom(SEED + 2)
    for (let k = 0; k < 20_000; k++) {
      const timestamp = anyTimestamp(random)
      const regional = pick(random, REGIONALS)
      same(`formatDate ${timestamp}`, formatDate(timestamp, regional), runData('format.date', { timestamp, regional }))
    }
  }, 120_000)

  it('agrees on cells and column labels', () => {
    const random = createRandom(SEED + 3)
    for (let k = 0; k < 2_000; k++) {
      const column = randomColumn(random)
      const regional = pick(random, REGIONALS)
      const index = int(random, 0, 30)
      same('columnLabel', columnLabel(index, column), runData('format.label', { index, column }))
      for (const value of column.values) {
        same(`formatValue ${value}`, formatValue(value, column.type, regional), runData('format.value', { value, type: column.type, regional }))
        same(`displayValue ${value}`, displayValue(value, column.type, regional), runData('format.displayValue', { value, type: column.type, regional }))
      }
    }
  }, 120_000)
})

describe('editing the worksheet', () => {
  const block = (random: Random) =>
    Array.from({ length: int(random, 0, 5) }, () => Array.from({ length: int(random, 0, 4) }, () => (random.next() < 0.2 ? '' : typedText(random))))

  it('agrees on 3,000 seeded random writes, pastes, clears and renames', () => {
    const random = createRandom(SEED + 4)
    for (let k = 0; k < 3_000; k++) {
      const worksheet = randomWorksheet(random)
      const regional = pick(random, REGIONALS)
      const cells = block(random)
      const [top, left] = [int(random, 0, 12), int(random, 0, 6)]
      const textColumns = random.next() < 0.2 ? [int(random, 0, 3)] : []
      same(`writeBlock ${k}`, writeBlock(worksheet, top, left, cells, regional, textColumns), runData('worksheet.writeBlock', { worksheet, top, left, block: cells, regional, textColumns }))

      const pasteTop = int(random, -1, 3)
      const fill = random.next() < 0.3 ? { rows: int(random, 1, 4), cols: int(random, 1, 3) } : undefined
      const header = random.next() < 0.3 ? [['Width', 'Line', 'When'].slice(0, int(random, 1, 3)), ...cells] : cells
      same(
        `pasteBlock ${k}`,
        pasteBlock(worksheet, pasteTop, left, header, regional, fill, textColumns),
        runData('worksheet.pasteBlock', { worksheet, top: pasteTop, left, block: header, regional, fill, textColumns }),
      )

      const [first, last] = [int(random, -1, 8), int(random, -1, 10)]
      const range = { top: Math.min(first, last), bottom: Math.max(first, last), left: int(random, 0, 4), right: int(random, 0, 6) }
      same(`clearRange ${k}`, clearRange(worksheet, range), runData('worksheet.clearRange', { worksheet, range }))

      const index = int(random, 0, 6)
      const name = pick(random, ['', ' Width ', 'LINE', 'New', 'C1', 'lot code', 'ß'])
      same(`renameColumn ${k}`, renameColumn(worksheet, index, name), runData('worksheet.renameColumn', { worksheet, index, name }))
    }
  }, 120_000)
})
