// @vitest-environment node
//
// Runs the script behind Graph › Distribution plot in Pyodide (NumPy and SciPy, as in the browser).
// Its densities, probabilities and shaded areas must agree with StatLab's own distribution functions
// (src/data/distributions.ts, checked to 12 digits against mpmath), so SciPy's parameters are known
// to mean what the dialog says; and the textbook areas (±1.96, t and binomial tables) come out.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { DISTRIBUTION_IDS, DISTRIBUTIONS, type DistributionId } from '../data/distributionCatalog'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { distributionPlotScript, readDistributionPlot, validPlot } from './distributionPlot'
import type { DistributionPlotSettings, ShadeSettings } from './distributionResult'

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats')
}, 180_000)

async function run(settings: DistributionPlotSettings) {
  expect(validPlot(settings)).toBe(true)
  const { script, meta } = distributionPlotScript(settings)
  const result = readDistributionPlot((await runScript(pyodide, script)).value, meta)
  expect(result).not.toBeNull()
  return result!
}

const close = (actual: number | null | undefined, expected: number, digits: number) =>
  expect(Math.abs((actual ?? NaN) - expected)).toBeLessThanOrEqual(10 ** -digits * Math.max(1, Math.abs(expected)))

const CASES: [DistributionId, number[], number, number | null][] = [
  // Distribution, parameters, mean and standard deviation (null where infinite).
  ['normal', [10, 0.2], 10, 0.2],
  ['lognormal', [1, 0.5, 2], 2 + Math.exp(1.125), Math.sqrt((Math.exp(0.25) - 1) * Math.exp(2.25))],
  ['exponential', [3, 1], 4, 3],
  ['weibull', [2, 100, 0], 100 * 0.886226925452758, 100 * Math.sqrt(1 - 0.785398163397448)],
  ['gamma', [3, 2, 0], 6, Math.sqrt(12)],
  ['beta', [2, 5], 2 / 7, Math.sqrt(10 / (49 * 8))],
  ['uniform', [2, 6], 4, 4 / Math.sqrt(12)],
  ['t', [2], 0, null],
  ['chisquare', [4], 4, Math.sqrt(8)],
  ['f', [5, 10], 10 / 8, Math.sqrt((2 * 100 * 13) / (5 * 64 * 6))],
  ['binomial', [10, 0.3], 3, Math.sqrt(2.1)],
  ['poisson', [4], 4, 2],
  ['integer', [1, 6], 3.5, Math.sqrt(35 / 12)],
]

describe('distribution plot curves', () => {
  it('cover every distribution', () => {
    expect(new Set(CASES.map(([id]) => id))).toEqual(new Set(DISTRIBUTION_IDS))
  })

  it.each(CASES)('%s %j agrees with StatLab’s own functions', async (id, values, mean, sd) => {
    const { curves } = await run({ distributions: [{ id, values }], shade: null })
    const [curve] = curves
    const spec = DISTRIBUTIONS[id]
    expect(curve.discrete).toBe(spec.discrete)
    if (spec.discrete) expect(curve.x.every(Number.isInteger)).toBe(true)
    curve.x.forEach((x, i) => {
      const expected = spec.pdf(x, values)
      if (expected === null) expect(curve.y[i]).toBeNull()
      else close(curve.y[i], expected, 9)
    })
    // The plotted range holds all but about 0.01% at each end (for counts, the first one plotted included).
    expect(spec.cdf(curve.x[0] - (spec.discrete ? 1 : 0), values)!).toBeLessThan(0.001)
    expect(spec.cdf(curve.x.at(-1)!, values)!).toBeGreaterThan(0.999)
    close(curve.mean, mean, 12)
    if (sd === null) expect(curve.sd).toBeNull()
    else close(curve.sd, sd, 12)
  })

  it('gives the standard deviation of a wide integer range, past 32-bit squares', async () => {
    // Pyodide's NumPy holds ends that fit in 32 bits as int32, and squared 50,001 to a negative
    // variance; the script passes them as int64.
    for (const high of [50_000, 2 ** 31 - 2]) {
      const { curves } = await run({ distributions: [{ id: 'integer', values: [0, high] }], shade: null })
      close(curves[0].mean, high / 2, 12)
      close(curves[0].sd, Math.sqrt(((high + 1) ** 2 - 1) / 12), 12)
    }
  })

  it('overlays several distributions on their own grids', async () => {
    const { curves } = await run({
      distributions: [
        { id: 'poisson', values: [4] },
        { id: 'normal', values: [4, 2] },
      ],
      shade: null,
    })
    expect(curves[0].x.every(Number.isInteger)).toBe(true)
    expect(curves[1].x.length).toBeGreaterThan(400)
    expect(curves[0].x[0]).toBeLessThanOrEqual(0)
  })
})

