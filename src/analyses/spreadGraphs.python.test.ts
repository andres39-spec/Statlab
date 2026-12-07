// @vitest-environment node
//
// Runs the scripts behind Graph › Dotplot and Graph › Interval plot in Pyodide (NumPy and SciPy, as
// in the browser), against NIST StRD's certified one-way ANOVA results, Montgomery's etch-rate
// interval and the reference values of scripts/references/graphStatistics.py (mpmath).
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import references from './references/graph-statistics.json'
import { dotplotScript, intervalScript, readDotplot, readInterval, type IntervalSettings } from './spreadGraphs'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const text = (name: string, values: CellValue[]): Column => ({ name, type: 'text', values })
const relative = (actual: number | null | undefined, expected: number) => Math.abs((actual ?? NaN) - expected) / Math.max(1e-300, Math.abs(expected))

/** A column of values with a column of group labels, from groups written as { label: values }. */
function stacked(groups: Record<string, readonly number[]>, valueName = 'Y', groupName = 'Group'): Worksheet {
  const labels = Object.entries(groups).flatMap(([label, values]) => values.map(() => label))
  return { columns: [numeric(valueName, Object.values(groups).flat()), text(groupName, labels)] }
}

async function intervals(worksheet: Worksheet, settings: IntervalSettings, group = 1) {
  const { script, meta } = intervalScript(worksheet, [0], group, settings, REGIONAL)
  expect(script.packages).toEqual(['numpy', 'scipy'])
  return readInterval((await runScript(pyodide, script)).value, meta)!
}

const CI95: IntervalSettings = { bars: 'ci', level: 95, pooled: false, showData: false }

