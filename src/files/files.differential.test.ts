// @vitest-environment node
//
// The differential check for the text files' Rust (crates/statlab-data, R5): reading and writing
// delimited text and CSV, guessing a file's delimiter, decimal separator and date order, decoding
// its bytes, importing its rows and storing the worksheet, run in v1's TypeScript and in the Rust
// on seeded random text, bytes and worksheets, must give the same results to the last bit.
import { describe, expect, it } from 'vitest'
import { anyNumber, int, pick, randomWorksheet, REGIONALS, typedText } from '../data/differentialInputs'
import { parseDelimited, toDelimited } from '../data/delimited'
import { createRandom, type Random } from '../data/random'
import { deserialize, readAutosave, serialize } from '../data/storage'
import { differences, runData } from '../node/rustData'
import { csvOptionsFor, worksheetToCsv } from './csv'
import { decodeText, detectDateOrder, detectDecimal, detectDelimiter, detectRegional } from './detect'
import { countData, importRows, suggestHeader, type ImportOptions } from './importData'

const SEED = Number(process.env.SEED ?? 20261207)

const same = (label: string, typescript: unknown, rust: unknown) => expect(differences(typescript, rust), label).toEqual([])

const DELIMITERS = [',', ';', '\t', '|'] as const

/** A cell of a file: what people type, with delimiters, quotes and line breaks among them. */
function cell(random: Random): string {
  const kind = random.next()
  if (kind < 0.6) return typedText(random)
  if (kind < 0.75) return pick(random, ['a,b', 'x;y', 'say "hi"', 'two\nlines', 'cr\rlf', '"', '""', '', ' ', 'é', 'Ab😀', '1,5', '1.234,5', '25/12/2026', '12/25/2026'])
  return String(anyNumber(random))
}

/** Text as files hold it: well-formed delimited text, or a jumble with broken quotes. */
function fileText(random: Random): string {
  if (random.next() < 0.7) {
    const width = int(random, 1, 5)
    const rows = Array.from({ length: int(random, 0, 12) }, () => Array.from({ length: random.next() < 0.9 ? width : int(random, 1, 6) }, () => cell(random)))
    const text = toDelimited(rows, pick(random, DELIMITERS))
    const ending = pick(random, ['\r\n', '\r\n', '\n', '\r'])
    return text.replaceAll('\r\n', ending) + pick(random, ['', '', ending, ending + ending, ending + ' ' + ending])
  }
  const alphabet = ',;\t|"\r\n a1.5é😀-/'
  return Array.from({ length: int(random, 0, 40) }, () => pick(random, [...alphabet])).join('')
}

describe('delimited text', () => {
  it('agrees on 20,000 seeded random texts, read with each delimiter, padded or not, and written back', () => {
    const random = createRandom(SEED + 30)
    for (let k = 0; k < 20_000; k++) {
      const text = fileText(random)
      const delimiter = pick(random, DELIMITERS)
      const pad = random.next() < 0.7
      const rows = parseDelimited(text, delimiter, { pad })
      same(`parse ${JSON.stringify(text)}`, rows, runData('delimited.parse', { text, delimiter, pad }))
      same(`join ${JSON.stringify(text)}`, toDelimited(rows, delimiter), runData('delimited.join', { rows, delimiter }))
    }
  }, 120_000)
})

describe('CSV files and importing rows', () => {
  it('agrees on 3,000 seeded random worksheets written as CSV', () => {
    const random = createRandom(SEED + 31)
    for (let k = 0; k < 3_000; k++) {
      const worksheet = randomWorksheet(random)
      const regional = pick(random, REGIONALS)
      const options = csvOptionsFor(regional)
      same('csvOptionsFor', options, runData('files.csvOptionsFor', { regional }))
      same(`worksheetToCsv ${k}`, worksheetToCsv(worksheet, options), runData('files.worksheetToCsv', { worksheet, options }))
    }
  }, 120_000)

  it('agrees on 3,000 seeded random imports, header suggestions and counts', () => {
    const random = createRandom(SEED + 32)
    for (let k = 0; k < 3_000; k++) {
      const worksheet = randomWorksheet(random)
      const rows = parseDelimited(fileText(random), pick(random, DELIMITERS), { pad: random.next() < 0.5 })
      if (random.next() < 0.3) rows.push(...Array.from({ length: int(random, 1, 3) }, () => [pick(random, ['', ' ', '\t'])]))
      const regional = pick(random, REGIONALS)
      const options: ImportOptions = {
        header: random.next() < 0.5,
        decimal: regional.decimal,
        dateOrder: regional.dateOrder,
        mode: pick(random, ['replace', 'append'] as const),
        ...(random.next() < 0.3 ? { textColumns: [int(random, 0, 3)] } : {}),
      }
      same(`importRows ${k}`, importRows(worksheet, rows, options), runData('files.importRows', { worksheet, rows, options }))
      same(`suggestHeader ${k}`, suggestHeader(rows, regional), runData('files.suggestHeader', { rows, regional }))
      same(`countData ${k}`, countData(rows, options.header), runData('files.countData', { rows, header: options.header }))
    }
  }, 120_000)
})

