// @vitest-environment node
//
// Graph › Distribution plot in Rust against its Python (see "Validation plan" in CLAUDE.md): the same
// settings through both engines, for every distribution with its textbook parameters, every way of
// shading, overlays, edge cases, and seeded random settings, agreeing to 12 significant digits, or
// both refusing them.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { DISTRIBUTION_IDS, DISTRIBUTIONS, validParameters, type DistributionId } from '../data/distributionCatalog'
import { createRandom, type Random } from '../data/random'
import { differences, type Difference } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { validPlot } from './distributionPlot'
import { SHADE_AREAS, type DistributionPlotSettings, type ShadeSettings } from './distributionResult'

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats')
}, 180_000)

/** Both engines on the same settings: what they disagree on, or whether both refused them. */
async function compare(settings: DistributionPlotSettings): Promise<Difference[] | 'both refused'> {
  const { script, rust } = COMMANDS['graph.distribution'].build({ columns: [] }, settings, { decimal: '.', dateOrder: 'mdy' })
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
  const [a, b] = mergeNearCuts(python.value as Plot, fromRust.value as Plot)
  return tolerated(differences(a, b), a, b)
}

/** 2,048 units of the smallest subnormal, 2^−1074, about 1e-320 (see `tolerated`). */
const SUBNORMAL = 2048 * 2 ** -1074

/**
 * The tolerances the comparison allows, each with its reason; everything else agrees within 1e-12.
 *
 * Grid points: the 401 points from lo to hi are i·step + lo, as np.linspace makes them; where lo
 * and hi part by an ulp or two between the engines (their inverses do, see mergeNearCuts), a point
 * keeps that difference of lo's size, not its own: it agrees within 1e-12 of the larger end rather
 * than of itself. The density there then moves with x: on a wide overlay, with a heavy-tailed t
 * setting lo at −10⁴, a chi-square's density far down its tail, or near 0 where it grows as
 * x^(k/2 − 1), takes the two engines' Δx with it, so it agrees within 1e-12 of itself plus twice
 * what StatLab's own density (src/data/distributions.ts) changes by between the two x values.
 *
 * Subnormal densities (below 2^−1022, far down a tail of a wide overlay) keep fewer digits than 12,
 * and so do those worked out from a subnormal: the Weibull density is c·z^(c − 1)·exp(−z^c)/scale,
 * whose exp(−z^c) can be a subnormal a few hundred times smaller than the density. A density may
 * also part by 2,048 units of 2^−1074 (about 1e-320), which is within 1e-12 of any density above
 * 1e-308.
 *
 * Poisson probabilities: SciPy's are exp(k ln μ − ln Γ(k + 1) − μ), whose terms, near 5,000 at
 * k = 1,000, cancel to a few hundred far down the tail; its gammaln and CPython's lgamma (ours) each
 * round them within an ulp or two, so the two agree within 4ε of the terms' size, about 1e-12 there.
 */
function tolerated(found: Difference[], python: Plot, rust: Plot): Difference[] {
  return found.filter(({ path, python: a, rust: b }) => {
    const match = /^result\.curves\[(\d+)\]\.([xy])\[(\d+)\]$/.exec(path)
    const [curve, other] = match ? [python.curves[Number(match[1])], rust.curves[Number(match[1])]] : []
    if (!match || !curve || !other || typeof a !== 'number' || typeof b !== 'number') return true
    const { x } = curve
    const j = Number(match[3])
    if (curve.discrete) {
      if (match[2] !== 'y' || curve.name !== 'poisson') return true
      const [k, mu] = [x[j], curve.parameters[0]]
      const terms = k * Math.abs(Math.log(mu)) + (k + 1) * Math.log(k + 1) + mu
      return !(Math.abs(a - b) <= Math.abs(a) * (1e-12 + 4 * Number.EPSILON * terms))
    }
    if (match[2] === 'x') return !(Math.abs(a - b) <= 1e-12 * Math.max(Math.abs(x[0]), Math.abs(x[x.length - 1])))
    const pdf = (at: number) => DISTRIBUTIONS[curve.name].pdf(at, curve.parameters)
    const [here, there] = [pdf(x[j]), pdf(other.x[j])]
    if (here === null || there === null) return true
    return !(Math.abs(a - b) <= 1e-12 * Math.abs(a) + SUBNORMAL + 2 * Math.abs(here - there))
  })
}

