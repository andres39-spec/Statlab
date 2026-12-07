import { describe, expect, it } from 'vitest'
import { scatterDrawing } from '../charts/scatter'
import { countData, importRows } from '../files/importData'
import { parseDelimited } from './delimited'
import { largest, smallest } from './extent'
import { emptyWorksheet, rowCount } from './worksheet'

const LONG = 300_000

describe('largest and smallest', () => {
  it('give what Math.max and Math.min give, NaN and -0 included', () => {
    for (const values of [[3, 1, 2], [-1, -5], [0, -0], [-0, 0], [1, Number.NaN, 2], [], [-Infinity], [5e-324, -5e-324]]) {
      expect(Object.is(largest(values), Math.max(...values))).toBe(true)
      expect(Object.is(smallest(values), Math.min(...values))).toBe(true)
      expect(Object.is(largest(values, 0), Math.max(0, ...values))).toBe(true)
    }
  })

  it('take more values than a call can have arguments', () => {
    const values = Array.from({ length: LONG }, (_, i) => (i * 7919) % LONG)
    expect(() => Math.max(...values)).toThrow(RangeError)
    expect([smallest(values), largest(values)]).toEqual([0, LONG - 1])
  })
})

// Each of these overflowed the call stack before, past roughly 100,000 rows.
describe('long files and columns', () => {
  const text = Array.from({ length: LONG }, (_, i) => `${i},${i % 7}`).join('\r\n')

  it('read a CSV file and put it in the worksheet', () => {
    const rows = parseDelimited(text, ',')
    expect(rows).toHaveLength(LONG)
    expect(countData(rows, false)).toEqual({ rows: LONG, columns: 2 })
    const { worksheet } = importRows(emptyWorksheet(), rows, { header: false, decimal: '.', dateOrder: 'mdy', mode: 'replace' })
    expect(rowCount(worksheet)).toBe(LONG)
    const pasted = importRows(emptyWorksheet(), [['x', 'y'], ...rows], { header: true, decimal: '.', dateOrder: 'mdy', mode: 'replace' })
    expect(pasted.worksheet.columns.map((column) => column.name)).toEqual(['x', 'y'])
  })

  it('draw a scatterplot of them', () => {
    const x = Array.from({ length: LONG }, (_, i) => i)
    const drawing = scatterDrawing({
      title: 'y vs x',
      xTitle: 'x',
      yTitle: 'y',
      label: 'y vs x',
      series: [{ name: null, x, y: x.map((i) => i % 7), tip: () => '', line: { intercept: 0, slope: 0, tip: '' } }],
      decimal: '.',
    })
    expect(drawing.shapes.length).toBeGreaterThan(LONG)
  })
})