describe('distribution plot shaded areas', () => {
  const shade = async (id: DistributionId, values: number[], settings: ShadeSettings) => (await run({ distributions: [{ id, values }], shade: settings })).shade!

  it('gives 5% outside ±1.96 standard deviations, and ±1.96 for 5% in both tails', async () => {
    close((await shade('normal', [0, 1], { by: 'x', area: 'both', values: [-1.96, 1.96] })).probability, 0.0499957902964, 10)
    const tails = await shade('normal', [0, 1], { by: 'probability', area: 'both', values: [0.05] })
    close(tails.cuts[0], -1.95996398454005, 10)
    close(tails.cuts[1], 1.95996398454005, 10)
    const middle = await shade('normal', [100, 15], { by: 'probability', area: 'middle', values: [0.95] })
    close(middle.cuts[0], 100 - 15 * 1.95996398454005, 10)
    close(middle.probability, 0.95, 10)
  })

  it('matches the t table and the left tail of the chi-square', async () => {
    // NIST/SEMATECH e-Handbook, section 1.3.6.7.2: t(0.975; 10) = 2.228.
    expect((await shade('t', [10], { by: 'probability', area: 'right', values: [0.025] })).cuts[0]).toBeCloseTo(2.228, 3)
    // Section 1.3.6.7.4: the lower 5% point of the chi-square with 10 degrees of freedom is 3.940.
    expect((await shade('chisquare', [10], { by: 'probability', area: 'left', values: [0.05] })).cuts[0]).toBeCloseTo(3.94, 3)
  })

  it('counts both ends of a range of counts, and keeps each tail of a probability within its share', async () => {
    const right = await shade('binomial', [10, 0.3], { by: 'x', area: 'right', values: [5] })
    close(right.probability, 1 - DISTRIBUTIONS.binomial.cdf(4, [10, 0.3])!, 10)
    const middle = await shade('poisson', [4], { by: 'x', area: 'middle', values: [2, 6] })
    close(middle.probability, DISTRIBUTIONS.poisson.cdf(6, [4])! - DISTRIBUTIONS.poisson.cdf(1, [4])!, 10)
    // Poisson with mean 4: P(X ≤ 0) = 0.0183 is the largest left tail within 2.5%; P(X ≥ 9) = 0.0214 the largest right one.
    const tails = await shade('poisson', [4], { by: 'probability', area: 'both', values: [0.05] })
    expect(tails.cuts).toEqual([0, 9])
    close(tails.pieces[0], DISTRIBUTIONS.poisson.cdf(0, [4])!, 10)
    close(tails.pieces[1], 1 - DISTRIBUTIONS.poisson.cdf(8, [4])!, 10)
    const central = await shade('poisson', [4], { by: 'probability', area: 'middle', values: [0.95] })
    expect(central.cuts).toEqual([1, 8])
    close(central.probability, DISTRIBUTIONS.poisson.cdf(8, [4])! - DISTRIBUTIONS.poisson.cdf(0, [4])!, 10)
  })
})

describe('settings that cannot be plotted', () => {
  it('are refused before they reach Python', () => {
    expect(validPlot({ distributions: [], shade: null })).toBe(false)
    expect(validPlot({ distributions: [{ id: 'normal', values: [0, 0] }], shade: null })).toBe(false)
    expect(validPlot({ distributions: [{ id: 'normal', values: [0, 1] }], shade: { by: 'x', area: 'middle', values: [2, 1] } })).toBe(false)
    expect(validPlot({ distributions: [{ id: 'normal', values: [0, 1] }], shade: { by: 'probability', area: 'right', values: [1] } })).toBe(false)
    const two = [
      { id: 'normal' as const, values: [0, 1] },
      { id: 't' as const, values: [5] },
    ]
    expect(validPlot({ distributions: two, shade: { by: 'x', area: 'right', values: [1] } })).toBe(false)
  })
})
