import { describe, expect, it } from 'vitest'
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
} from './operations'
import type { Regional } from './regional'
import type { Worksheet } from './worksheet'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const day = (y: number, m: number, d: number, h = 0) => Date.UTC(y, m - 1, d, h)
const values = (ws: Worksheet) => ws.columns.map((c) => c.values)

const sheet: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.2, 9.8, null, 10.0] },
    { name: 'Line', type: 'text', values: ['Line 10', 'Line 2', 'Line 1', 'Line 2'] },
  ],
}

describe('sortRows', () => {
  it('sorts the chosen columns by a key, keeping missing values last', () => {
    expect(values(sortRows(sheet, [0, 1], [{ column: 0, descending: false }]))).toEqual([
      [9.8, 10.0, 10.2, null],
      ['Line 2', 'Line 2', 'Line 10', 'Line 1'],
    ])
    expect(values(sortRows(sheet, [0, 1], [{ column: 0, descending: true }]))[0]).toEqual([10.2, 10.0, 9.8, null])
  })

  it('orders text naturally and keeps ties in their original order', () => {
    const sorted = sortRows(sheet, [0, 1], [{ column: 1, descending: false }])
    expect(values(sorted)).toEqual([
      [null, 9.8, 10.0, 10.2],
      ['Line 1', 'Line 2', 'Line 2', 'Line 10'],
    ])
  })

  it('uses later keys to break ties', () => {
    const sorted = sortRows(sheet, [0, 1], [
      { column: 1, descending: false },
      { column: 0, descending: true },
    ])
    expect(sorted.columns[0].values).toEqual([null, 10.0, 9.8, 10.2])
  })

  it('leaves columns that are not chosen alone', () => {
    const sorted = sortRows(sheet, [0], [{ column: 0, descending: false }])
    expect(sorted.columns[1]).toBe(sheet.columns[1])
  })
})

describe('rows', () => {
  it('keeps the rows a test accepts, across every column', () => {
    expect(values(filterRows(sheet, (row) => row !== 1))).toEqual([
      [10.2, null, 10.0],
      ['Line 10', 'Line 1', 'Line 2'],
    ])
  })

  it('deletes and inserts rows', () => {
    expect(values(deleteRows(sheet, 1, 2))).toEqual([
      [10.2, 10.0],
      ['Line 10', 'Line 2'],
    ])
    expect(values(insertRows(sheet, 1, 2))[0]).toEqual([10.2, null, null, 9.8, null, 10.0])
  })

  it('reads row lists like 1:3, 7', () => {
    expect(parseRowList('1:3, 7')).toEqual([0, 1, 2, 6])
    expect(parseRowList(' 5 ; 2 ')).toEqual([1, 4])
    expect(parseRowList('3:1')).toEqual([0, 1, 2])
    expect(parseRowList('0')).toBeNull()
    expect(parseRowList('a')).toBeNull()
    expect(parseRowList('')).toBeNull()
    // Past 2^53 a row number cannot be counted on from (this looped forever until R5).
    expect(parseRowList('100000000000000000000')).toBeNull()
    expect(parseRowList('9007199254740991')).toEqual([9007199254740990])
  })
})

describe('columns', () => {
  it('inserts and deletes columns', () => {
    const inserted = insertColumns(sheet, 1, 2)
    expect(inserted.columns.map((c) => c.name)).toEqual(['Diameter', '', '', 'Line'])
    expect(deleteColumns(inserted, 1, 2)).toEqual(sheet)
  })

  it('stores a result column, keeping its name unique', () => {
    const stored = storeColumn(sheet, 3, { name: 'diameter', type: 'numeric', values: [1, null] })
    expect(stored.columns.map((c) => [c.name, c.values])).toEqual([
      ['Diameter', [10.2, 9.8, null, 10.0]],
      ['Line', ['Line 10', 'Line 2', 'Line 1', 'Line 2']],
      ['', []],
      ['diameter_2', [1, null]],
    ])
  })
})

