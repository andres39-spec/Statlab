/**
 * The distributions that Calc › Probability distributions, Calc › Random data
 * and Graph › Distribution plot offer: their parameters, which values each
 * accepts, and how to compute and sample them. Labels live in i18n/strings.ts.
 *
 * Samplers: the normal by Marsaglia's polar method; the lognormal from it; the
 * exponential, Weibull, uniform and integer distributions by inversion; the
 * gamma by Marsaglia and Tsang's method (ACM TOMS 26, 2000), with the beta,
 * chi-square, t and F built from gamma and normal values; the binomial and
 * Poisson by inversion, searching from the mode with the probability recurrences.
 */
import {
  betaCdf,
  betaInv,
  betaPdf,
  binomialCdf,
  binomialInv,
  binomialPdf,
  chiSquareCdf,
  chiSquareInv,
  chiSquarePdf,
  exponentialCdf,
  exponentialInv,
  exponentialPdf,
  fCdf,
  fInv,
  fPdf,
  gammaCdf,
  gammaInv,
  gammaPdf,
  integerCdf,
  integerInv,
  integerPdf,
  lognormalCdf,
  lognormalInv,
  lognormalPdf,
  normalCdf,
  normalInv,
  normalPdf,
  poissonCdf,
  poissonInv,
  poissonPdf,
  tCdf,
  tInv,
  tPdf,
  uniformCdf,
  uniformInv,
  uniformPdf,
  weibullCdf,
  weibullInv,
  weibullPdf,
} from './distributions'
import type { Random } from './random'

import type { DistributionId } from './distributionIds'

export { DISTRIBUTION_IDS, isDistributionId, type DistributionId } from './distributionIds'

/** Which values a parameter accepts. */
export type ParameterKind = 'real' | 'positive' | 'probability' | 'count' | 'whole'

export const PARAMETER_IDS = [
  'mean',
  'sd',
  'location',
  'scale',
  'shape',
  'threshold',
  'a',
  'b',
  'lower',
  'upper',
  'df',
  'df1',
  'df2',
  'trials',
  'probability',
  'minimum',
  'maximum',
] as const
export type ParameterId = (typeof PARAMETER_IDS)[number]

export interface ParameterSpec {
  id: ParameterId
  kind: ParameterKind
  default: number
}

export interface DistributionSpec {
  id: DistributionId
  /** Takes whole-number values only. */
  discrete: boolean
  params: readonly ParameterSpec[]
  /** Checks between parameters, such as lower below upper; each parameter's own kind is checked first. */
  consistent?: (values: readonly number[]) => boolean
  /** Density (continuous) or probability of exactly x (discrete); null where undefined, such as an infinite density. */
  pdf: (x: number, values: readonly number[]) => number | null
  cdf: (x: number, values: readonly number[]) => number | null
  /** The value with this lower-tail probability; for discrete distributions the smallest x with P(X ≤ x) ≥ p. */
  inv: (p: number, values: readonly number[]) => number | null
  /**
   * A function that draws one value each call, for valid parameters; null for parameters too large to
   * sample faithfully (a Poisson mean of 10⁹, whose cumulative probability cannot be computed).
   */
  sampler: (random: Random, values: readonly number[]) => (() => number) | null
}

const param = (id: ParameterId, kind: ParameterKind, value: number): ParameterSpec => ({ id, kind, default: value })

// ---- Samplers ------------------------------------------------------------------------

/** Standard normal values, two at a time by Marsaglia's polar method. */
function normalSampler(random: Random): () => number {
  let spare: number | null = null
  return () => {
    if (spare !== null) {
      const value = spare
      spare = null
      return value
    }
    for (;;) {
      const u = 2 * random.next() - 1
      const v = 2 * random.next() - 1
      const s = u * u + v * v
      if (s > 0 && s < 1) {
        const factor = Math.sqrt((-2 * Math.log(s)) / s)
        spare = v * factor
        return u * factor
      }
    }
  }
}

/** Gamma values with scale 1 (Marsaglia and Tsang; below shape 1, boosted by U^(1/shape)). */
function gammaSampler(random: Random, shape: number): () => number {
  const normal = normalSampler(random)
  const boosted = shape < 1
  const d = (boosted ? shape + 1 : shape) - 1 / 3
  const c = 1 / Math.sqrt(9 * d)
  return () => {
    let value: number
    for (;;) {
      let x: number
      let v: number
      do {
        x = normal()
        v = 1 + c * x
      } while (v <= 0)
      v = v * v * v
      const u = random.next()
      const x2 = x * x
      if (u < 1 - 0.0331 * x2 * x2 || Math.log(u) < 0.5 * x2 + d * (1 - v + Math.log(v))) {
        value = d * v
        break
      }
    }
    return boosted ? value * random.next() ** (1 / shape) : value
  }
}

