import { describe, expect, it } from 'vitest'
import type { Regional } from './regional'
import {
  cellAt,
  clearRange,
  emptyWorksheet,
  pasteBlock,
  renameColumn,
  rowCount,
  usedColumnCount,
  writeBlock,
  type Worksheet,
} from './worksheet'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const ES: Regional = { decimal: ',', dateOrder: 'dmy' }

const sheet = (...columns: Worksheet['columns']): Worksheet => ({ columns })

describe('writeBlock', () => {
  it('types an empty column from what is entered', () => {
    const { worksheet, conversions } = writeBlock(emptyWorksheet(), 0, 0, [['10.02'], ['*'], ['10.05']], MX)
    expect(worksheet.columns[0]).toEqual({ name: '', type: 'numeric', values: [10.02, null, 10.05] })
    expect(conversions).toEqual([])
  })

  it('creates the columns and rows it needs, leaving earlier ones empty', () => {
    const { worksheet } = writeBlock(emptyWorksheet(), 2, 2, [['5']], MX)
    expect(worksheet.columns).toHaveLength(3)
    expect(worksheet.columns[0].values).toEqual([])
    expect(worksheet.columns[2].values).toEqual([null, null, 5])
    expect(rowCount(worksheet)).toBe(3)
  })

  it('turns a numeric column into text when text is entered, keeping the numbers as shown', () => {
    const start = sheet({ name: 'Diameter', type: 'numeric', values: [10.5, null, 11] })
    const { worksheet, conversions } = writeBlock(start, 1, 0, [['n/a']], ES)
    expect(worksheet.columns[0]).toEqual({ name: 'Diameter', type: 'text', values: ['10,5', 'n/a', '11'] })
    expect(conversions).toEqual([{ column: 0, from: 'numeric', to: 'text' }])
  })

  it('stores numbers entered into a text column as text, as typed', () => {
    const start = sheet({ name: 'Lot', type: 'text', values: ['A1'] })
    const { worksheet, conversions } = writeBlock(start, 1, 0, [['1,5']], MX)
    expect(worksheet.columns[0].values).toEqual(['A1', '1,5'])
    expect(conversions).toEqual([])
  })

  it('keeps * as text in a text column, where only a blank is missing', () => {
    const start = sheet({ name: '', type: 'text', values: ['A'] })
    expect(writeBlock(start, 1, 0, [['*'], ['']], MX).worksheet.columns[0].values).toEqual(['A', '*'])
  })

  it('reads dates into a date column', () => {
    const { worksheet } = writeBlock(emptyWorksheet(), 0, 0, [['02/12/2026'], ['2026-12-03']], MX)
    expect(worksheet.columns[0]).toEqual({
      name: '',
      type: 'date',
      values: [Date.UTC(2026, 11, 2), Date.UTC(2026, 11, 3)],
    })
  })

  it('retypes a column whose data was all cleared', () => {
    const start = sheet({ name: 'X', type: 'numeric', values: [] })
    const { worksheet, conversions } = writeBlock(start, 0, 0, [['Good']], MX)
    expect(worksheet.columns[0]).toEqual({ name: 'X', type: 'text', values: ['Good'] })
    expect(conversions).toEqual([])
  })

  it('shortens a column when blanks are written over its last values', () => {
    const start = sheet({ name: '', type: 'numeric', values: [1, 2, 3] })
    expect(writeBlock(start, 1, 0, [[''], ['']], MX).worksheet.columns[0].values).toEqual([1])
  })

  it('does not change the worksheet it was given', () => {
    const start = sheet({ name: '', type: 'numeric', values: [1] })
    writeBlock(start, 0, 0, [['x']], MX)
    expect(start.columns[0]).toEqual({ name: '', type: 'numeric', values: [1] })
  })
})

describe('pasteBlock', () => {
  const excel = [
    ['Diameter', 'Line', 'Date'],
    ['10.02', 'A', '01/12/2026'],
    ['10.05', 'B', '02/12/2026'],
  ]

  it('uses the first row as column names when it is text above numbers or dates', () => {
    const { worksheet } = pasteBlock(emptyWorksheet(), 0, 0, excel, MX)
    expect(worksheet.columns.map((c) => [c.name, c.type])).toEqual([
      ['Diameter', 'numeric'],
      ['Line', 'text'],
      ['Date', 'date'],
    ])
    expect(cellAt(worksheet, 1, 0)).toBe(10.05)
    expect(rowCount(worksheet)).toBe(2)
  })

  it('keeps the first row as data when every column is text', () => {
    const { worksheet } = pasteBlock(emptyWorksheet(), 0, 0, [['A', 'x'], ['B', 'y']], MX)
    expect(worksheet.columns[0]).toEqual({ name: '', type: 'text', values: ['A', 'B'] })
  })

  it('only looks for names when pasting at the top of empty columns', () => {
    const lower = pasteBlock(emptyWorksheet(), 3, 0, excel, MX).worksheet
    expect(lower.columns[0].name).toBe('')
    expect(lower.columns[0].type).toBe('text')

    const filled = sheet({ name: '', type: 'numeric', values: [1] })
    expect(pasteBlock(filled, 0, 0, excel, MX).worksheet.columns[0].name).toBe('')
  })

  it('takes names from the first row when pasting into the name row', () => {
    const { worksheet } = pasteBlock(emptyWorksheet(), -1, 0, [['Width', 'Width'], ['A', 'B']], MX)
    expect(worksheet.columns.map((c) => c.name)).toEqual(['Width', 'Width_2'])
    expect(worksheet.columns[0].values).toEqual(['A'])
  })

  it('fills a selection with a single copied value', () => {
    const { worksheet } = pasteBlock(emptyWorksheet(), 0, 0, [['7']], MX, { rows: 2, cols: 2 })
    expect(worksheet.columns.map((c) => c.values)).toEqual([
      [7, 7],
      [7, 7],
    ])
  })

  it('makes pasted names unique against existing columns', () => {
    const start = sheet({ name: 'Line', type: 'text', values: [] })
    const { worksheet } = pasteBlock(start, -1, 1, [['line']], MX)
    expect(worksheet.columns[1].name).toBe('line_2')
  })
})