interface Plot {
  curves: { name: DistributionId; parameters: number[]; discrete: boolean; x: number[]; y: (number | null)[] }[]
  shade: { cuts: number[] } | null
}

/**
 * A cut by probability that lands within a few ulps of a point of the 401-point grid. SciPy's
 * inverses (Boost's and Cephes') and statlab-core's can part by an ulp, so one engine adds the cut
 * as a point of its own and the other finds it already there (np.unique): beta(1, 1)'s 95% point is
 * 0.95 in SciPy and 0.9500000000000001, the grid's 380th point, in Rust, and its 50% point 0.5,
 * the grid's 200th, and 0.5000000000000009 (8 ulps, as statlab-core's incomplete beta is not exact
 * at whole shapes). A point within 16 ulps of both a cut and its neighbour that the other engine's
 * grid lacks is dropped, with its density, before the comparison (which still holds the cuts to 12
 * digits).
 */
function mergeNearCuts(python: Plot, rust: Plot): [Plot, Plot] {
  const near = (a: number, b: number) => Math.abs(a - b) <= 16 * Number.EPSILON * Math.max(Math.abs(a), Math.abs(b))
  const merged = (plot: Plot, other: Plot): Plot => ({
    ...plot,
    curves: plot.curves.map((curve, i) => {
      if (curve.discrete || !plot.shade || !other.curves[i]) return curve
      const cuts = plot.shade.cuts
      const theirs = new Set(other.curves[i].x)
      const keep = curve.x.map((v, j) => {
        const pair = [curve.x[j - 1], v, curve.x[j + 1]]
        // A point next to another within 16 ulps, by a cut, that the other engine's grid lacks.
        return theirs.has(v) || !pair.some((w, k) => k !== 1 && w !== undefined && near(v, w) && cuts.some((cut) => near(cut, v)))
      })
      const [x, y] = [curve.x.filter((_, j) => keep[j]), curve.y.filter((_, j) => keep[j])]
      return { ...curve, x, y }
    }),
  })
  return [merged(python, rust), merged(rust, python)]
}

const plot = (id: DistributionId, values: number[], shade: ShadeSettings | null = null): DistributionPlotSettings => ({ distributions: [{ id, values }], shade })

// Each distribution with everyday parameters (those of distributionPlot.python.test.ts).
const CASES: [DistributionId, number[]][] = [
  ['normal', [10, 0.2]],
  ['lognormal', [1, 0.5, 2]],
  ['exponential', [3, 1]],
  ['weibull', [2, 100, 0]],
  ['gamma', [3, 2, 0]],
  ['beta', [2, 5]],
  ['uniform', [2, 6]],
  ['t', [2]],
  ['chisquare', [4]],
  ['f', [5, 10]],
  ['binomial', [10, 0.3]],
  ['poisson', [4]],
  ['integer', [1, 6]],
]

/** Every way of shading one distribution: by x about its middle, and by these probabilities. */
function shadings(id: DistributionId, values: number[]): ShadeSettings[] {
  const spec = DISTRIBUTIONS[id]
  const [q1, q2, q3] = [0.2, 0.5, 0.9].map((p) => spec.inv(p, values)!)
  const out: ShadeSettings[] = []
  for (const area of SHADE_AREAS) {
    const two = area === 'both' || area === 'middle'
    out.push({ by: 'x', area, values: two ? [q1, q3 + (q3 === q1 ? 1 : 0)] : [q2] })
    for (const p of [0.05, 0.5, 0.9]) out.push({ by: 'probability', area, values: [p] })
  }
  return out
}