/**
 * Inversion for a discrete distribution: from the mode, walk down or up with the
 * ratio of neighbouring probabilities until the cumulative probability passes u.
 */
function discreteSampler(
  random: Random,
  mode: number,
  pmf: number,
  cdf: number,
  low: number,
  high: number,
  up: (k: number) => number,
  down: (k: number) => number,
): (() => number) | null {
  // Without the probabilities at the mode, the walk would draw wrong values, or never end.
  if (!(pmf > 0 && cdf >= 0 && cdf <= 1)) return null
  return () => {
    const u = random.next()
    let [k, p, f] = [mode, pmf, cdf]
    if (u <= f) {
      // Smallest k with F(k) ≥ u: step down while F(k − 1) = F(k) − p(k) still reaches u.
      while (k > low && f - p >= u && p > 0) {
        f -= p
        p *= down(k)
        k--
      }
      return k
    }
    while (f < u && k < high) {
      p *= up(k)
      f += p
      k++
      if (p === 0 && k > mode) break
    }
    return k
  }
}

// ---- The catalog ---------------------------------------------------------------------

const positiveGamma = (random: Random, shape: number) => gammaSampler(random, shape)

export const DISTRIBUTIONS: Record<DistributionId, DistributionSpec> = {
  normal: {
    id: 'normal',
    discrete: false,
    params: [param('mean', 'real', 0), param('sd', 'positive', 1)],
    pdf: (x, [m, s]) => normalPdf(x, m, s),
    cdf: (x, [m, s]) => normalCdf(x, m, s),
    inv: (p, [m, s]) => normalInv(p, m, s),
    sampler: (random, [m, s]) => {
      const z = normalSampler(random)
      return () => m + s * z()
    },
  },
  lognormal: {
    id: 'lognormal',
    discrete: false,
    params: [param('location', 'real', 0), param('scale', 'positive', 1), param('threshold', 'real', 0)],
    pdf: (x, [l, s, t]) => lognormalPdf(x, l, s, t),
    cdf: (x, [l, s, t]) => lognormalCdf(x, l, s, t),
    inv: (p, [l, s, t]) => lognormalInv(p, l, s, t),
    sampler: (random, [l, s, t]) => {
      const z = normalSampler(random)
      return () => t + Math.exp(l + s * z())
    },
  },
  exponential: {
    id: 'exponential',
    discrete: false,
    params: [param('scale', 'positive', 1), param('threshold', 'real', 0)],
    pdf: (x, [s, t]) => exponentialPdf(x, s, t),
    cdf: (x, [s, t]) => exponentialCdf(x, s, t),
    inv: (p, [s, t]) => exponentialInv(p, s, t),
    sampler: (random, [s, t]) => () => t - s * Math.log(random.next()),
  },
  weibull: {
    id: 'weibull',
    discrete: false,
    params: [param('shape', 'positive', 2), param('scale', 'positive', 1), param('threshold', 'real', 0)],
    pdf: (x, [k, s, t]) => weibullPdf(x, k, s, t),
    cdf: (x, [k, s, t]) => weibullCdf(x, k, s, t),
    inv: (p, [k, s, t]) => weibullInv(p, k, s, t),
    sampler: (random, [k, s, t]) => () => t + s * (-Math.log(random.next())) ** (1 / k),
  },
  gamma: {
    id: 'gamma',
    discrete: false,
    params: [param('shape', 'positive', 2), param('scale', 'positive', 1), param('threshold', 'real', 0)],
    pdf: (x, [k, s, t]) => gammaPdf(x, k, s, t),
    cdf: (x, [k, s, t]) => gammaCdf(x, k, s, t),
    inv: (p, [k, s, t]) => gammaInv(p, k, s, t),
    sampler: (random, [k, s, t]) => {
      const g = positiveGamma(random, k)
      return () => t + s * g()
    },
  },
  beta: {
    id: 'beta',
    discrete: false,
    params: [param('a', 'positive', 2), param('b', 'positive', 2)],
    pdf: (x, [a, b]) => betaPdf(x, a, b),
    cdf: (x, [a, b]) => betaCdf(x, a, b),
    inv: (p, [a, b]) => betaInv(p, a, b),
    sampler: (random, [a, b]) => {
      const [x, y] = [positiveGamma(random, a), positiveGamma(random, b)]
      return () => {
        const gx = x()
        return gx / (gx + y())
      }
    },
  },
  uniform: {
    id: 'uniform',
    discrete: false,
    params: [param('lower', 'real', 0), param('upper', 'real', 1)],
    consistent: ([lower, upper]) => lower < upper && Number.isFinite(upper - lower),
    pdf: (x, [a, b]) => uniformPdf(x, a, b),
    cdf: (x, [a, b]) => uniformCdf(x, a, b),
    inv: (p, [a, b]) => uniformInv(p, a, b),
    sampler: (random, [a, b]) => () => a + random.next() * (b - a),
  },
  t: {
    id: 't',
    discrete: false,
    params: [param('df', 'positive', 10)],
    pdf: (x, [df]) => tPdf(x, df),
    cdf: (x, [df]) => tCdf(x, df),
    inv: (p, [df]) => tInv(p, df),
    sampler: (random, [df]) => {
      const z = normalSampler(random)
      const g = positiveGamma(random, df / 2)
      return () => z() / Math.sqrt((2 * g()) / df)
    },
  },
  chisquare: {
    id: 'chisquare',
    discrete: false,
    params: [param('df', 'positive', 5)],
    pdf: (x, [df]) => chiSquarePdf(x, df),
    cdf: (x, [df]) => chiSquareCdf(x, df),
    inv: (p, [df]) => chiSquareInv(p, df),
    sampler: (random, [df]) => {
      const g = positiveGamma(random, df / 2)
      return () => 2 * g()
    },
  },
  f: {
    id: 'f',
    discrete: false,
    params: [param('df1', 'positive', 5), param('df2', 'positive', 10)],
    pdf: (x, [a, b]) => fPdf(x, a, b),
    cdf: (x, [a, b]) => fCdf(x, a, b),
    inv: (p, [a, b]) => fInv(p, a, b),
    sampler: (random, [a, b]) => {
      const [x, y] = [positiveGamma(random, a / 2), positiveGamma(random, b / 2)]
      return () => x() / a / (y() / b)
    },
  },
  binomial: {
    id: 'binomial',
    discrete: true,
    params: [param('trials', 'count', 10), param('probability', 'probability', 0.5)],
    pdf: (x, [n, p]) => binomialPdf(x, n, p),
    cdf: (x, [n, p]) => binomialCdf(x, n, p),
    inv: (q, [n, p]) => binomialInv(q, n, p),
    sampler: (random, [n, p]) => {
      if (p === 0) return () => 0
      if (p === 1) return () => n
      const mode = Math.min(Math.floor((n + 1) * p), n)
      const odds = p / (1 - p)
      return discreteSampler(
        random,
        mode,
        binomialPdf(mode, n, p) as number,
        binomialCdf(mode, n, p) as number,
        0,
        n,
        (k) => ((n - k) / (k + 1)) * odds,
        (k) => k / (n - k + 1) / odds,
      )
    },
  },
  poisson: {
    id: 'poisson',
    discrete: true,
    params: [param('mean', 'positive', 1)],
    pdf: (x, [m]) => poissonPdf(x, m),
    cdf: (x, [m]) => poissonCdf(x, m),
    inv: (p, [m]) => poissonInv(p, m),
    sampler: (random, [m]) => {
      const mode = Math.floor(m)
      return discreteSampler(
        random,
        mode,
        poissonPdf(mode, m) as number,
        poissonCdf(mode, m) as number,
        0,
        Infinity,
        (k) => m / (k + 1),
        (k) => k / m,
      )
    },
  },
  integer: {
    id: 'integer',
    discrete: true,
    params: [param('minimum', 'whole', 1), param('maximum', 'whole', 6)],
    consistent: ([minimum, maximum]) => minimum <= maximum,
    pdf: (x, [a, b]) => integerPdf(x, a, b),
    cdf: (x, [a, b]) => integerCdf(x, a, b),
    inv: (p, [a, b]) => integerInv(p, a, b),
    sampler: (random, [a, b]) => () => a + Math.floor(random.next() * (b - a + 1)),
  },
}

const KIND_CHECKS: Record<ParameterKind, (value: number) => boolean> = {
  real: (value) => Number.isFinite(value),
  positive: (value) => value > 0 && Number.isFinite(value),
  probability: (value) => value >= 0 && value <= 1,
  count: (value) => Number.isSafeInteger(value) && value >= 0,
  whole: (value) => Number.isSafeInteger(value),
}

export const parameterAccepts = (kind: ParameterKind, value: number) => KIND_CHECKS[kind](value)

/** Whether every parameter is in range, each on its own and together. */
export function validParameters(spec: DistributionSpec, values: readonly number[]): boolean {
  if (values.length !== spec.params.length) return false
  if (!spec.params.every((p, i) => parameterAccepts(p.kind, values[i]))) return false
  return spec.consistent ? spec.consistent(values) : true
}

/** `count` values drawn from the distribution, or null for invalid parameters or ones too large to sample. */
export function randomValues(spec: DistributionSpec, values: readonly number[], random: Random, count: number): number[] | null {
  if (!validParameters(spec, values)) return null
  const draw = spec.sampler(random, values)
  if (!draw) return null
  return Array.from({ length: count }, draw)
}
