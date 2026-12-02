import { describe, expect, it } from 'vitest'
import type { Worksheet } from '../data/worksheet'
import { csvOptionsFor, worksheetToCsv } from './csv'

const ws: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.5, null, 9.75] },
    { name: 'Line', type: 'text', values: ['A', 'B, east', '5" bolt'] },
    { name: '', type: 'date', values: [Date.UTC(2026, 11, 2), null, Date.UTC(2026, 11, 2, 8, 5)] },
    { name: '', type: 'numeric', values: [] },
  ],
}

describe('csvOptionsFor', () => {
  it('uses commas and decimal points where the locale writes 1.5', () => {
    expect(csvOptionsFor({ decimal: '.', dateOrder: 'dmy' })).toEqual({ delimiter: ',', decimal: '.' })
  })

  it('uses semicolons and decimal commas where the locale writes 1,5, as Excel there expects', () => {
    expect(csvOptionsFor({ decimal: ',', dateOrder: 'dmy' })).toEqual({ delimiter: ';', decimal: ',' })
  })
})

describe('worksheetToCsv', () => {
  it('writes names (or column labels), values, blank missing cells and ISO dates', () => {
    expect(worksheetToCsv(ws, { delimiter: ',', decimal: '.' })).toBe(
      'Diameter,Line,C3\r\n' +
        '10.5,A,2026-12-02\r\n' +
        ',"B, east",\r\n' +
        '9.75,"5"" bolt",2026-12-02 08:05\r\n',
    )
  })

  it('writes decimal commas with semicolons', () => {
    expect(worksheetToCsv(ws, { delimiter: ';', decimal: ',' }).split('\r\n')[1]).toBe('10,5;A;2026-12-02')
  })

  it('writes nothing for an empty worksheet', () => {
    expect(worksheetToCsv({ columns: [] }, { delimiter: ',', decimal: '.' })).toBe('')
  })
})