describe('Distribution plot: Rust against Python', () => {
  it('agrees on every distribution, alone and with every shading', async () => {
    expect(new Set(CASES.map(([id]) => id))).toEqual(new Set(DISTRIBUTION_IDS))
    for (const [id, values] of CASES) {
      expect(await compare(plot(id, values)), `${id} ${values}`).toEqual([])
      for (const shade of shadings(id, values)) {
        const settings = plot(id, values, shade)
        expect(validPlot(settings), JSON.stringify(shade)).toBe(true)
        expect(await compare(settings), `${id} ${values} ${JSON.stringify(shade)}`).toEqual([])
      }
    }
  }, 300_000)

  it('agrees on overlays of up to four distributions', async () => {
    const overlays: DistributionPlotSettings['distributions'][] = [
      [
        { id: 'poisson', values: [4] },
        { id: 'normal', values: [4, 2] },
      ],
      [
        { id: 'binomial', values: [20, 0.5] },
        { id: 'normal', values: [10, Math.sqrt(5)] },
        { id: 't', values: [3] },
      ],
      [
        { id: 'beta', values: [1, 0.5] },
        { id: 'uniform', values: [0, 1] },
        { id: 'gamma', values: [0.5, 1, 0] },
        { id: 'integer', values: [-2, 3] },
      ],
      [
        { id: 'chisquare', values: [3] },
        { id: 'f', values: [3, 30] },
        { id: 'exponential', values: [1, 0] },
        { id: 'weibull', values: [0.7, 2, 1] },
      ],
    ]
    for (const distributions of overlays) expect(await compare({ distributions, shade: null }), JSON.stringify(distributions)).toEqual([])
  }, 60_000)

  it('agrees at the edges: infinite densities, degenerate counts, heavy tails', async () => {
    const edges: [DistributionId, number[]][] = [
      ['gamma', [0.5, 1, 0]],
      ['gamma', [1, 2, -3]],
      ['weibull', [0.5, 1, 0]],
      ['weibull', [1, 3, 2]],
      ['weibull', [8, 1, 0]],
      ['chisquare', [1]],
      ['chisquare', [2]],
      ['f', [1, 1]],
      ['f', [2, 5]],
      ['f', [4, 4]],
      ['beta', [0.5, 0.5]],
      ['beta', [1, 1]],
      ['beta', [1, 3]],
      ['beta', [30, 0.7]],
      ['t', [1]],
      ['t', [0.8]],
      ['t', [100]],
      ['lognormal', [0, 2, 0]],
      ['lognormal', [-3, 0.1, -1]],
      ['exponential', [1e-3, 5]],
      ['normal', [-1e6, 1e3]],
      ['uniform', [-1, 1]],
      ['binomial', [0, 0.5]],
      ['binomial', [1, 0.5]],
      ['binomial', [10, 0]],
      ['binomial', [10, 1]],
      ['binomial', [1000, 0.01]],
      ['poisson', [0.01]],
      ['poisson', [500]],
      ['integer', [5, 5]],
      ['integer', [-1000, 5000]],
    ]
    for (const [id, values] of edges) {
      expect(validParameters(DISTRIBUTIONS[id], values), `${id} ${values}`).toBe(true)
      expect(await compare(plot(id, values)), `${id} ${values}`).toEqual([])
      for (const shade of shadings(id, values)) expect(await compare(plot(id, values, shade)), `${id} ${values} ${JSON.stringify(shade)}`).toEqual([])
    }
  }, 600_000)

  it('agrees on 100 seeded random plots', async () => {
    const random = createRandom(Number(process.env.SEED ?? 20261207))
    // Both refuse an overlay where a beta's first shape is below 1 and another distribution reaches
    // below 0 (see 'refuses what Python refuses'); that should stay rare among these.
    let refused = 0
    for (let i = 0; i < Number(process.env.PLOTS ?? 100); i++) {
      const settings = randomSettings(random)
      expect(validPlot(settings), JSON.stringify(settings)).toBe(true)
      const found = await compare(settings)
      if (found === 'both refused') refused++
      else expect(found, `random plot ${i}: ${JSON.stringify(settings)}`).toEqual([])
    }
    expect(refused).toBeLessThan(Number(process.env.PLOTS ?? 100) / 10)
  }, 300_000)

  it('refuses what Python refuses', async () => {
    // An empty list (min() of nothing), an unknown name, too few parameters, and a beta density
    // with its first shape below 1 at the subnormal point beside 0 that an overlay below 0 adds
    // (Boost's overflow error, see density_raises in distribution_plot.rs).
    for (const settings of [
      { distributions: [], shade: null },
      { distributions: [{ id: 'cauchy' as DistributionId, values: [0, 1] }], shade: null },
      { distributions: [{ id: 'normal' as DistributionId, values: [0] }], shade: null },
      {
        distributions: [
          { id: 'beta' as DistributionId, values: [0.5, 2] },
          { id: 'normal' as DistributionId, values: [0, 1] },
        ],
        shade: null,
      },
    ]) {
      expect(await compare(settings), JSON.stringify(settings)).toBe('both refused')
    }
  })
})

