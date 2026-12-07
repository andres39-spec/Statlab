// @vitest-environment node
//
// Runs the scripts behind Graph › Scatterplot, Matrix plot and Bubble plot in Pyodide (NumPy, as in
// the browser), against NIST StRD's certified Norris regression and the reference values of
// scripts/references/graphStatistics.py (mpmath).
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import references from './references/graph-statistics.json'
import { bubbleScript, matrixScript, readBubble, readMatrix, readScatter, scatterScript } from './relationGraphs'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const text = (name: string, values: CellValue[]): Column => ({ name, type: 'text', values })
const relative = (actual: number | null | undefined, expected: number) => Math.abs((actual ?? NaN) - expected) / Math.max(1e-300, Math.abs(expected))

describe('scatterplot', () => {
  it('fits NIST’s Norris data to the certified values', async () => {
    const ref = references.regression.norris
    const worksheet: Worksheet = { columns: [numeric('y', ref.y), numeric('x', ref.x)] }
    const { script, meta } = scatterScript(worksheet, { ys: [0], x: 1, group: -1, line: 'linear' }, REGIONAL)
    expect(script.packages).toEqual(['numpy'])
    const result = readScatter((await runScript(pyodide, script)).value, meta)!
    const [pair] = result.pairs
    expect(pair.groups).toHaveLength(1)
    const { fit, x } = pair.groups[0]
    expect(x).toHaveLength(36)
    // NIST asks for at least 6 matching digits; the script keeps 12.
    for (const key of ['intercept', 'slope', 's', 'rsq'] as const) expect(relative(fit[key], ref.certified[key])).toBeLessThan(1e-12)
    expect(relative(fit.r, ref.fit.r)).toBeLessThan(1e-13)
  })

  it('reproduces the feed and roughness line of the scatterplot article', async () => {
    const ref = references.regression.feed
    const worksheet: Worksheet = { columns: [numeric('Feed', ref.x), numeric('Ra', ref.y)] }
    const { script, meta } = scatterScript(worksheet, { ys: [1], x: 0, group: -1, line: 'none' }, REGIONAL)
    const { fit } = readScatter((await runScript(pyodide, script)).value, meta)!.pairs[0].groups[0]
    for (const key of ['r', 'intercept', 'slope', 's', 'rsq'] as const) expect(relative(fit[key], ref.fit[key])).toBeLessThan(1e-12)
  })

  it('fits each group, leaves out rows with a missing value or no group, and plots several Y against one X', async () => {
    const worksheet: Worksheet = {
      columns: [numeric('X', [1, 2, 3, 4, 1, 2, 3, null, 5]), numeric('Y', [2, 4, 6, 8, 1, 1, 1, 3, 7]), numeric('Z', [1, 2, 3, 4, 5, 6, 7, 8, 9]), text('Shift', ['A', 'A', 'A', 'A', 'B', 'B', 'B', 'B', null])],
    }
    const { script, meta } = scatterScript(worksheet, { ys: [1, 2], x: 0, group: 3, line: 'linear' }, REGIONAL)
    const result = readScatter((await runScript(pyodide, script)).value, meta)!
    expect(result.groupName).toBe('Shift')
    const [y, z] = result.pairs
    expect([y.y.name, y.x.name, y.missing, z.missing]).toEqual(['Y', 'X', 2, 2])
    expect(y.groups.map((g) => [g.group, g.x, g.y])).toEqual([
      ['A', [1, 2, 3, 4], [2, 4, 6, 8]],
      ['B', [1, 2, 3], [1, 1, 1]],
    ])
    expect(y.groups[0].fit).toEqual({ r: 1, intercept: 0, slope: 2, s: 0, rsq: 1 })
    // A flat line: slope 0, but no correlation or R² for a Y that never changes.
    expect(y.groups[1].fit).toEqual({ r: null, intercept: 1, slope: 0, s: 0, rsq: null })
  })
})

describe('matrix plot', () => {
  it('gives the correlations of the molding records (the matrix plot article)', async () => {
    const ref = references.correlation.molding
    const names = Object.keys(ref.columns) as (keyof typeof ref.columns)[]
    const worksheet: Worksheet = { columns: names.map((name) => numeric(name, ref.columns[name])) }
    const { script, meta } = matrixScript(worksheet, { columns: [0, 1, 2, 3], group: -1, layout: 'lower', line: false }, REGIONAL)
    const result = readMatrix((await runScript(pyodide, script)).value, meta)!
    expect(result.fits).toBeNull()
    for (let i = 0; i < 4; i++) {
      for (let j = 0; j < 4; j++) {
        expect(result.n[i][j]).toBe(10)
        expect(relative(result.r[i][j], ref.r[i][j])).toBeLessThan(1e-12)
      }
    }
  })

  it('pairs values row by row, skipping missing ones pair by pair, and fits each group in each panel', async () => {
    const worksheet: Worksheet = {
      columns: [numeric('A', [1, 2, 3, 4, 5, 6]), numeric('B', [2, 4, 6, null, 10, 13]), numeric('C', [3, 1, 2, 5, 4, null]), numeric('G', [1, 1, 1, 2, 2, 2])],
    }
    const { script, meta } = matrixScript(worksheet, { columns: [0, 1, 2], group: 3, layout: 'full', line: true }, REGIONAL)
    const result = readMatrix((await runScript(pyodide, script)).value, meta)!
    expect(result.groupNames).toEqual(['1', '2'])
    expect(result.groups).toEqual([0, 0, 0, 1, 1, 1])
    expect(result.n).toEqual([
      [6, 5, 5],
      [5, 5, 4],
      [5, 4, 5],
    ])
    // B on A in group 1: B = 2A exactly.
    expect(result.fits![1][0]![0]).toEqual({ r: 1, intercept: 0, slope: 2, s: 0, rsq: 1 })
    expect(result.fits![0][0]).toBeNull()
    expect(result.variables[1].values).toEqual([2, 4, 6, null, 10, 13])
  })
})

describe('bubble plot', () => {
  it('keeps bubbles with a size of 0 or more, and gives the correlation of the presses’ age and downtime', async () => {
    const ref = references.correlation.presses
    const worksheet: Worksheet = {
      columns: [
        numeric('Age', [...ref.columns.Age, 9, null]),
        numeric('Downtime', [...ref.columns.Downtime, 7, 3]),
        numeric('Output', [...ref.columns.Output, -5, 10]),
        text('Press', ['P1', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9']),
      ],
    }
    const { script, meta } = bubbleScript(worksheet, { y: 1, x: 0, size: 2, group: -1, label: 3 }, REGIONAL)
    const result = readBubble((await runScript(pyodide, script)).value, meta)!
    expect(result.points).toHaveLength(7)
    expect([result.missing, result.negative]).toEqual([1, 1])
    expect(relative(result.r, ref.r)).toBeLessThan(1e-12)
    expect(result.points[6]).toEqual({ x: 21, y: 16.9, size: 140, group: null, label: 'P7' })
    expect([result.size.minimum, result.size.maximum, result.labelName]).toEqual([60, 210, 'Press'])
  })
})
