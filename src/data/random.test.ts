import { describe, expect, it } from 'vitest'
import { DISTRIBUTION_IDS, DISTRIBUTIONS, randomValues, validParameters, type DistributionId } from './distributionCatalog'
import { createRandom, isSeed, newSeed, xoshiro128 } from './random'

describe('xoshiro128**', () => {
  it('matches the reference C code of Blackman and Vigna from the state {1, 2, 3, 4}', () => {
    // Outputs of prng.di.unimi.it/xoshiro128starstar.c, compiled with gcc: the first 8 and the 1001st.
    const next = xoshiro128([1, 2, 3, 4])
    expect(Array.from({ length: 8 }, next)).toEqual([11520, 0, 5927040, 70819200, 2031721883, 1637235492, 1287239034, 3734860849])
    for (let i = 0; i < 992; i++) next()
    expect(next()).toBe(136054147)
  })
})

describe('seeded uniform values', () => {
  it('repeat for the same seed and differ for another', () => {
    const draw = (seed: number) => {
      const random = createRandom(seed)
      return Array.from({ length: 5 }, () => random.next())
    }
    expect(draw(12345)).toEqual(draw(12345))
    expect(draw(12345)).not.toEqual(draw(12346))
  })

  it('keep giving the same values from version to version', () => {
    // Pinned so a seed in an old log line still makes the same worksheet.
    const random = createRandom(2026)
    expect(Array.from({ length: 3 }, () => random.next())).toEqual(PINNED)
  })

  it('lie strictly between 0 and 1, with the mean and variance of the uniform', () => {
    const random = createRandom(7)
    const n = 100_000
    let [sum, sumSquares, low, high] = [0, 0, 1, 0]
    for (let i = 0; i < n; i++) {
      const u = random.next()
      sum += u
      sumSquares += u * u
      low = Math.min(low, u)
      high = Math.max(high, u)
    }
    expect(low).toBeGreaterThan(0)
    expect(high).toBeLessThan(1)
    const mean = sum / n
    expect(Math.abs(mean - 0.5)).toBeLessThan(5 * Math.sqrt(1 / 12 / n))
    expect(Math.abs(sumSquares / n - mean * mean - 1 / 12)).toBeLessThan(0.002)
  })

  it('come from seeds that are whole numbers from 1 to 2^32 − 1', () => {
    for (let i = 0; i < 20; i++) expect(isSeed(newSeed())).toBe(true)
    expect(isSeed(0)).toBe(false)
    expect(isSeed(2 ** 32)).toBe(false)
    expect(isSeed(1.5)).toBe(false)
  })
})

/** Kolmogorov–Smirnov distance between a sample and a distribution's CDF. */
function ksDistance(sample: number[], cdf: (x: number) => number, discrete: boolean): number {
  const sorted = [...sample].sort((a, b) => a - b)
  const n = sorted.length
  let distance = 0
  for (let i = 0; i < n; i++) {
    if (discrete && i + 1 < n && sorted[i + 1] === sorted[i]) continue
    const f = cdf(sorted[i])
    distance = Math.max(distance, Math.abs((i + 1) / n - f))
    if (!discrete) distance = Math.max(distance, Math.abs(f - i / n))
  }
  return distance
}

const CASES: [DistributionId, number[]][] = [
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
  ['poisson', [0.05]],
  ['poisson', [12.5]],
  ['poisson', [10_000]],
  ['integer', [-3, 3]],
]

describe('random values from every distribution', () => {
  it.each(CASES)('%s %j follows its distribution (Kolmogorov–Smirnov at a fixed seed)', (id, values) => {
    const spec = DISTRIBUTIONS[id]
    const n = 20_000
    const sample = randomValues(spec, values, createRandom(424242), n)!
    expect(sample).toHaveLength(n)
    expect(sample.every(Number.isFinite)).toBe(true)
    if (spec.discrete) expect(sample.every(Number.isInteger)).toBe(true)
    // 1.95 / √n is the 0.1% critical value (with 33 cases, 1% would fail one by chance every few seeds);
    // discrete distributions only make the test stricter.
    expect(ksDistance(sample, (x) => spec.cdf(x, values) as number, spec.discrete)).toBeLessThan(1.95 / Math.sqrt(n))
  })

  it('stay within the support', () => {
    const random = createRandom(99)
    expect(Math.min(...randomValues(DISTRIBUTIONS.lognormal, [0, 1, 5], random, 5000)!)).toBeGreaterThan(5)
    expect(Math.min(...randomValues(DISTRIBUTIONS.exponential, [2, -3], random, 5000)!)).toBeGreaterThan(-3)
    const beta = randomValues(DISTRIBUTIONS.beta, [0.2, 0.2], random, 5000)!
    expect(beta.every((x) => x >= 0 && x <= 1)).toBe(true)
    const dice = randomValues(DISTRIBUTIONS.integer, [1, 6], random, 6000)!
    expect(new Set(dice)).toEqual(new Set([1, 2, 3, 4, 5, 6]))
    expect(randomValues(DISTRIBUTIONS.binomial, [5, 0], random, 10)).toEqual(Array(10).fill(0))
    expect(randomValues(DISTRIBUTIONS.binomial, [5, 1], random, 10)).toEqual(Array(10).fill(5))
  })

  it('refuse parameters out of range', () => {
    expect(validParameters(DISTRIBUTIONS.normal, [0, 0])).toBe(false)
    expect(validParameters(DISTRIBUTIONS.uniform, [2, 2])).toBe(false)
    expect(validParameters(DISTRIBUTIONS.integer, [6, 1])).toBe(false)
    expect(validParameters(DISTRIBUTIONS.integer, [1, 6.5])).toBe(false)
    expect(validParameters(DISTRIBUTIONS.binomial, [10.5, 0.5])).toBe(false)
    expect(validParameters(DISTRIBUTIONS.binomial, [10, 1.5])).toBe(false)
    expect(validParameters(DISTRIBUTIONS.weibull, [2, 1])).toBe(false)
    expect(randomValues(DISTRIBUTIONS.normal, [0, -1], createRandom(1), 3)).toBeNull()
  })

  it('give every distribution valid defaults that its functions accept', () => {
    for (const id of DISTRIBUTION_IDS) {
      const spec = DISTRIBUTIONS[id]
      const values = spec.params.map((p) => p.default)
      expect(validParameters(spec, values)).toBe(true)
      const median = spec.inv(0.5, values)
      expect(median).not.toBeNull()
      expect(spec.cdf(median!, values)).toBeGreaterThanOrEqual(0.5 - 1e-12)
      expect(spec.pdf(median!, values)).toBeGreaterThan(0)
    }
  })
})

const PINNED = [0.33451979736075693, 0.40437605459742704, 0.6313242900194385]
