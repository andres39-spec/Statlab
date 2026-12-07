// @vitest-environment node
//
// Runs StatLab's descriptive statistics in Pyodide, the same Python and NumPy the browser
// runs, and checks them against certified and published reference values.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { descriptiveScript, readDescriptive, type DescriptiveRow } from './descriptive'

let pyodide: PyodideAPI
beforeAll(async () => {
  // node_modules/.statlab/pyodide/ is filled by scripts/pyodide/prepare.mjs, which npm test runs first.
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
}, 120_000)

async function describeColumns(...columns: (number | null)[][]): Promise<DescriptiveRow[]> {
  const worksheet: Worksheet = { columns: columns.map((values, i) => ({ name: `X${i + 1}`, type: 'numeric', values })) }
  const { script, variables } = descriptiveScript(
    worksheet,
    columns.map((_, i) => i),
  )
  const { value } = await runScript(pyodide, script)
  const result = readDescriptive(value, variables)
  if (!result) throw new Error(`Unexpected result: ${JSON.stringify(value)}`)
  return result.rows
}

/** How many significant digits two numbers share: −log10 of the relative difference (LRE, as NIST scores). */
function digits(actual: number, certified: number): number {
  if (actual === certified) return 16
  return -Math.log10(Math.abs(actual - certified) / Math.abs(certified))
}

/**
 * NIST Statistical Reference Datasets, univariate summary statistics: certified sample mean and
 * standard deviation (n − 1 denominator) for nine datasets of lower, average and higher difficulty.
 * https://www.itl.nist.gov/div898/strd/univ/homepage.html (files in references/nist/).
 */