describe('interval plot', () => {
  const files = import.meta.glob<string>('./references/nist/anova/*.dat', { query: '?raw', import: 'default', eager: true })
  const nist = Object.entries(files).map(([file, raw]) => {
    const lines = raw.split(/\r?\n/)
    const certified = Number(lines.find((line) => /^\s*Standard Deviation/.test(line))!.trim().split(/\s+/).at(-1))
    const start = lines.findIndex((line) => line.startsWith('Data:  Instrument'))
    const groups: Record<string, string[]> = {}
    for (const line of lines.slice(start + 1)) {
      const parts = line.trim().split(/\s+/)
      if (parts.length === 2) (groups[parts[0]] ??= []).push(parts[1])
    }
    return { name: file.replace(/^.*\//, '').replace('.dat', ''), certified, groups }
  })

  it.each(nist)('$name: the pooled standard deviation is NIST’s certified residual standard deviation', async ({ name, certified, groups }) => {
    const worksheet: Worksheet = {
      columns: [numeric('Y', Object.values(groups).flat().map(Number)), numeric('Instrument', Object.entries(groups).flatMap(([label, values]) => values.map(() => Number(label))))],
    }
    const result = await intervals(worksheet, { ...CI95, pooled: true })
    // At least 9 matching digits on the average-difficulty set, 12 on the lower one.
    expect(relative(result.pooled![0].stdev, certified)).toBeLessThan(name === 'AtmWtAg' ? 1e-9 : 1e-12)
    const ref = references.interval[name as 'SiRstv' | 'AtmWtAg']
    expect(result.pooled![0].df).toBe(ref.pooled.df)
    for (const row of result.rows) {
      const expected = ref.pooled.groups[row.group as keyof typeof ref.pooled.groups]
      expect(relative(row.lower, expected.lower)).toBeLessThan(1e-12)
      expect(relative(row.upper, expected.upper)).toBeLessThan(1e-12)
      expect(row.df).toBe(ref.pooled.df)
    }
  })

  it('reproduces Montgomery’s 95% interval for the etch rate at 220 W (689.68 to 724.32)', async () => {
    const etch = references.interval.etch.groups
    const result = await intervals(stacked(etch, 'Etch rate', 'Power'), { ...CI95, pooled: true })
    const row = result.rows.find((r) => r.group === '220')!
    expect(row.lower!.toFixed(2)).toBe('689.68')
    expect(row.upper!.toFixed(2)).toBe('724.32')
    expect((result.pooled![0].stdev! ** 2).toFixed(2)).toBe('333.70')
    expect(result.pooled![0].df).toBe(16)
  })

  it('gives each group its own t interval and standard error bars (the furnace example)', async () => {
    const ref = references.interval.hardness
    const worksheet = stacked(ref.groups, 'Hardness', 'Furnace')
    const ci = await intervals(worksheet, CI95)
    const se = await intervals(worksheet, { ...CI95, bars: 'se' })
    const ci90 = await intervals(worksheet, { ...CI95, level: 90 })
    expect(ci.pooled).toBeNull()
    expect(se.level).toBeNull()
    for (const [i, row] of ci.rows.entries()) {
      const expected = ref.individual[row.group as keyof typeof ref.individual]
      expect(row.n).toBe(6)
      expect(row.df).toBe(5)
      for (const key of ['mean', 'stdev', 'se', 'lower', 'upper'] as const) expect(relative(row[key], expected[key])).toBeLessThan(1e-12)
      expect(relative(se.rows[i].lower, expected.seLower)).toBeLessThan(1e-12)
      expect(relative(se.rows[i].upper, expected.seUpper)).toBeLessThan(1e-12)
      const expected90 = references.interval.hardness90.individual[row.group as keyof typeof ref.individual]
      expect(relative(ci90.rows[i].lower, expected90.lower)).toBeLessThan(1e-12)
    }
    expect(ci.rows.map((row) => row.group)).toEqual(['F1', 'F2', 'F3', 'F4'])
  })

  it('pools by variable, keeps a single value’s interval with a pooled σ, and returns the data when asked', async () => {
    const worksheet: Worksheet = { columns: [numeric('A', [5, 7, 9, 6, null]), numeric('B', [1, 2, 3, 3, null]), text('G', ['x', 'x', 'x', 'y', 'y'])] }
    const own = readInterval(
      (await runScript(pyodide, intervalScript(worksheet, [0, 1], 2, { ...CI95, showData: true }, REGIONAL).script)).value,
      intervalScript(worksheet, [0, 1], 2, { ...CI95, showData: true }, REGIONAL).meta,
    )!
    expect(own.rows.map((row) => [row.variable, row.group, row.n, row.missing])).toEqual([
      ['A', 'x', 3, 0],
      ['A', 'y', 1, 1],
      ['B', 'x', 3, 0],
      ['B', 'y', 1, 1],
    ])
    expect(own.rows[1].lower).toBeNull()
    expect(own.rows[0].values).toEqual([5, 7, 9])
    const { script, meta } = intervalScript(worksheet, [0, 1], 2, { ...CI95, pooled: true }, REGIONAL)
    const pooled = readInterval((await runScript(pyodide, script)).value, meta)!
    // A: groups x (5, 7, 9; s² = 4) and y (6 alone): s_p = 2 on 2 degrees of freedom.
    expect(pooled.pooled).toEqual([
      { variable: 'A', stdev: 2, df: 2 },
      { variable: 'B', stdev: 1, df: 2 },
    ])
    // t(0.975, 2) = (2p − 1)/√(2p(1 − p)) with p = 0.975, exactly for 2 degrees of freedom.
    const t = 0.95 / Math.sqrt(2 * 0.975 * 0.025)
    expect(relative(pooled.rows[1].lower, 6 - t * 2)).toBeLessThan(1e-12)
    expect(pooled.rows[1].values).toBeUndefined()
  })
})

describe('dotplot', () => {
  it('stacks the cycle times one column per second (the dotplot article)', async () => {
    const ref = references.dotplot.cycle
    const { script, meta } = dotplotScript({ columns: [numeric('Cycle time', ref.values)] }, [0], -1, REGIONAL)
    expect(script.packages).toEqual(['numpy'])
    const result = readDotplot((await runScript(pyodide, script)).value, meta)!
    expect(result.width).toBe(1)
    const [row] = result.rows
    expect(row.centers).toEqual(ref.centers)
    expect(row.counts).toEqual(ref.counts)
    expect(relative(row.mean, ref.mean)).toBeLessThan(1e-13)
    expect(relative(row.stdev, ref.stdev)).toBeLessThan(1e-13)
    expect([row.minimum, row.median, row.maximum]).toEqual([43, 45, 58])
  })

  it('widens the intervals to a round width when the range spans more than 60 steps of the data', async () => {
    const ref = references.dotplot.wide
    const { script, meta } = dotplotScript({ columns: [numeric('Gap', ref.values)] }, [0], -1, REGIONAL)
    const result = readDotplot((await runScript(pyodide, script)).value, meta)!
    expect(result.width).toBe(ref.width)
    expect(result.rows[0].centers).toEqual(ref.centers)
    expect(result.rows[0].counts).toEqual(ref.counts)
  })

  it('shares one width among rows split by group, and counts missing values', async () => {
    const worksheet: Worksheet = { columns: [numeric('X', [1.5, 2, 2, 3.5, null, 9]), numeric('Line', [1, 1, 2, 2, 2, null])] }
    const { script, meta } = dotplotScript(worksheet, [0], 1, REGIONAL)
    const result = readDotplot((await runScript(pyodide, script)).value, meta)!
    expect(result.groupName).toBe('Line')
    expect(result.width).toBe(0.1)
    expect(result.rows.map((row) => [row.group, row.n, row.missing, row.centers, row.counts])).toEqual([
      ['1', 2, 0, [1.5, 2], [1, 1]],
      ['2', 2, 1, [2, 3.5], [1, 1]],
    ])
  })
})