describe('guessing a file’s layout', () => {
  it('agrees on 5,000 seeded random files, and on files longer than the sample', () => {
    const random = createRandom(SEED + 33)
    const texts = Array.from({ length: 5_000 }, () => fileText(random))
    // Past the 65,536-character sample, with an emoji cut in half at its end, and one column.
    const row = 'Width,Line\r\n'
    texts.push(
      row.repeat(6_000),
      `${'x'.repeat(65_535)}😀,1\n2,3`,
      `${'10,5\n'.repeat(14_000)}`,
      `a,b\n${'1;2\n'.repeat(20_000)}`,
      `${'1|2|3\n'.repeat(11_000)}é`,
      '',
      '\n\n',
      'Width\n10,02\n9,98\n10,1',
    )
    for (const text of texts) {
      for (const decimal of ['.', ','] as const) {
        same(`detectDelimiter ${JSON.stringify(text.slice(0, 80))}`, detectDelimiter(text, decimal), runData('files.detectDelimiter', { text, decimal }))
      }
    }
  }, 120_000)

  it('agrees on the decimal separator and date order of 5,000 seeded random blocks', () => {
    const random = createRandom(SEED + 34)
    for (let k = 0; k < 5_000; k++) {
      const rows = parseDelimited(fileText(random), pick(random, DELIMITERS))
      if (random.next() < 0.3) {
        rows.push(...Array.from({ length: int(random, 1, 6) }, () => [`${int(random, 0, 40)}${pick(random, ['/', '.', '-'])}${int(random, 0, 40)}${pick(random, ['/', '.', '-'])}${pick(random, ['26', '2026', '026', '20260', ''])}${pick(random, ['', ' 10:30', 'x', '\t', ' '])}`]))
      }
      const regional = pick(random, REGIONALS)
      same(`detectDecimal ${k}`, detectDecimal(rows, regional.decimal), runData('files.detectDecimal', { rows, fallback: regional.decimal }))
      same(`detectDateOrder ${k}`, detectDateOrder(rows, regional.dateOrder), runData('files.detectDateOrder', { rows, fallback: regional.dateOrder }))
      same(`detectRegional ${k}`, detectRegional(rows, regional), runData('files.detectRegional', { rows, regional }))
    }
  }, 120_000)
})

describe('decoding bytes', () => {
  const utf16 = (text: string, littleEndian: boolean) => {
    const bytes = new Uint8Array(text.length * 2)
    const view = new DataView(bytes.buffer)
    for (let i = 0; i < text.length; i++) view.setUint16(2 * i, text.charCodeAt(i), littleEndian)
    return bytes
  }

  it('agrees on 10,000 seeded random files in UTF-8, UTF-16 and Windows-1252, broken ones among them', () => {
    const random = createRandom(SEED + 35)
    for (let k = 0; k < 10_000; k++) {
      const text = fileText(random) + pick(random, ['', '\ud83d', 'a\udc00b', '€‚ƒ', '﻿'])
      const kind = random.next()
      let bytes: Uint8Array
      if (kind < 0.3) bytes = new Uint8Array([...(random.next() < 0.3 ? [0xef, 0xbb, 0xbf] : []), ...new TextEncoder().encode(text)])
      else if (kind < 0.5) bytes = new Uint8Array([0xff, 0xfe, ...utf16(text, true), ...(random.next() < 0.2 ? [0x41] : [])])
      else if (kind < 0.6) bytes = new Uint8Array([0xfe, 0xff, ...utf16(text, false), ...(random.next() < 0.2 ? [0x41] : [])])
      else bytes = new Uint8Array(Array.from({ length: int(random, 0, 40) }, () => (random.next() < 0.5 ? int(random, 0x80, 0xff) : int(random, 0, 0x7f))))
      same(`decodeText ${k}`, decodeText(bytes), runData('files.decodeText', { bytes: [...bytes] }))
    }
  }, 120_000)
})

describe('storing the worksheet', () => {
  /** Stored data as found: a worksheet as saved, or damaged in one of many ways. */
  function stored(random: Random): unknown {
    const data = JSON.parse(JSON.stringify(serialize(randomWorksheet(random)))) as { version: unknown; columns: Record<string, unknown>[] }
    const damage = random.next()
    if (damage < 0.5) return data
    if (damage < 0.55) data.version = pick(random, [2, '1', 1.5, null, 0])
    else if (damage < 0.6) return pick(random, [null, 1, 'x', [], {}, { version: 1 }, { version: 1, columns: {} }])
    else if (data.columns.length > 0) {
      const column = pick(random, data.columns)
      const part = random.next()
      if (part < 0.2) column.type = pick(random, ['Numeric', 'number', null, 1])
      else if (part < 0.4) column.name = pick(random, [null, 1, undefined])
      else if (part < 0.6) column.values = pick(random, [null, 'x', {}])
      else if (part < 0.8) column.values = [...(column.values as unknown[]), pick(random, ['x', 1, true, {}, [], null, 1e308])]
      else column.extra = 'kept out'
    }
    return data
  }

  it('agrees on 5,000 seeded random worksheets saved, read back and damaged', () => {
    const random = createRandom(SEED + 36)
    for (let k = 0; k < 5_000; k++) {
      const worksheet = randomWorksheet(random)
      same(`serialize ${k}`, serialize(worksheet), runData('storage.serialize', { worksheet }))
      const data = stored(random)
      same(`deserialize ${k}`, deserialize(data), runData('storage.deserialize', { data }))
      const record = pick(random, [data, { savedAt: int(random, 0, 2e12), worksheet: data }, { savedAt: '1', worksheet: data }, { savedAt: 5 }, { worksheet: data }])
      same(`readAutosave ${k}`, readAutosave(record), runData('storage.readAutosave', { data: record }))
    }
  }, 120_000)
})
