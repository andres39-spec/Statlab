import { describe, expect, it } from 'vitest'
import { inferType, parseDate, parseInput, parseNumber } from './parse'
import type { Regional } from './regional'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }
const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const ES: Regional = { decimal: ',', dateOrder: 'dmy' }

describe('parseNumber', () => {
  it.each([
    ['12', 12],
    ['-3.5', -3.5],
    ['+0.25', 0.25],
    ['.5', 0.5],
    ['5.', 5],
    ['1e-3', 0.001],
    ['2.5E+2', 250],
    ['  42  ', 42],
    ['1,234.5', 1234.5],
    ['1,234,567', 1234567],
    ['−7', -7], // Unicode minus sign, as some programs copy it
  ])('reads %j as %d with "." decimals', (text, value) => {
    expect(parseNumber(text, '.')).toBe(value)
  })

  it.each([
    ['1,5', 1.5],
    ['1,23', 1.23],
    ['-0,25', -0.25],
    ['1.234,5', 1234.5],
    ['1.234.567', 1234567],
  ])('reads %j as %d with "," decimals', (text, value) => {
    expect(parseNumber(text, ',')).toBe(value)
  })

  it('reads unambiguous decimal commas whatever the preference', () => {
    expect(parseNumber('1,5', '.')).toBe(1.5)
    expect(parseNumber('1.234,5', '.')).toBe(1234.5)
  })

  it('reads unambiguous decimal points whatever the preference', () => {
    expect(parseNumber('1.5', ',')).toBe(1.5)
    expect(parseNumber('1,234.5', ',')).toBe(1234.5)
  })

  it('settles ambiguous separators with the preference', () => {
    expect(parseNumber('1,234', '.')).toBe(1234)
    expect(parseNumber('1,234', ',')).toBe(1.234)
    expect(parseNumber('1.234', '.')).toBe(1.234)
    expect(parseNumber('1.234', ',')).toBe(1234)
  })

  it.each(['', 'abc', '1.2.3,4,5', '12abc', '1 234', 'NaN', 'Infinity', '--1', '.', '1e', '0x10', '1e400'])(
    'rejects %j',
    (text) => {
      expect(parseNumber(text, '.')).toBeNull()
    },
  )
})

const utc = (y: number, m: number, d: number, h = 0, min = 0, s = 0) => Date.UTC(y, m - 1, d, h, min, s)

describe('parseDate', () => {
  it('reads ISO dates and times in every locale', () => {
    for (const order of ['mdy', 'dmy', 'ymd'] as const) {
      expect(parseDate('2026-12-02', order)).toBe(utc(2026, 12, 2))
      expect(parseDate('2026-12-02 14:30', order)).toBe(utc(2026, 12, 2, 14, 30))
      expect(parseDate('2026-12-02T14:30:15', order)).toBe(utc(2026, 12, 2, 14, 30, 15))
    }
  })

  it('reads slash dates in the locale order', () => {
    expect(parseDate('12/2/2026', 'mdy')).toBe(utc(2026, 12, 2))
    expect(parseDate('2/12/2026', 'dmy')).toBe(utc(2026, 12, 2))
    expect(parseDate('02.12.2026', 'dmy')).toBe(utc(2026, 12, 2))
    expect(parseDate('2026/12/02', 'dmy')).toBe(utc(2026, 12, 2))
    expect(parseDate('2/12/2026 8:05', 'dmy')).toBe(utc(2026, 12, 2, 8, 5))
  })

  it('maps two-digit years to 1970-2069', () => {
    expect(parseDate('12/2/26', 'mdy')).toBe(utc(2026, 12, 2))
    expect(parseDate('12/2/85', 'mdy')).toBe(utc(1985, 12, 2))
  })

  it('handles leap years', () => {
    expect(parseDate('29/02/2024', 'dmy')).toBe(utc(2024, 2, 29))
    expect(parseDate('29/02/2023', 'dmy')).toBeNull()
    expect(parseDate('29/02/2000', 'dmy')).toBe(utc(2000, 2, 29))
    expect(parseDate('29/02/1900', 'dmy')).toBeNull()
  })

  it.each(['31/02/2026', '13/13/2026', '2026-13-01', '2026-12-02 24:00', '2026-12-02 10:60', '1/2', '1.5', 'abc', '1.234.567'])(
    'rejects %j',
    (text) => {
      expect(parseDate(text, 'dmy')).toBeNull()
    },
  )
})

describe('parseInput', () => {
  it('treats blank and * as missing', () => {
    expect(parseInput('', MX)).toEqual({ kind: 'missing' })
    expect(parseInput('   ', MX)).toEqual({ kind: 'missing' })
    expect(parseInput('*', MX)).toEqual({ kind: 'missing' })
  })

  it('prefers a number, then a date, then text', () => {
    expect(parseInput('10.25', MX)).toEqual({ kind: 'number', value: 10.25 })
    expect(parseInput('10,25', ES)).toEqual({ kind: 'number', value: 10.25 })
    expect(parseInput('2/12/2026', MX)).toEqual({ kind: 'date', value: utc(2026, 12, 2) })
    expect(parseInput('12/2/2026', US)).toEqual({ kind: 'date', value: utc(2026, 12, 2) })
    expect(parseInput('  Line A ', MX)).toEqual({ kind: 'text', value: 'Line A' })
  })
})

describe('inferType', () => {
  const p = (...cells: string[]) => cells.map((cell) => parseInput(cell, MX))

  it('finds numeric, date and text columns, ignoring missing cells', () => {
    expect(inferType(p('1', '', '2.5', '*'))).toBe('numeric')
    expect(inferType(p('2026-12-01', '', '2026-12-02'))).toBe('date')
    expect(inferType(p('A', 'B', '3'))).toBe('text')
  })

  it('treats a mix of numbers and dates as text', () => {
    expect(inferType(p('1', '2026-12-01'))).toBe('text')
  })

  it('has no type for a block of missing cells', () => {
    expect(inferType(p('', '*'))).toBeNull()
  })
})