describe('clearRange', () => {
  it('clears cells, keeping column types and names', () => {
    const start = sheet(
      { name: 'A', type: 'numeric', values: [1, 2, 3] },
      { name: 'B', type: 'text', values: ['x', 'y', 'z'] },
    )
    const cleared = clearRange(start, { top: 1, left: 0, bottom: 2, right: 0 })
    expect(cleared.columns[0]).toEqual({ name: 'A', type: 'numeric', values: [1] })
    expect(cleared.columns[1]).toBe(start.columns[1])
  })

  it('clears names when the range includes the name row', () => {
    const start = sheet({ name: 'A', type: 'numeric', values: [1] })
    expect(clearRange(start, { top: -1, left: 0, bottom: 0, right: 0 }).columns[0]).toEqual({
      name: '',
      type: 'numeric',
      values: [],
    })
  })
})

describe('renameColumn', () => {
  const start = sheet({ name: 'Diameter', type: 'numeric', values: [1] })

  it('names a column, creating it if needed', () => {
    const result = renameColumn(start, 2, '  Line ')
    expect(result.error).toBeUndefined()
    expect(result.worksheet.columns.map((c) => c.name)).toEqual(['Diameter', '', 'Line'])
  })

  it('refuses a name another column already uses, ignoring case', () => {
    const result = renameColumn(start, 1, 'diameter')
    expect(result.error).toBe('duplicate-name')
    expect(result.worksheet).toBe(start)
  })

  it('lets a column keep or recase its own name', () => {
    expect(renameColumn(start, 0, 'DIAMETER').worksheet.columns[0].name).toBe('DIAMETER')
  })
})

describe('missing values at the end of a column', () => {
  // A * at the end of a column counts as a missing value (N*), as statistics packages commonly do; blank cells past the
  // last entry are simply outside the column. A column's length tells the two apart.
  it('keeps a * typed at or past the end, so it counts as missing', () => {
    const start = sheet({ name: '', type: 'numeric', values: [1, 2] })
    expect(writeBlock(start, 2, 0, [['*']], MX).worksheet.columns[0].values).toEqual([1, 2, null])
    expect(writeBlock(start, 4, 0, [['*']], MX).worksheet.columns[0].values).toEqual([1, 2, null, null, null])
  })

  it('does not lengthen a column with blank cells', () => {
    const start = sheet({ name: '', type: 'numeric', values: [1] })
    expect(writeBlock(start, 0, 0, [['2'], [''], ['']], MX).worksheet.columns[0].values).toEqual([2])
  })

  it('keeps missing values already at the end when blanks are written above them', () => {
    const start = sheet({ name: '', type: 'numeric', values: [1, 2, null] })
    expect(writeBlock(start, 1, 0, [['']], MX).worksheet.columns[0].values).toEqual([1, null, null])
  })

  it('keeps them through a paste of columns with different lengths', () => {
    const { worksheet } = pasteBlock(
      emptyWorksheet(),
      0,
      0,
      [
        ['A', 'B'],
        ['1', '5'],
        ['*', ''],
        ['3', ''],
        ['*', ''],
      ],
      MX,
    )
    expect(worksheet.columns.map((c) => c.values)).toEqual([
      [1, null, 3, null],
      [5],
    ])
  })

  it('shortens a column when its last cells are cleared, but keeps a * above them', () => {
    expect(clearRange(sheet({ name: '', type: 'numeric', values: [1, 2, 3] }), { top: 1, bottom: 2, left: 0, right: 0 }).columns[0].values).toEqual([1])
    expect(clearRange(sheet({ name: '', type: 'numeric', values: [1, null, 3] }), { top: 2, bottom: 2, left: 0, right: 0 }).columns[0].values).toEqual([1, null])
    expect(clearRange(sheet({ name: '', type: 'numeric', values: [1, 2, null] }), { top: 0, bottom: 0, left: 0, right: 0 }).columns[0].values).toEqual([null, 2, null])
  })

  it('counts a column of missing values as used', () => {
    expect(usedColumnCount(sheet({ name: '', type: 'numeric', values: [null, null] }))).toBe(1)
    expect(rowCount(sheet({ name: '', type: 'numeric', values: [null, null] }))).toBe(2)
  })
})
