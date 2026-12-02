import { describe, expect, it } from 'vitest'
import { columnLabel, formatDate, formatNumber, formatValue } from './format'
import type { Regional } from './regional'
import type { Column } from './worksheet'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }
const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const ES: Regional = { decimal: ',', dateOrder: 'dmy' }
const JP: Regional = { decimal: '.', dateOrder: 'ymd' }

describe('formatNumber', () => {
  it('shows values as entered, without float noise', () => {
    expect(formatNumber(12, MX)).toBe('12')
    expect(formatNumber(10.0234, MX)).toBe('10.0234')
    expect(formatNumber(0.1 + 0.2, MX)).toBe('0.3')
    expect(formatNumber(-1234.5, MX)).toBe('-1234.5')
    expect(formatNumber(1e21, MX)).toBe('1e+21')
  })

  it('uses the locale decimal separator', () => {
    expect(formatNumber(10.25, ES)).toBe('10,25')
    expect(formatNumber(1.5e-7, ES)).toBe('1,5e-7')
  })
})

describe('formatDate', () => {
  const date = Date.UTC(2026, 11, 2)
  it('follows the locale order', () => {
    expect(formatDate(date, US)).toBe('12/02/2026')
    expect(formatDate(date, MX)).toBe('02/12/2026')
    expect(formatDate(date, JP)).toBe('2026-12-02')
  })

  it('adds the time when there is one', () => {
    expect(formatDate(Date.UTC(2026, 11, 2, 8, 5), MX)).toBe('02/12/2026 08:05')
    expect(formatDate(Date.UTC(2026, 11, 2, 8, 5, 9), MX)).toBe('02/12/2026 08:05:09')
  })
})

describe('formatValue', () => {
  it('shows missing numbers and dates as *, and missing text as blank', () => {
    expect(formatValue(null, 'numeric', MX)).toBe('*')
    expect(formatValue(null, 'date', MX)).toBe('*')
    expect(formatValue(null, 'text', MX)).toBe('')
  })

  it('formats by column type', () => {
    expect(formatValue(1.5, 'numeric', ES)).toBe('1,5')
    expect(formatValue(Date.UTC(2026, 11, 2), 'date', MX)).toBe('02/12/2026')
    expect(formatValue('Line A', 'text', MX)).toBe('Line A')
  })
})

describe('columnLabel', () => {
  const col = (type: Column['type'], values: Column['values']): Column => ({ name: '', type, values })

  it('numbers columns from C1 and marks text and date columns that hold data', () => {
    expect(columnLabel(0)).toBe('C1')
    expect(columnLabel(9, col('numeric', [1]))).toBe('C10')
    expect(columnLabel(1, col('text', ['A']))).toBe('C2-T')
    expect(columnLabel(2, col('date', [0]))).toBe('C3-D')
    expect(columnLabel(3, col('text', []))).toBe('C4')
  })
})
