// @vitest-environment node
//
// Runs the scripts behind Graph › Histogram, Boxplot, Individual value plot and Time series plot in
// Pyodide (NumPy, as in the browser), against reference values from scripts/references/normality.py
// (mpmath) and values worked by hand.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { groupedScript, histogramScript, readGrouped, readHistogram, readTimeSeries, timeSeriesScript } from './graphs'
import type { GroupRow } from './graphsResult'
import references from './references/normality.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const relative = (actual: number | null, expected: number) => Math.abs((actual ?? NaN) - expected) / Math.max(1e-300, Math.abs(expected))

type Case = (typeof references.cases)[keyof typeof references.cases]
const cases = Object.entries(references.cases) as [string, Case][]

describe('histogram', () => {
  it.each(cases)('%s: counts, mean, standard deviation and skewness', async (_, ref) => {
    const worksheet: Worksheet = { columns: [numeric('X', ref.values)] }
    const { script, meta } = histogramScript(worksheet, [0], true)
    expect(script.packages).toEqual(['numpy'])
    const result = readHistogram((await runScript(pyodide, script)).value, meta)!
    const [row] = result.rows
    expect(row.n).toBe(ref.n)
    expect(relative(row.mean, ref.mean)).toBeLessThan(1e-12)
    expect(relative(row.stdev, ref.stdev)).toBeLessThan(1e-11)
    expect(relative(row.skewness, ref.skewness)).toBeLessThan(1e-9)
    expect(row.bins.counts.reduce((a, b) => a + b, 0)).toBe(ref.n)
  })

  it('keeps at least 5 bars when rounding the width up would leave fewer', async () => {
    // 24 values from 19.97 to 20.12: √24 asks for 5 bars, 0.15 / 5 = 0.03 rounds up to 0.05 (4 bars),
    // so the width drops to the next round number, 0.02: bars centred on 19.96 to 20.12, 9 of them.
    const values = [20.01, 20.03, 19.99, 20, 20.02, 20.04, 19.98, 20.01, 20, 20.05, 20.02, 19.99, 20.03, 20.01, 20, 20.12, 19.97, 20.02, 20.01, 20, 20.03, 20.02, 20.01, 19.98]
    const { script, meta } = histogramScript({ columns: [numeric('Bore', values)] }, [0], false)
    const [row] = readHistogram((await runScript(pyodide, script)).value, meta)!.rows
    expect(row.bins.edges).toEqual([19.95, 19.97, 19.99, 20.01, 20.03, 20.05, 20.07, 20.09, 20.11, 20.13])
    expect(row.bins.counts.reduce((a, b) => a + b, 0)).toBe(24)
  })

  it('never makes bars narrower than the data’s resolution to reach 5', async () => {
    // Whole numbers 1 to 3: three bars of width 1, not six of width 0.5.
    const { script, meta } = histogramScript({ columns: [numeric('X', [1, 2, 2, 3, 3, 3])] }, [0], false)
    const [row] = readHistogram((await runScript(pyodide, script)).value, meta)!.rows
    expect(row.bins.edges).toEqual([0.5, 1.5, 2.5, 3.5])
  })

  it('counts missing values and handles empty and constant columns', async () => {
    const worksheet: Worksheet = { columns: [numeric('A', [1, null, 2, 3, null]), numeric('B', [null]), numeric('C', [4, 4, 4])] }
    const { script, meta } = histogramScript(worksheet, [0, 1, 2], false)
    const [a, b, c] = readHistogram((await runScript(pyodide, script)).value, meta)!.rows
    expect([a.n, a.missing]).toEqual([3, 2])
    expect(b).toMatchObject({ n: 0, missing: 1, mean: null, bins: { edges: [], counts: [] } })
    expect(c).toMatchObject({ n: 3, stdev: 0, skewness: null })
    expect(c.bins.counts).toEqual([3])
  })
})

