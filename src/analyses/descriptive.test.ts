import { describe, expect, it } from 'vitest'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { dataDecimals, descriptiveScript, formatStatistic, readDescriptive, STATISTICS, variableName } from './descriptive'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const DE: Regional = { decimal: ',', dateOrder: 'dmy' }

const sheet: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.2, 9.85, null, 10, null] },
    { name: '', type: 'numeric', values: [1, 2] },
    { name: 'C2', type: 'numeric', values: [3] },
    { name: 'Say "hi" \\ there', type: 'numeric', values: [1e-7, 2.5e21] },
  ],
}

describe('the Python code for descriptive statistics', () => {
  it('holds each column in full, with nan for missing values, at the end too', () => {
    const { script, variables } = descriptiveScript(sheet, [0])
    expect(script.packages).toEqual(['numpy'])
    expect(script.code).toContain('    "Diameter": [\n        10.2, 9.85, nan, 10, nan,\n    ],')
    expect(script.code).toContain('method="weibull"')
    expect(variables).toEqual([{ name: 'Diameter', decimals: 2 }])
  })

  it('names unnamed columns C1, C2…, unless a column already has that name', () => {
    expect(variableName(sheet, 1)).toBe('C2_2')
    expect(variableName({ columns: [{ name: '', type: 'numeric', values: [1] }] }, 0)).toBe('C1')
    expect(descriptiveScript(sheet, [1, 2]).variables.map((v) => v.name)).toEqual(['C2_2', 'C2'])
  })

  it('writes names as Python strings and numbers as Python reads them back exactly', () => {
    const { script } = descriptiveScript(sheet, [3])
    expect(script.code).toContain('    "Say \\"hi\\" \\\\ there": [\n        1e-7, 2.5e+21,\n    ],')
  })

  it('breaks long columns into lines of ten values', () => {
    const long: Worksheet = { columns: [{ name: 'X', type: 'numeric', values: Array.from({ length: 25 }, (_, i) => i) }] }
    const lines = descriptiveScript(long, [0]).script.code.split('\n').filter((line) => /^ {8}\d/.test(line))
    expect(lines).toEqual(['        0, 1, 2, 3, 4, 5, 6, 7, 8, 9,', '        10, 11, 12, 13, 14, 15, 16, 17, 18, 19,', '        20, 21, 22, 23, 24,'])
  })
})

describe('reading the result back', () => {
  const variables = [{ name: 'Diameter', decimals: 2 }]
  const stats = { N: 3, 'N*': 1, Mean: 10, 'SE Mean': 0.1, StDev: 0.2, Minimum: 9.8, Q1: 9.8, Median: 10, Q3: 10.2, Maximum: 10.2 }

  it('keeps the statistics in order, for each variable', () => {
    expect(readDescriptive({ Diameter: stats }, variables)).toEqual({ kind: 'descriptive', rows: [{ ...variables[0], stats }] })
    expect(readDescriptive({ Diameter: { ...stats, StDev: null } }, variables)?.rows[0].stats.StDev).toBeNull()
  })

  it('refuses anything else', () => {
    expect(readDescriptive(null, variables)).toBeNull()
    expect(readDescriptive({}, variables)).toBeNull()
    expect(readDescriptive({ Diameter: { ...stats, Mean: 'ten' } }, variables)).toBeNull()
    const { Q3: _, ...missing } = stats
    expect(readDescriptive({ Diameter: missing }, variables)).toBeNull()
  })
})

describe('how results show', () => {
  it('uses two more decimals than the data has', () => {
    expect(dataDecimals([10.2, 9.85, null, 10])).toBe(2)
    expect(dataDecimals([12, 15])).toBe(0)
    expect(dataDecimals([0.1 + 0.2])).toBe(1)
    expect(dataDecimals([1e-7])).toBe(7)
    expect(dataDecimals([1 / 3])).toBe(6) // Decimals at 6 significant digits.
    expect(formatStatistic(10.033333333, 'Mean', 1, MX)).toBe('10.033')
    expect(formatStatistic(0.2081665999, 'StDev', 1, DE)).toBe('0,208')
    expect(formatStatistic(9.8, 'Minimum', 1, MX)).toBe('9.800')
    expect(formatStatistic(-0.00012, 'Mean', 0, MX)).toBe('-0.00012') // Never 0.00 for a value that is not 0.
  })

  it('shows counts as whole numbers, and a missing statistic as *', () => {
    expect(formatStatistic(125, 'N', 4, MX)).toBe('125')
    expect(formatStatistic(0, 'N*', 4, MX)).toBe('0')
    expect(formatStatistic(null, 'StDev', 2, MX)).toBe('*')
  })

  it('falls back to significant digits for very large or small values', () => {
    expect(formatStatistic(2.5e21, 'Maximum', 0, MX)).toBe('2.5e+21')
    expect(formatStatistic(1.23456789e-12, 'Mean', 2, DE)).toBe('1,23457e-12')
  })

  it('lists the conventional default statistics', () => {
    expect(STATISTICS).toEqual(['N', 'N*', 'Mean', 'SE Mean', 'StDev', 'Minimum', 'Q1', 'Median', 'Q3', 'Maximum'])
  })
})