describe('NIST StRD univariate summary statistics', () => {
  const files = import.meta.glob<string>('./references/nist/*.dat', { query: '?raw', import: 'default', eager: true })
  const datasets = Object.entries(files).map(([file, text]) => {
      const lines = text.split(/\r?\n/)
      const [, first, last] = lines.join('\n').match(/Data\s+: lines\s+(\d+) to\s+(\d+)/)!
      const certified = (label: string) => Number(lines.find((line) => line.includes(label))!.split(':')[1].trim().split(/\s+/)[0])
      return {
        name: file.replace(/^.*\//, '').replace('.dat', ''),
        values: lines.slice(Number(first) - 1, Number(last)).map(Number),
        mean: certified('ybar'),
        sd: certified(' s:'),
      }
    })

  it('has all nine datasets', () => {
    expect(datasets.map((d) => d.name).sort()).toEqual(
      ['Lew', 'Lottery', 'Mavro', 'Michelso', 'NumAcc1', 'NumAcc2', 'NumAcc3', 'NumAcc4', 'PiDigits'].sort(),
    )
    for (const dataset of datasets) expect(dataset.values.every(Number.isFinite)).toBe(true)
  })

  /** The exact mean and standard deviation of the values as stored (binary doubles), by rational arithmetic. */
  async function exact(values: number[]): Promise<{ mean: number; sd: number }> {
    const { value } = await runScript(pyodide, {
      packages: [],
      code: `from decimal import Decimal, getcontext
from fractions import Fraction
getcontext().prec = 40
x = [Fraction(v) for v in ${JSON.stringify(values)}]
mean = sum(x) / len(x)
variance = sum((v - mean) ** 2 for v in x) / (len(x) - 1)
result = {"mean": float(mean), "sd": float((Decimal(variance.numerator) / Decimal(variance.denominator)).sqrt())}`,
    })
    return value as { mean: number; sd: number }
  }

  // The plan asks for 6 digits on the lower- and average-difficulty sets; StatLab gets at least 13. On
  // NumAcc3 and NumAcc4 no binary program can: 1000000.1 and 10000000.1 cannot be stored exactly, and
  // the rounding of each value is already 1e-9 to 1e-8 of their spread of 0.1. There StatLab gives the
  // exact standard deviation of the stored values, to at least 13 digits.
  it.each([
    ['PiDigits', 13],
    ['Lottery', 13],
    ['Lew', 13],
    ['Mavro', 13],
    ['Michelso', 13],
    ['NumAcc1', 13],
    ['NumAcc2', 13],
    ['NumAcc3', 9],
    ['NumAcc4', 8],
  ] as const)(
    '%s: mean and standard deviation to the certified values (standard deviation to at least %i digits)',
    async (name, sdDigits) => {
      const dataset = datasets.find((d) => d.name === name)!
      const [row] = await describeColumns(dataset.values)
      expect(row.stats.N).toBe(dataset.values.length)
      expect(row.stats['N*']).toBe(0)
      expect(digits(row.stats.Mean!, dataset.mean)).toBeGreaterThanOrEqual(13)
      expect(digits(row.stats.StDev!, dataset.sd)).toBeGreaterThanOrEqual(sdDigits)
      const stored = await exact(dataset.values)
      expect(digits(row.stats.Mean!, stored.mean)).toBeGreaterThanOrEqual(13)
      expect(digits(row.stats.StDev!, stored.sd)).toBeGreaterThanOrEqual(13)
      expect(row.stats['SE Mean']).toBeCloseTo(row.stats.StDev! / Math.sqrt(dataset.values.length), 14)
      expect(row.stats.Minimum).toBe(Math.min(...dataset.values))
      expect(row.stats.Maximum).toBe(Math.max(...dataset.values))
    },
  )
})

/**
 * Quartiles and the median sit at rank (n + 1)p of the sorted data, interpolating between
 * neighbours: definition 6 of Hyndman and Fan (1996), the default in the NIST/SEMATECH
 * e-Handbook of Statistical Methods, section 7.2.6.2, and common in engineering statistics software.
 * https://www.itl.nist.gov/div898/handbook/prc/section2/prc262.htm
 */
describe('quartiles', () => {
  // The e-Handbook's example: twelve silicon wafer resistivities (ohm·cm) from a gage study.
  const resistivity = [95.1772, 95.1567, 95.1937, 95.1959, 95.1442, 95.061, 95.1591, 95.1195, 95.1065, 95.0925, 95.199, 95.1682]

  it('use the e-Handbook’s definition, which gives its 90th percentile of 95.1981', async () => {
    const { value } = await runScript(pyodide, {
      packages: ['numpy'],
      code: `import numpy as np\nresult = np.quantile(${JSON.stringify(resistivity)}, 0.9, method="weibull")`,
    })
    expect(value).toBeCloseTo(95.1981, 4)
  })

  it('of the resistivities: ranks 3.25, 6.5 and 9.75', async () => {
    const [row] = await describeColumns(resistivity)
    // Sorted: 95.0610 95.0925 95.1065 95.1195 95.1442 95.1567 95.1591 95.1682 95.1772 95.1937 95.1959 95.1990
    expect(row.stats.Q1).toBeCloseTo(95.1065 + 0.25 * (95.1195 - 95.1065), 12) // 95.10975
    expect(row.stats.Median).toBeCloseTo((95.1567 + 95.1591) / 2, 12) // 95.1579
    expect(row.stats.Q3).toBeCloseTo(95.1772 + 0.75 * (95.1937 - 95.1772), 12) // 95.189575
  })

  it('of 1 to 8: ranks 2.25, 4.5 and 6.75', async () => {
    const [row] = await describeColumns([8, 3, 5, 1, 7, 2, 6, 4])
    expect([row.stats.Q1, row.stats.Median, row.stats.Q3]).toEqual([2.25, 4.5, 6.75])
  })

  it('are the minimum and maximum when the rank falls outside the data', async () => {
    // n = 2: Q1 at rank 0.75 and Q3 at rank 2.25.
    const [row] = await describeColumns([5, 2])
    expect([row.stats.Q1, row.stats.Median, row.stats.Q3]).toEqual([2, 3.5, 5])
  })
})

describe('missing values and small samples', () => {
  it('counts missing values as N*, at the end of a column too', async () => {
    const [row] = await describeColumns([1, 2, null, 4, null])
    expect(row.stats.N).toBe(3)
    expect(row.stats['N*']).toBe(2)
    expect(row.stats.Mean).toBeCloseTo(7 / 3, 14)
    expect(row.stats.Minimum).toBe(1)
    expect(row.stats.Maximum).toBe(4)
  })

  it('has no standard deviation for one value', async () => {
    const [row] = await describeColumns([10.2])
    expect(row.stats).toEqual({
      N: 1,
      'N*': 0,
      Mean: 10.2,
      'SE Mean': null,
      StDev: null,
      Minimum: 10.2,
      Q1: 10.2,
      Median: 10.2,
      Q3: 10.2,
      Maximum: 10.2,
    })
  })

  it('has only counts for a column of missing values', async () => {
    const [row] = await describeColumns([null, null])
    expect(row.stats).toEqual({
      N: 0,
      'N*': 2,
      Mean: null,
      'SE Mean': null,
      StDev: null,
      Minimum: null,
      Q1: null,
      Median: null,
      Q3: null,
      Maximum: null,
    })
  })

  it('describes several columns of different lengths at once', async () => {
    const rows = await describeColumns([1, 2, 3], [10, 20])
    expect(rows.map((row) => [row.name, row.stats.N, row.stats.Mean])).toEqual([
      ['X1', 3, 2],
      ['X2', 2, 15],
    ])
  })

  it('prints the table when the code runs on its own', async () => {
    const worksheet: Worksheet = { columns: [{ name: 'Diameter', type: 'numeric', values: [10.2, 9.8, null, 10] }] }
    const { stdout } = await runScript(pyodide, descriptiveScript(worksheet, [0]).script)
    expect(stdout.split('\n')[0].split(/\s+/)).toEqual(['Variable', 'N', 'N*', 'Mean', 'SE', 'Mean', 'StDev', 'Minimum', 'Q1', 'Median', 'Q3', 'Maximum'])
    expect(stdout.split('\n')[1].split(/\s+/).slice(0, 4)).toEqual(['Diameter', '3', '1', '10'])
  })
})