describe('stack and unstack', () => {
  const wide: Worksheet = {
    columns: [
      { name: 'Before', type: 'numeric', values: [1, 2] },
      { name: '', type: 'numeric', values: [3] },
    ],
  }

  it('stacks columns into one, with a column saying where each value came from', () => {
    const stacked = stackColumns(wide, [0, 1], { target: 2, subscripts: 3, names: ['Stacked', 'Source'] }, MX)
    expect(stacked.columns.slice(2)).toEqual([
      { name: 'Stacked', type: 'numeric', values: [1, 2, 3] },
      { name: 'Source', type: 'text', values: ['Before', 'Before', 'C2'] },
    ])
  })

  it('stacks mixed types as text', () => {
    const mixed: Worksheet = { columns: [...wide.columns, { name: 'Note', type: 'text', values: ['ok'] }] }
    const stacked = stackColumns(mixed, [0, 2], { target: 3, subscripts: null, names: ['All', ''] }, MX)
    expect(stacked.columns[3]).toEqual({ name: 'All', type: 'text', values: ['1', '2', 'ok'] })
  })

  it('unstacks one column into a column per group, in order of appearance', () => {
    const long: Worksheet = {
      columns: [
        { name: 'Width', type: 'numeric', values: [4.1, 4.3, 4.2, 4.4, 4.0] },
        { name: 'Line', type: 'text', values: ['B', 'A', 'B', null, 'A'] },
      ],
    }
    const unstacked = unstackColumn(long, 0, 1, 2, MX)
    expect(unstacked.columns.slice(2)).toEqual([
      { name: 'Width_B', type: 'numeric', values: [4.1, 4.2] },
      { name: 'Width_A', type: 'numeric', values: [4.3, 4.0] },
    ])
  })
})

describe('recodeColumn', () => {
  it('maps values and ranges to new values, leaving the rest as they were', () => {
    const ws: Worksheet = { columns: [{ name: 'Size', type: 'numeric', values: [1, 5, 12, null, 7] }] }
    const { worksheet } = recodeColumn(ws, 0, [{ from: '1:5', to: 'Small' }, { from: '*', to: 'Unknown' }], 1, MX)
    expect(worksheet.columns[1]).toEqual({ name: '', type: 'text', values: ['Small', 'Small', '12', 'Unknown', '7'] })
  })

  it('recodes text exactly, and numbers to numbers', () => {
    const ws: Worksheet = { columns: [{ name: 'Shift', type: 'text', values: ['day', 'night', 'Day'] }] }
    const { worksheet } = recodeColumn(ws, 0, [{ from: 'day', to: '1' }, { from: 'night', to: '2' }, { from: 'Day', to: '1' }], 0, MX)
    expect(worksheet.columns[0]).toEqual({ name: 'Shift', type: 'numeric', values: [1, 2, 1] })
  })
})

describe('changeColumnType', () => {
  it('turns text back into numbers, counting what could not be read', () => {
    const ws: Worksheet = { columns: [{ name: 'X', type: 'text', values: ['10.5', 'n/a', '1,5', null] }] }
    const { worksheet, failed } = changeColumnType(ws, 0, 'numeric', MX)
    expect(worksheet.columns[0]).toEqual({ name: 'X', type: 'numeric', values: [10.5, null, 1.5, null] })
    expect(failed).toBe(1)
  })

  it('turns numbers into text as shown', () => {
    const ws: Worksheet = { columns: [{ name: '', type: 'numeric', values: [1.5, null] }] }
    expect(changeColumnType(ws, 0, 'text', { decimal: ',', dateOrder: 'dmy' }).worksheet.columns[0]).toEqual({
      name: '',
      type: 'text',
      values: ['1,5', null],
    })
  })

  it('converts between dates and Excel day numbers', () => {
    const ws: Worksheet = { columns: [{ name: '', type: 'date', values: [day(2026, 12, 2, 12)] }] }
    const numbers = changeColumnType(ws, 0, 'numeric', MX).worksheet
    expect(numbers.columns[0].values).toEqual([46358.5]) // What Excel shows for 2 Dec 2026, 12:00.
    expect(changeColumnType(numbers, 0, 'date', MX).worksheet.columns[0].values).toEqual([day(2026, 12, 2, 12)])
  })

  it('reads dates from text', () => {
    const ws: Worksheet = { columns: [{ name: '', type: 'text', values: ['02/12/2026', 'soon'] }] }
    const { worksheet, failed } = changeColumnType(ws, 0, 'date', MX)
    expect(worksheet.columns[0]).toEqual({ name: '', type: 'date', values: [day(2026, 12, 2), null] })
    expect(failed).toBe(1)
  })
})

