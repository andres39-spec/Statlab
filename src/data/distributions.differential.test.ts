// @vitest-environment node
//
// The distributions and seeded random numbers in Rust (crates/statlab-core) against v1's
// TypeScript, which Calc › Probability distributions and Calc › Random data run (see "Validation
// plan" in CLAUDE.md): the same arguments through both, on seeded random parameters across every
// distribution, agreeing to 12 significant digits, and random data drawn value for value.
import { describe, expect, it } from 'vitest'
import { differences } from '../engine/differential'
import { runRust } from '../node/rustEngine'
import { probabilityOf, randomColumns, type ProbabilityMode } from '../tools/probability'
import { DISTRIBUTION_IDS, DISTRIBUTIONS, type DistributionId, type ParameterKind } from './distributionCatalog'
import { createRandom, type Random } from './random'

const MODES: ProbabilityMode[] = ['pdf', 'cdf', 'inv']

/** A value of this kind across many orders of magnitude, and now and then one out of range. */
function parameter(random: Random, kind: ParameterKind): number {
  const u = random.next()
  if (u < 0.03) return [-1, 0, 1.5, 0.5, 1e308][Math.floor(random.next() * 5)]
  const v = random.next()
  switch (kind) {
    case 'real':
      return (v - 0.5) * 10 ** Math.floor(random.next() * 6 - 2)
    case 'positive':
      return 10 ** (-3 + 6 * v)
    case 'probability':
      return u < 0.06 ? Math.round(v) : v
    case 'count':
      return u < 0.06 ? 0 : Math.floor(10 ** (v * (random.next() < 0.1 ? 7 : 3)))
    case 'whole':
      return Math.floor((v - 0.5) * 10 ** Math.floor(random.next() * 4))
  }
}

/** Parameters for a distribution, its bounds in order (lower below upper) most of the time. */
function parameters(random: Random, id: DistributionId): number[] {
  const values = DISTRIBUTIONS[id].params.map((p) => parameter(random, p.kind))
  if ((id === 'uniform' || id === 'integer') && random.next() < 0.9) values.sort((a, b) => a - b)
  return values
}

/** Points to evaluate: values across the support (from the TypeScript's own inverse), edges, and anywhere. */
function pointsFor(random: Random, id: DistributionId, values: number[], mode: ProbabilityMode): number[] {
  const probabilities = [0, 1, 5e-324, 1e-300, 1e-12, 0.5, 1 - 1e-12, 1 - 2 ** -53, -0.1, 1.1, ...Array.from({ length: 12 }, () => random.next())]
  if (mode === 'inv') return probabilities
  const spec = DISTRIBUTIONS[id]
  const xs = probabilities.map((p) => spec.inv(p, values)).filter((x): x is number => x !== null && Number.isFinite(x))
  const near = xs.flatMap((x) => (spec.discrete ? [x - 1, x + 0.5] : [x * (1 + 1e-9), x - 1e-6]))
  const anywhere = Array.from({ length: 6 }, () => (random.next() - 0.5) * 10 ** Math.floor(random.next() * 8 - 2))
  return [...xs, ...near, ...anywhere, ...values, 0, -1e300, 1e300]
}

const rust = (command: string, input: unknown) => runRust({ command, input }).value

/**
 * The tolerance this test writes down, with its reason (see "Validation plan"): both languages
 * compute the same formulas, but V8's exp, ln and pow and Rust's may differ in the last bit, and
 * where a function magnifies that (a lognormal with σ = 0.008 far out, an inverse at a subnormal
 * probability), the results can part beyond 12 digits. Such a Rust value must still be one the
 * TypeScript gives for an input that agrees with this one to 12 digits (or by one subnormal step).
 */
function withinInputRounding(f: (x: number) => number | null, x: number, value: number): boolean {
  const step = Math.max(Math.abs(x) * 1e-12, Number.MIN_VALUE)
  const ends = [f(x - step), f(x + step), f(x)].filter((y): y is number => y !== null)
  return ends.length === 3 && value >= Math.min(...ends) && value <= Math.max(...ends)
}

/** Where the engines disagree beyond 12 digits: `unexplained` beyond input rounding too, which fails the test. */
function compareProbabilities(id: DistributionId, values: number[], mode: ProbabilityMode, x: number[]) {
  const f = (point: number) => probabilityOf(mode, id, values, point)
  const typescript = x.map(f)
  const found = differences(typescript, rust('calc.distributions', { mode, distribution: id, parameters: values, x }))
  const cases = found.map((d) => ({ ...d, x: x[Number(/\[(\d+)\]$/.exec(d.path)?.[1])], mode, values }))
  const explained = (d: (typeof cases)[number]) => typeof d.rust === 'number' && typeof d.python === 'number' && withinInputRounding(f, d.x, d.rust)
  return { explained: cases.filter(explained), unexplained: cases.filter((d) => !explained(d)) }
}