/** A value from lo to hi, on a log scale when asked. */
const between = (random: Random, lo: number, hi: number, log = false) =>
  log ? Math.exp(Math.log(lo) + random.next() * (Math.log(hi) - Math.log(lo))) : lo + random.next() * (hi - lo)
const whole = (random: Random, lo: number, hi: number) => Math.floor(between(random, lo, hi + 1))

/** Parameters of everyday size for each distribution, where SciPy's special functions and ours both keep 12 digits. */
function randomParameters(random: Random, id: DistributionId): number[] {
  switch (id) {
    case 'normal':
      return [between(random, -100, 100), between(random, 0.01, 50, true)]
    case 'lognormal':
      return [between(random, -3, 3), between(random, 0.05, 2, true), between(random, -5, 5)]
    case 'exponential':
      return [between(random, 0.01, 100, true), between(random, -5, 5)]
    case 'weibull':
      return [between(random, 0.3, 10, true), between(random, 0.1, 100, true), between(random, -5, 5)]
    case 'gamma':
      return [between(random, 0.3, 50, true), between(random, 0.1, 10, true), between(random, -5, 5)]
    case 'beta':
      return [between(random, 0.3, 30, true), between(random, 0.3, 30, true)]
    case 'uniform': {
      const lower = between(random, -50, 50)
      return [lower, lower + between(random, 0.01, 100, true)]
    }
    case 't':
      return [between(random, 0.5, 200, true)]
    case 'chisquare':
      return [between(random, 0.5, 100, true)]
    case 'f':
      return [between(random, 0.5, 60, true), between(random, 0.5, 60, true)]
    case 'binomial':
      return [whole(random, 0, 200), random.next() < 0.1 ? whole(random, 0, 1) : between(random, 0.01, 0.99)]
    case 'poisson':
      return [between(random, 0.05, 200, true)]
    case 'integer': {
      const minimum = whole(random, -50, 50)
      return [minimum, minimum + whole(random, 0, 100)]
    }
  }
}

function randomSettings(random: Random): DistributionPlotSettings {
  const count = random.next() < 0.6 ? 1 : whole(random, 2, 4)
  const distributions = Array.from({ length: count }, () => {
    const id = DISTRIBUTION_IDS[whole(random, 0, DISTRIBUTION_IDS.length - 1)]
    return { id, values: randomParameters(random, id) }
  })
  if (count > 1 || random.next() < 0.3) return { distributions, shade: null }
  const { id, values } = distributions[0]
  const area = SHADE_AREAS[whole(random, 0, SHADE_AREAS.length - 1)]
  if (random.next() < 0.5) return { distributions, shade: { by: 'probability', area, values: [between(random, 0.001, 0.999)] } }
  const [a, b] = [between(random, 0.01, 0.5), between(random, 0.5, 0.99)].map((p) => DISTRIBUTIONS[id].inv(p, values)!)
  const two = area === 'both' || area === 'middle'
  return { distributions, shade: { by: 'x', area, values: two ? [a, b + (b === a ? 1 : 0)] : [a] } }
}
