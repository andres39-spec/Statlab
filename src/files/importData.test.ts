import { describe, expect, it } from 'vitest'
import { emptyWorksheet, rowCount, type Worksheet } from '../data/worksheet'
import { importRows, suggestHeader, type ImportOptions } from './importData'

const options = (overrides: Partial<ImportOptions> = {}): ImportOptions => ({
  header: true,
  decimal: '.',
  dateOrder: 'dmy',
  mode: 'replace',
  ...overrides,
})

const table = [
  ['Diameter', 'Line', 'Date'],
  ['10.02', 'A', '01/12/2026'],
  ['10.05', 'B', '02/12/2026'],
]

describe('importRows', () => {
  it('takes column names from the first row and types each column', () => {
    const { worksheet } = importRows(emptyWorksheet(), table, options())
    expect(worksheet.columns).toEqual([
      { name: 'Diameter', type: 'numeric', values: [10.02, 10.05] },
      { name: 'Line', type: 'text', values: ['A', 'B'] },
      { name: 'Date', type: 'date', values: [Date.UTC(2026, 11, 1), Date.UTC(2026, 11, 2)] },
    ])
  })

  it('keeps the first row as data when there is no header', () => {
    const { worksheet } = importRows(emptyWorksheet(), [['1'], ['2']], options({ header: false }))
    expect(worksheet.columns).toEqual([{ name: '', type: 'numeric', values: [1, 2] }])
  })

  it('reads numbers with the chosen decimal separator', () => {
    const { worksheet } = importRows(emptyWorksheet(), [['x'], ['1,5'], ['1,234']], options({ decimal: ',' }))
    expect(worksheet.columns[0].values).toEqual([1.5, 1.234])
  })

  it('reads dates in the chosen order', () => {
    const { worksheet } = importRows(emptyWorksheet(), [['When'], ['12/01/2026']], options({ dateOrder: 'mdy' }))
    expect(worksheet.columns[0].values).toEqual([Date.UTC(2026, 11, 1)])
  })

  it('replaces the worksheet', () => {
    const start: Worksheet = { columns: [{ name: 'Old', type: 'numeric', values: [1, 2, 3, 4] }] }
    const { worksheet } = importRows(start, table, options())
    expect(worksheet.columns.map((c) => c.name)).toEqual(['Diameter', 'Line', 'Date'])
    expect(rowCount(worksheet)).toBe(2)
  })

  it('adds after the last used column, keeping names unique', () => {
    const start: Worksheet = {
      columns: [
        { name: 'Line', type: 'text', values: ['X'] },
        { name: '', type: 'numeric', values: [] },
      ],
    }
    const { worksheet } = importRows(start, table, options({ mode: 'append' }))
    expect(worksheet.columns.map((c) => c.name)).toEqual(['Line', 'Diameter', 'Line_2', 'Date'])
    expect(worksheet.columns[0].values).toEqual(['X'])
  })

  it('keeps columns marked as text as text, leading zeros and all', () => {
    const { worksheet } = importRows(emptyWorksheet(), [['Lot', 'Size'], ['0012', '5'], ['0100', '6']], options({ textColumns: [0] }))
    expect(worksheet.columns.map((c) => [c.type, c.values])).toEqual([
      ['text', ['0012', '0100']],
      ['numeric', [5, 6]],
    ])
  })

  it('ignores blank rows at the end of a file', () => {
    const { worksheet } = importRows(emptyWorksheet(), [['a'], ['1'], [''], ['']], options())
    expect(rowCount(worksheet)).toBe(1)
  })

  it('imports a header with no data rows as named, empty columns', () => {
    const { worksheet } = importRows(emptyWorksheet(), [['A', 'B']], options())
    expect(worksheet.columns.map((c) => [c.name, c.values.length])).toEqual([
      ['A', 0],
      ['B', 0],
    ])
  })
})

describe('suggestHeader', () => {
  const MX = { decimal: '.', dateOrder: 'dmy' } as const

  it('suggests a header when the first row is text', () => {
    expect(suggestHeader(table, MX)).toBe(true)
    expect(suggestHeader([['Name', 'Line'], ['Ana', 'A']], MX)).toBe(true)
  })

  it('does not when the first row holds numbers or dates, or is blank', () => {
    expect(suggestHeader([['10.02', 'A'], ['10.05', 'B']], MX)).toBe(false)
    expect(suggestHeader([['01/12/2026']], MX)).toBe(false)
    expect(suggestHeader([['', ''], ['1', '2']], MX)).toBe(false)
    expect(suggestHeader([], MX)).toBe(false)
  })
})