describe('boxplot and individual value plot', () => {
  const run = async (worksheet: Worksheet, columns: number[], group = -1, kind: 'boxplot' | 'individual-value' = 'boxplot') => {
    const { script, meta } = groupedScript(kind, worksheet, columns, group, false, REGIONAL)
    const result = readGrouped((await runScript(pyodide, script)).value, meta)
    if (!result) throw new Error('Unexpected result')
    return result.rows
  }

  it.each(cases)('%s: quartiles as Descriptive statistics computes them', async (_, ref) => {
    const [row] = await run({ columns: [numeric('X', ref.values)] }, [0])
    expect([row.q1, row.median, row.q3]).toEqual(ref.quartiles)
    expect(row.n).toBe(ref.n)
    expect(relative(row.mean, ref.mean)).toBeLessThan(1e-12)
  })

  it('stops the whiskers at the last values within 1.5 IQR and marks the rest as outliers, worked by hand', async () => {
    // Sorted: 2 10 11 12 12 13 13 13 14 14 15 30. Q1 at rank 3.25 (11 + 0.25 × 1 = 11.25), median at
    // rank 6.5 (13), Q3 at rank 9.75 (14); IQR 2.75, so the fences are 7.125 and 18.125.
    const [row] = await run({ columns: [numeric('X', [13, 30, 10, 12, 14, 11, 13, 15, 12, 14, 13, 2])] }, [0])
    expect(row).toMatchObject({ n: 12, q1: 11.25, median: 13, q3: 14 })
    expect(row.outliers).toEqual([2, 30])
    expect([row.low, row.high]).toEqual([10, 15])
  })

  it('splits each variable by the groups, in order, leaving out rows without a group', async () => {
    const worksheet: Worksheet = {
      columns: [numeric('Bore', [1, 2, 3, 4, 5, 6, 7, null]), { name: 'Machine', type: 'text', values: ['B', 'A', 'B', 'A', null, 'B', 'A', 'B'] }],
    }
    const rows = await run(worksheet, [0], 1)
    expect(rows.map((row) => [row.group, row.n, row.missing, row.mean])).toEqual([
      ['A', 3, 0, (2 + 4 + 7) / 3],
      ['B', 3, 1, (1 + 3 + 6) / 3],
    ])
  })

  it('returns every value, sorted, for the individual value plot', async () => {
    const [row] = await run({ columns: [numeric('X', [3, 1, null, 2, 1])] }, [0], -1, 'individual-value')
    expect(row.values).toEqual([1, 1, 2, 3])
    expect([row.n, row.missing, row.minimum, row.maximum]).toEqual([4, 1, 1, 3])
  })

  it('handles a group with no values', async () => {
    const worksheet: Worksheet = { columns: [numeric('Y', [null, 5, 6]), numeric('G', [1, 2, 2])] }
    const rows: GroupRow[] = await run(worksheet, [0], 1)
    expect(rows[0]).toMatchObject({ group: '1', n: 0, missing: 1, median: null, outliers: [] })
    expect(rows[1]).toMatchObject({ group: '2', n: 2, median: 5.5 })
  })
})

describe('time series plot', () => {
  it('keeps the values in worksheet order, with gaps, and summarizes each series', async () => {
    const worksheet: Worksheet = { columns: [numeric('Temp', [20.5, 21, null, 19.5, 22]), numeric('Load', [5, 6])] }
    const { script, meta } = timeSeriesScript(worksheet, [0, 1], -1, true, REGIONAL)
    const result = readTimeSeries((await runScript(pyodide, script)).value, meta)!
    const [temp, load] = result.rows
    expect(temp.values).toEqual([20.5, 21, null, 19.5, 22])
    expect(temp).toMatchObject({ n: 4, missing: 1, mean: 20.75, minimum: 19.5, maximum: 22 })
    expect(relative(temp.stdev, Math.sqrt(((20.5 - 20.75) ** 2 + 0.25 ** 2 + 1.25 ** 2 + 1.25 ** 2) / 3))).toBeLessThan(1e-12)
    expect(load.values).toEqual([5, 6])
    expect(result.stamps).toBeNull()
  })
})