describe('Probability distributions: Rust against TypeScript', () => {
  it('accepts a difference beyond 12 digits only within input rounding', () => {
    const ill = (x: number) => 1 + 1e4 * x // magnifies the input's last digits
    expect(withinInputRounding(ill, 1, ill(1 + 0.5e-12))).toBe(true)
    expect(withinInputRounding(ill, 1, ill(1 + 1e-9))).toBe(false)
    expect(withinInputRounding((p) => (p === 0 ? 0 : 1), Number.MIN_VALUE, 0.5)).toBe(true)
    expect(withinInputRounding(() => null, 1, 1)).toBe(false)
  })

  let points = 0
  const explained: unknown[] = []
  it.each(DISTRIBUTION_IDS.map((id) => [id]))('agrees on %s at 80 seeded random parameter sets', (id) => {
    const random = createRandom(20261205 + DISTRIBUTION_IDS.indexOf(id))
    const unexplained = []
    for (let i = 0; i < 80; i++) {
      const values = i === 0 ? DISTRIBUTIONS[id].params.map((p) => p.default) : parameters(random, id)
      for (const mode of MODES) {
        const x = pointsFor(random, id, values, mode)
        points += x.length
        const found = compareProbabilities(id, values, mode, x)
        explained.push(...found.explained)
        unexplained.push(...found.unexplained)
      }
    }
    expect(unexplained).toEqual([])
  }, 120_000)

  it('needs input rounding to explain a difference only rarely, not as a drift', () => {
    expect(points).toBeGreaterThan(100_000)
    expect(explained.length, JSON.stringify(explained, null, 1)).toBeLessThanOrEqual(5)
  })
})

/** The cases of random.test.ts: every default, then the corners its Kolmogorov–Smirnov test covers. */
const SAMPLER_CASES: [DistributionId, number[]][] = [
  ...DISTRIBUTION_IDS.map((id): [DistributionId, number[]] => [id, DISTRIBUTIONS[id].params.map((p) => p.default)]),
  ['normal', [10, 0.02]],
  ['lognormal', [2, 0.5, 4]],
  ['exponential', [250, 10]],
  ['weibull', [0.6, 1000, 0]],
  ['gamma', [0.3, 2, 0]],
  ['gamma', [40, 0.5, 1]],
  ['beta', [0.5, 0.5]],
  ['beta', [30, 2]],
  ['t', [1]],
  ['t', [2.5]],
  ['chisquare', [0.8]],
  ['f', [1, 1]],
  ['binomial', [50, 0.01]],
  ['binomial', [1_000_000, 0.3]],
  ['binomial', [7, 0.95]],
  ['binomial', [5, 0]],
  ['binomial', [5, 1]],
  ['poisson', [0.05]],
  ['poisson', [12.5]],
  ['poisson', [10_000]],
  ['integer', [-3, 3]],
  ['integer', [4, 4]],
]

/**
 * The TypeScript's columns as the engine's JSON carries them: a draw that overflows to ±∞ (a t with
 * 0.004 degrees of freedom, a normal with σ = 1e308) as null, a missing value, which is also what
 * v1 stores for it in a project file (JSON.stringify writes ±∞ as null).
 */
const asStored = (columns: number[][] | null) => columns?.map((column) => column.map((x) => (Number.isFinite(x) ? x : null))) ?? null

describe('Random data: Rust against TypeScript', () => {
  it.each(SAMPLER_CASES)('draws the same values for %s %j', (id, values) => {
    for (const seed of [1, 2026, 4_294_967_295]) {
      const input = { distribution: id, parameters: values, seed, rows: 2000, columns: 2 }
      expect(differences(asStored(randomColumns(id, values, seed, 2000, 2)), rust('calc.random', input))).toEqual([])
    }
  })

  it.each(DISTRIBUTION_IDS.map((id) => [id]))('draws the same values for %s at 60 seeded random parameter sets', (id) => {
    const random = createRandom(424242 + DISTRIBUTION_IDS.indexOf(id))
    for (let i = 0; i < 60; i++) {
      const values = parameters(random, id)
      const seed = 1 + Math.floor(random.next() * 4_294_967_295)
      const [rows, columns] = [Math.floor(random.next() * 300), 1 + Math.floor(random.next() * 3)]
      const typescript = asStored(randomColumns(id, values, seed, rows, columns))
      const found = differences(typescript, rust('calc.random', { distribution: id, parameters: values, seed, rows, columns }))
      expect(found, `${id} ${JSON.stringify(values)} seed ${seed}`).toEqual([])
    }
  })
})
