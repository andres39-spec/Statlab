// @vitest-environment node
//
// Runs the script behind Graph › Probability plot in Pyodide (NumPy and SciPy, as in the browser),
// against scripts/references/probabilityPlot.py: SciPy's own fits, Lieblein and Zelen's ball
// bearings with Lawless's published Weibull fit, and the tensile tests of the Learn article.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import type { PlotDistribution } from './distributionResult'
import { probabilityPlotScript, readProbabilityPlot } from './probabilityPlot'
import references from './references/probability-plot.json'

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats')
}, 180_000)

/** Within a relative tolerance of the reference. */
function near(actual: number | null | undefined, expected: number, tolerance: number, what: string) {
  expect(Math.abs((actual ?? NaN) - expected), `${what}: ${actual} vs ${expected}`).toBeLessThanOrEqual(tolerance * Math.max(1, Math.abs(expected)))
}

interface ReferenceCase {
  name: string
  data: (number | null)[]
  distribution: PlotDistribution
  N: number
  'N*': number
  sorted: number[]
  percent: number[]
  params: number[]
  ad: number
  p: number | null
  percentiles: [number, number, number, number][]
}

async function plot(data: CellValue[], distribution: PlotDistribution, name = 'Data', level: number | null = 95) {
  const { script, meta } = probabilityPlotScript({ columns: [{ name, type: 'numeric', values: data }] }, { columns: [0], distribution, level })
  const result = readProbabilityPlot((await runScript(pyodide, script)).value, meta)
  expect(result).not.toBeNull()
  return result!.columns[0]
}

describe('probability plot against the references', () => {
  it.each((references.cases as unknown as ReferenceCase[]).map((c) => [`${c.name}, ${c.distribution}`, c] as const))('%s', async (_, reference) => {
    const column = await plot(reference.data, reference.distribution, reference.name)
    expect(column.n).toBe(reference.N)
    expect(column.missing).toBe(reference['N*'])
    expect(column.problem).toBeNull()
    column.sorted.forEach((value, i) => expect(value).toBe(reference.sorted[i]))
    column.percent.forEach((value, i) => near(value, reference.percent[i], 1e-12, `percent ${i}`))
    // The Weibull shape is found by root finding, to about 1e-14.
    const tolerance = reference.distribution === 'weibull' ? 1e-10 : 1e-12
    reference.params.forEach((value, i) => near(column.params[i], value, tolerance, `parameter ${i}`))
    near(column.ad, reference.ad, tolerance, 'AD')
    if (reference.p === null) expect(column.p).toBeNull()
    else near(column.p?.value, reference.p, 1e-9, 'p')
    for (const [percent, value, lower, upper] of reference.percentiles) {
      const row = column.percentiles.find((entry) => entry.percent === percent)!
      near(row.value, value, tolerance, `${percent}th percentile`)
      near(row.lower, lower, tolerance, `${percent}th percentile, lower limit`)
      near(row.upper, upper, tolerance, `${percent}th percentile, upper limit`)
    }
  })

  it('reproduces the published fits', async () => {
    // Lawless (2003), section 5.2: u = 4.405, b = 0.476 for the ball bearings.
    const bearings = (references.cases as unknown as ReferenceCase[]).find((c) => c.name === 'Bearings')!.data
    const weibull = await plot(bearings, 'weibull')
    expect(Math.log(weibull.params[1])).toBeCloseTo(4.405, 3)
    expect(1 / weibull.params[0]).toBeCloseTo(0.476, 3)
    // The Learn article's tensile tests: mean 410.8, standard deviation 7.51, 1st percentile 393.4 MPa.
    const tensile = await plot([406, 414, 400, 417, 420, 409, 415, 414, 409, 406, 398, 422], 'normal')
    expect(tensile.params[0]).toBeCloseTo(410.8, 1)
    expect(tensile.params[1]).toBeCloseTo(7.51, 2)
    expect(tensile.percentiles[0].value).toBeCloseTo(393.4, 1)
  })
})

describe('probability plot edges', () => {
  it('refuses values that are not above 0 for the distributions that need them', async () => {
    const column = await plot([3, 0, 5, 7], 'weibull')
    expect(column.problem).toBe('nonpositive')
    expect(column.line).toBeNull()
    expect(column.sorted).toEqual([0, 3, 5, 7])
  })

  it('needs two different values to fit', async () => {
    expect((await plot([4, 4, 4], 'normal')).problem).toBe('few')
    expect((await plot([4, null], 'exponential')).problem).toBe('few')
  })

  it('narrows the interval at a lower confidence level', async () => {
    const data = [12.5, 3.1, 41.0, 7.7, 22.4, 1.9, 15.2, 30.8, 5.5, 9.0]
    const wide = (await plot(data, 'lognormal', 'Stops', 99)).percentiles[0]
    const narrow = (await plot(data, 'lognormal', 'Stops', 90)).percentiles[0]
    expect(narrow.value).toBe(wide.value)
    expect(narrow.lower!).toBeGreaterThan(wide.lower!)
    expect(narrow.upper!).toBeLessThan(wide.upper!)
  })
})
