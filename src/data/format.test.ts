import { describe, expect, it } from 'vitest'
import { columnLabel, displayNumber, displayValue, formatDate, formatNumber, formatValue } from './format'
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

describe('displayNumber', () => {
  it('hides the noise that calculations leave in the last digits', () => {
    expect(formatNumber(10.2 - 10, MX)).toBe('0.199999999999999')
    expect(displayNumber(10.2 - 10, MX)).toBe('0.2')
    expect(displayNumber(1000.2 - 1000, MX)).toBe('0.2')
    expect(displayNumber(1 / 3, ES)).toBe('0,333333333333')
  })

  it('never cuts the digits before the decimal point', () => {
    expect(displayNumber(12345678901234, MX)).toBe('12345678901234')
    expect(displayNumber(1234567890123.25, MX)).toBe('1234567890123')
    expect(displayNumber(0, MX)).toBe('0')
    expect(displayNumber(-2.5e-9, MX)).toBe('-2.5e-9')
  })

  it('applies to numeric columns only', () => {
    expect(displayValue(10.2 - 10, 'numeric', MX)).toBe('0.2')
    expect(displayValue(null, 'numeric', MX)).toBe('*')
    expect(displayValue('10.2 - 10', 'text', MX)).toBe('10.2 - 10')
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