describe('extractDatePart', () => {
  const ws: Worksheet = { columns: [{ name: 'When', type: 'date', values: [day(2026, 12, 31, 18), null, day(2027, 1, 4, 6)] }] }

  it.each([
    ['year', [2026, null, 2027]],
    ['quarter', [4, null, 1]],
    ['month', [12, null, 1]],
    ['day', [31, null, 4]],
    ['weekday', [4, null, 1]], // Thursday, Monday.
    ['week', [53, null, 1]], // ISO weeks: 31 Dec 2026 is in week 53.
    ['hour', [18, null, 6]],
  ] as const)('%s', (part, expected) => {
    const out = extractDatePart(ws, 0, part, 1)
    expect(out.columns[1]).toEqual({ name: '', type: 'numeric', values: expected })
  })

  it('drops the time for the date part', () => {
    expect(extractDatePart(ws, 0, 'date', 1).columns[1]).toEqual({
      name: '',
      type: 'date',
      values: [day(2026, 12, 31), null, day(2027, 1, 4)],
    })
  })
})

describe('patternedValues', () => {
  it('repeats each value and the whole list', () => {
    expect(patternedValues({ first: 1, last: 3, step: 1, eachTimes: 2, listTimes: 2 })).toEqual([1, 1, 2, 2, 3, 3, 1, 1, 2, 2, 3, 3])
  })

  it('counts down and handles decimal steps without drift', () => {
    expect(patternedValues({ first: 1, last: 0, step: -0.25, eachTimes: 1, listTimes: 1 })).toEqual([1, 0.75, 0.5, 0.25, 0])
    expect(patternedValues({ first: 0, last: 0.3, step: 0.1, eachTimes: 1, listTimes: 1 })).toEqual([0, 0.1, 0.2, 0.3])
  })

  it('refuses patterns that never reach the end or are too long', () => {
    expect(patternedValues({ first: 1, last: 5, step: 0, eachTimes: 1, listTimes: 1 })).toBeNull()
    expect(patternedValues({ first: 1, last: 5, step: -1, eachTimes: 1, listTimes: 1 })).toBeNull()
    expect(patternedValues({ first: 1, last: 2, step: 1, eachTimes: 0, listTimes: 1 })).toBeNull()
    expect(patternedValues({ first: 1, last: 1e7, step: 1, eachTimes: 1, listTimes: 1 })).toBeNull()
  })
})

describe('missing values at the end of a column', () => {
  it('stay in the column through a sort, a subset and a row deletion', () => {
    const ws: Worksheet = { columns: [{ name: 'X', type: 'numeric', values: [3, null, 1] }] }
    expect(values(sortRows(ws, [0], [{ column: 0, descending: false }]))).toEqual([[1, 3, null]])
    expect(values(filterRows({ columns: [{ name: 'X', type: 'numeric', values: [1, 2, null, 4] }] }, (row) => row !== 3))).toEqual([
      [1, 2, null],
    ])
    expect(values(deleteRows({ columns: [{ name: 'X', type: 'numeric', values: [null, 2, null] }] }, 1, 1))).toEqual([[null, null]])
  })

  it('do not grow from rows past the end of a shorter column', () => {
    const ws: Worksheet = {
      columns: [
        { name: 'Key', type: 'numeric', values: [3, 1, 2, 4] },
        { name: 'Short', type: 'numeric', values: [30, 10] },
      ],
    }
    // Sorting by Key takes rows 2, 3, 1, 4: Short has no row 3, which becomes missing inside it.
    expect(values(sortRows(ws, [0, 1], [{ column: 0, descending: false }]))).toEqual([
      [1, 2, 3, 4],
      [10, null, 30],
    ])
    expect(values(deleteRows(ws, 0, 0))).toEqual([[1, 2, 4], [10]])
  })

  it('stay in a stored column, as a calculation gives them', () => {
    expect(values(storeColumn({ columns: [] }, 0, { name: 'R', type: 'numeric', values: [1, null] }))).toEqual([[1, null]])
  })
})
