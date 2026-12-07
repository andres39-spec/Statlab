// @vitest-environment node
//
// Graph › Probability plot in Rust against its Python (see "Validation plan" in CLAUDE.md): the same
// run, from the same worksheet, through both engines, on the reference datasets with every
// distribution and several confidence levels, on seeded random worksheets, and on edge cases,
// agreeing to 12 significant digits, or both refusing the data.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences, type Difference } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import type { PlotDistribution } from './distributionResult'
import type { ProbabilityPlotSettings } from './probabilityPlot'
import references from './references/probability-plot.json'

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats, scipy.optimize')
}, 180_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const DISTRIBUTIONS: PlotDistribution[] = ['normal', 'lognormal', 'exponential', 'weibull']

/**
 * The normal fit's percentiles and their limits, m + s·z_p ∓ z·se, agree within 1e-12 of the terms
 * they add rather than of what is left: where those cancel (a mean near −s·z_p, or a lower limit near
 * 0), a last-bit difference between SciPy's `norm.ppf` and Python's `NormalDist().inv_cdf` (within a
 * few ulps of each other, statlab-core's scipy.rs) leaves the two a few ulps of m and s apart, as
 * large a share of the result as you like. |z_p| <= 4.5 and z·se <= 3.3·s·√(5.6) below 8s, so the
 * terms are below |m| + 10s. The lognormal and Weibull fits take exp of the same sums, which turns
 * an error of a few ulps of their log-scale terms into the same relative error, inside 12 digits.
 */
function cancelled(found: Difference[], python: unknown): Difference[] {
  return found.filter(({ path, python: a, rust: b }) => {
    const match = /^result\.(.+)\.(line\.(fit|lower|upper)\[\d+\]|percentiles\[\d+\]\[[123]\])$/.exec(path)
    const column = match && (python as Record<string, { params: number[] }>)[match[1]]
    if (!column || column.params.length !== 2 || typeof a !== 'number' || typeof b !== 'number') return true
    const [m, sd] = column.params
    return !(Math.abs(a - b) <= 1e-12 * (Math.abs(m) + 10 * sd))
  })
}

/** Both engines on the same run: what they disagree on, or whether both refused it. */
async function compare(worksheet: Worksheet, settings: ProbabilityPlotSettings): Promise<Difference[] | 'both refused'> {
  const { script, rust } = COMMANDS['graph.probability'].build(worksheet, settings, { decimal: '.', dateOrder: 'mdy' })
  expect(rust).toBeDefined()
  const python = await runScript(pyodide, script).then(
    (outcome) => ({ value: outcome.value }),
    (error: unknown) => ({ error }),
  )
  let fromRust: { value: unknown } | { error: unknown }
  try {
    fromRust = { value: runRust(rust!).value }
  } catch (error) {
    fromRust = { error }
  }
  if ('error' in python && 'error' in fromRust) return 'both refused'
  if ('error' in python) return [{ path: 'error', python: String(python.error).split('\n').slice(-2).join(' '), rust: 'a result' }]
  if ('error' in fromRust) return [{ path: 'error', python: 'a result', rust: String(fromRust.error) }]
  const found = differences(python.value, fromRust.value)
  return settings.distribution === 'normal' ? cancelled(found, python.value) : found
}

describe('Probability plot: Rust against Python', () => {
  it('agrees on the reference datasets, with every distribution and level', async () => {
    const seen = new Set<string>()
    for (const ref of references.cases) {
      if (seen.has(ref.name)) continue
      seen.add(ref.name)
      const worksheet = { columns: [numeric(ref.name, ref.data)] }
      for (const distribution of DISTRIBUTIONS) {
        for (const level of [95, 90, 99.9, null]) expect(await compare(worksheet, { columns: [0], distribution, level }), `${ref.name}, ${distribution}, ${level}`).toEqual([])
      }
    }
  }, 120_000)

  it('agrees on 100 seeded random worksheets, with every distribution', async () => {
    const random = createRandom(Number(process.env.SEED ?? 20261210))
    const pick = <T>(items: readonly T[]): T => items[Math.floor(random.next() * items.length)]
    let refused = 0
    for (let k = 0; k < 100; k++) {
      const count = 1 + Math.floor(random.next() * 3)
      const columns: Column[] = []
      for (let j = 0; j < count; j++) {
        const kind = random.next()
        let values: CellValue[]
        if (kind < 0.4) values = randomValues(random)
        else {
          // Positive data: Weibull with shapes from 0.3 to 20 and scales from 1e-6 to 1e6, now and then rounded.
          const n = pick([2, 3, 5, 10, 23, 60, 200])
          const shape = 0.3 * 66 ** random.next()
          const scale = 10 ** (12 * random.next() - 6)
          const round = random.next() < 0.3
          values = Array.from({ length: n }, () => {
            if (random.next() < 0.05) return null
            const x = scale * (-Math.log(1 - random.next())) ** (1 / shape)
            return round ? Number(x.toPrecision(3)) : x
          })
        }
        columns.push(numeric(pick(['Life', 'Strength', 'Life', '']) || `C${j + 1}`, values))
      }
      const settings: ProbabilityPlotSettings = { columns: columns.map((_, j) => j), distribution: DISTRIBUTIONS[k % 4], level: pick([95, 90, 99, null]) }
      const found = await compare({ columns }, settings)
      if (found === 'both refused') refused++
      else expect(found, `case ${k}: ${settings.distribution}`).toEqual([])
    }
    // Columns with too few values, or values not above 0, get a problem, not an error.
    expect(refused).toBe(0)
  }, 120_000)

  it('agrees on the edges: two values, ties, a value far out, huge and tiny scales', async () => {
    const edges: [string, CellValue[]][] = [
      ['two', [1, 2]],
      ['three', [1, 2, 2]],
      ['ties', [5, 5, 5, 5, 6]],
      ['outlier', [1, 1.1, 0.9, 1.05, 0.95, 1e6]],
      ['tiny', [1e-300, 2e-300, 5e-300, 3e-300]],
      ['huge', [1e300, 2e300, 5e300, 3e300]],
      ['empty', []],
      ['missing', [null, null, 3]],
      ['zero', [0, 1, 2, 3]],
      ['negative', [-1, -2, -3, 4]],
    ]
    for (const [name, values] of edges) {
      for (const distribution of DISTRIBUTIONS) {
        const found = await compare({ columns: [numeric('X', values)] }, { columns: [0], distribution, level: 95 })
        expect(found, `${name}, ${distribution}`).toEqual([])
      }
    }
  }, 120_000)

  it('keeps, as a Python dict does, the last data of a repeated name at the first one’s place', async () => {
    const columns = [numeric('A', [1, 2, 3]), numeric('B', [4, 5, 9]), numeric('A', [5, 7, 6, 8])]
    expect(await compare({ columns }, { columns: [0, 1, 2], distribution: 'weibull', level: 95 })).toEqual([])
  }, 120_000)
})
