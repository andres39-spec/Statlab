/**
 * Probability distributions for the formula language: the normal, t, chi-square
 * and F distributions (density, cumulative probability and inverse) and the
 * binomial and Poisson distributions (probability and cumulative probability).
 *
 * Everything rests on two special functions computed to near machine precision:
 * the regularized incomplete gamma function (series and Lentz continued
 * fraction) and the regularized incomplete beta function (Lentz continued
 * fraction), as in Press et al., Numerical Recipes, 3rd ed., sections 6.2 and 6.4.
 * Each tail is computed directly rather than as 1 minus the other, and inverses
 * solve in the smaller tail, so small probabilities keep their precision.
 *
 * Invalid parameters give null, which the formula language shows as missing.
 * Tests check every function against 40-digit references (mpmath, checked
 * against SciPy) and the NIST/SEMATECH e-Handbook tables.
 */

const EPS = 1e-16
const TINY = 1e-300
const MAX_ITERATIONS = 10_000
const LOG_SQRT_2PI = 0.5 * Math.log(2 * Math.PI)

// ---- Special functions --------------------------------------------------------------

/** Lanczos coefficients (g = 7, n = 9): about 15 correct digits. */
const LANCZOS = [
  0.99999999999980993, 676.5203681218851, -1259.1392167224028, 771.32342877765313, -176.61502916214059, 12.507343278686905,
  -0.13857109526572012, 9.9843695780195716e-6, 1.5056327351493116e-7,
]

/** ln Γ(x) for x > 0. */
export function logGamma(x: number): number {
  if (x < 0.5) return Math.log(Math.PI / Math.sin(Math.PI * x)) - logGamma(1 - x)
  const z = x - 1
  let a = LANCZOS[0]
  for (let i = 1; i < LANCZOS.length; i++) a += LANCZOS[i] / (z + i)
  const t = z + 7.5
  return LOG_SQRT_2PI + (z + 0.5) * Math.log(t) - t + Math.log(a)
}

/** ln Γ(1/2) = ln √π exactly, for the normal distribution. */
const LOG_GAMMA_HALF = 0.5 * Math.log(Math.PI)
const lnGamma = (a: number) => (a === 0.5 ? LOG_GAMMA_HALF : logGamma(a))

/** Regularized incomplete gamma: the lower tail P(a, x), or the upper tail Q(a, x). */
function gammaRegularized(a: number, x: number, upper: boolean): number {
  if (x <= 0) return upper ? 1 : 0
  const front = Math.exp(-x + a * Math.log(x) - lnGamma(a))
  if (x < a + 1) {
    // Series for P.
    let term = 1 / a
    let total = term
    for (let n = 1; n < MAX_ITERATIONS; n++) {
      term *= x / (a + n)
      total += term
      if (Math.abs(term) < Math.abs(total) * EPS) break
    }
    const p = front * total
    return upper ? 1 - p : p
  }
  // Continued fraction for Q (modified Lentz).
  let b = x + 1 - a
  let c = 1 / TINY
  let d = 1 / b
  let h = d
  for (let i = 1; i < MAX_ITERATIONS; i++) {
    const an = -i * (i - a)
    b += 2
    d = an * d + b
    if (Math.abs(d) < TINY) d = TINY
    c = b + an / c
    if (Math.abs(c) < TINY) c = TINY
    d = 1 / d
    const step = d * c
    h *= step
    if (Math.abs(step - 1) < EPS) break
  }
  const q = front * h
  return upper ? q : 1 - q
}

/** Continued fraction for the incomplete beta function (modified Lentz). */
function betaFraction(a: number, b: number, x: number): number {
  const [qab, qap, qam] = [a + b, a + 1, a - 1]
  let c = 1
  let d = 1 - (qab * x) / qap
  if (Math.abs(d) < TINY) d = TINY
  d = 1 / d
  let h = d
  for (let m = 1; m < MAX_ITERATIONS; m++) {
    const m2 = 2 * m
    let aa = (m * (b - m) * x) / ((qam + m2) * (a + m2))
    d = 1 + aa * d
    if (Math.abs(d) < TINY) d = TINY
    c = 1 + aa / c
    if (Math.abs(c) < TINY) c = TINY
    d = 1 / d
    h *= d * c
    aa = (-(a + m) * (qab + m) * x) / ((a + m2) * (qap + m2))
    d = 1 + aa * d
    if (Math.abs(d) < TINY) d = TINY
    c = 1 + aa / c
    if (Math.abs(c) < TINY) c = TINY
    d = 1 / d
    const step = d * c
    h *= step
    if (Math.abs(step - 1) < EPS) break
  }
  return h
}

/**
 * Regularized incomplete beta I_x(a, b), or its complement 1 − I_x(a, b) when
 * `upper` is set. `y` is 1 − x, passed separately so it keeps full precision.
 */
function betaRegularized(a: number, b: number, x: number, y: number, upper: boolean): number {
  if (x <= 0) return upper ? 1 : 0
  if (y <= 0) return upper ? 0 : 1
  const front = Math.exp(lnGamma(a + b) - lnGamma(a) - lnGamma(b) + a * Math.log(x) + b * Math.log(y))
  if (x < (a + 1) / (a + b + 2)) {
    const lower = (front * betaFraction(a, b, x)) / a
    return upper ? 1 - lower : lower
  }
  const complement = (front * betaFraction(b, a, y)) / b
  return upper ? complement : 1 - complement
}

/**
 * Solve increasing(x) = target for x ≥ 0 by Newton steps kept inside a bracket,
 * with bisection when a step would leave it. `slope` is the derivative.
 */
function solve(increasing: (x: number) => number, slope: (x: number) => number, target: number, guess: number): number {
  let lo = 0
  let hi = Math.max(guess, 1)
  while (increasing(hi) < target) {
    lo = hi
    hi *= 2
    if (!Number.isFinite(hi)) return Infinity
  }
  let x = guess > lo && guess < hi ? guess : (lo + hi) / 2
  for (let i = 0; i < 400; i++) {
    const f = increasing(x) - target
    if (f === 0) return x
    if (f < 0) lo = x
    else hi = x
    const d = slope(x)
    let next = d > 0 && Number.isFinite(d) ? x - f / d : NaN
    if (!(next > lo && next < hi)) next = (lo + hi) / 2
    if (Math.abs(next - x) <= 4 * Number.EPSILON * Math.abs(next) || hi - lo <= 4 * Number.EPSILON * hi) return next
    x = next
  }
  return x
}

const isProbability = (p: number) => p >= 0 && p <= 1
const positive = (...values: number[]) => values.every((v) => v > 0 && Number.isFinite(v))

// ---- Normal --------------------------------------------------------------------------

/** Lower tail of the standard normal: Φ(z) = Q(1/2, z²/2) / 2 for z < 0. */
function phi(z: number): number {
  if (Number.isNaN(z)) return NaN
  const tail = 0.5 * gammaRegularized(0.5, (z * z) / 2, true)
  return z < 0 ? tail : 1 - tail
}

const standardPdf = (z: number) => Math.exp(-0.5 * z * z - LOG_SQRT_2PI)

export function normalPdf(x: number, mean = 0, sd = 1): number | null {
  if (!positive(sd)) return null
  return standardPdf((x - mean) / sd) / sd
}

export function normalCdf(x: number, mean = 0, sd = 1): number | null {
  if (!positive(sd)) return null
  return phi((x - mean) / sd)
}

/** Acklam's rational approximation to the normal quantile (relative error below 1.2e-9), as a starting point. */
function acklam(p: number): number {
  const a = [-39.69683028665376, 220.9460984245205, -275.9285104469687, 138.357751867269, -30.66479806614716, 2.506628277459239]
  const b = [-54.47609879822406, 161.5858368580409, -155.6989798598866, 66.80131188771972, -13.28068155288572]
  const c = [-0.007784894002430293, -0.3223964580411365, -2.400758277161838, -2.549732539343734, 4.374664141464968, 2.938163982698783]
  const d = [0.007784695709041462, 0.3224671290700398, 2.445134137142996, 3.754408661907416]
  if (p < 0.02425) {
    const q = Math.sqrt(-2 * Math.log(p))
    return (((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5]) / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1)
  }
  const q = p - 0.5
  const r = q * q
  return (
    ((((((a[0] * r + a[1]) * r + a[2]) * r + a[3]) * r + a[4]) * r + a[5]) * q) /
    (((((b[0] * r + b[1]) * r + b[2]) * r + b[3]) * r + b[4]) * r + 1)
  )
}

/** The standard normal quantile for p ≤ 1/2: Acklam's start, polished by Halley steps on the exact tail. */
function lowerQuantile(p: number): number {
  if (p === 0.5) return 0
  let z = acklam(p)
  for (let i = 0; i < 4; i++) {
    const e = phi(z) - p
    const u = e / standardPdf(z)
    const next = z - u / (1 + (z * u) / 2)
    if (next === z) break
    z = next
  }
  return z
}

export function normalInv(p: number, mean = 0, sd = 1): number | null {
  if (!positive(sd) || !(p > 0 && p < 1)) return null
  // Solve in the smaller tail: 1 − p is exact for p ≥ 1/2.
  const z = p <= 0.5 ? lowerQuantile(p) : -lowerQuantile(1 - p)
  return mean + sd * z
}

// ---- Student's t ---------------------------------------------------------------------

/** P(T > t) for t ≥ 0. */
function tUpper(t: number, df: number): number {
  const t2 = t * t
  return 0.5 * betaRegularized(df / 2, 0.5, df / (df + t2), t2 / (df + t2), false)
}

export function tPdf(x: number, df: number): number | null {
  if (!positive(df)) return null
  return Math.exp(logGamma((df + 1) / 2) - logGamma(df / 2) - 0.5 * Math.log(df * Math.PI) - ((df + 1) / 2) * Math.log1p((x * x) / df))
}

export function tCdf(x: number, df: number): number | null {
  if (!positive(df)) return null
  if (x === 0) return 0.5
  const tail = tUpper(Math.abs(x), df)
  return x < 0 ? tail : 1 - tail
}

export function tInv(p: number, df: number): number | null {
  if (!positive(df) || !(p > 0 && p < 1)) return null
  if (p === 0.5) return 0
  const q = p < 0.5 ? p : 1 - p
  // Find t ≥ 0 with P(T > t) = q: the upper tail falls as t grows.
  const t = solve(
    (x) => -tUpper(x, df),
    (x) => tPdf(x, df) as number,
    -q,
    Math.abs(lowerQuantile(q)),
  )
  return p < 0.5 ? -t : t
}

// ---- Chi-square ----------------------------------------------------------------------

export function chiSquarePdf(x: number, df: number): number | null {
  if (!positive(df)) return null
  if (x < 0) return 0
  if (x === 0) return df < 2 ? null : df === 2 ? 0.5 : 0
  const k = df / 2
  return Math.exp((k - 1) * Math.log(x) - x / 2 - k * Math.LN2 - logGamma(k))
}

export function chiSquareCdf(x: number, df: number): number | null {
  if (!positive(df)) return null
  return gammaRegularized(df / 2, Math.max(x, 0) / 2, false)
}

export function chiSquareInv(p: number, df: number): number | null {
  if (!positive(df) || !(p >= 0 && p < 1)) return null
  if (p === 0) return 0
  // Wilson–Hilferty for the starting point.
  const z = normalInv(p) as number
  const h = 2 / (9 * df)
  const guess = Math.max(df * (1 - h + z * Math.sqrt(h)) ** 3, 1e-8)
  const pdf = (x: number) => chiSquarePdf(x, df) ?? 0
  return p <= 0.5
    ? solve((x) => gammaRegularized(df / 2, x / 2, false), pdf, p, guess)
    : solve((x) => -gammaRegularized(df / 2, x / 2, true), pdf, -(1 - p), guess)
}

// ---- F -------------------------------------------------------------------------------

function fTail(x: number, d1: number, d2: number, upper: boolean): number {
  if (x <= 0) return upper ? 1 : 0
  const denominator = d1 * x + d2
  return betaRegularized(d1 / 2, d2 / 2, (d1 * x) / denominator, d2 / denominator, upper)
}

export function fPdf(x: number, d1: number, d2: number): number | null {
  if (!positive(d1, d2)) return null
  if (x < 0) return 0
  if (x === 0) return d1 < 2 ? null : d1 === 2 ? 1 : 0
  const denominator = d1 * x + d2
  const logBeta = logGamma(d1 / 2) + logGamma(d2 / 2) - logGamma((d1 + d2) / 2)
  return Math.exp((d1 / 2) * Math.log((d1 * x) / denominator) + (d2 / 2) * Math.log(d2 / denominator) - Math.log(x) - logBeta)
}

export function fCdf(x: number, d1: number, d2: number): number | null {
  if (!positive(d1, d2)) return null
  return fTail(x, d1, d2, false)
}

export function fInv(p: number, d1: number, d2: number): number | null {
  if (!positive(d1, d2) || !(p >= 0 && p < 1)) return null
  if (p === 0) return 0
  const pdf = (x: number) => fPdf(x, d1, d2) ?? 0
  return p <= 0.5
    ? solve((x) => fTail(x, d1, d2, false), pdf, p, 1)
    : solve((x) => -fTail(x, d1, d2, true), pdf, -(1 - p), 1)
}

// ---- Binomial and Poisson -----------------------------------------------------------

const isCount = (n: number) => Number.isInteger(n) && n >= 0

export function binomialPdf(k: number, n: number, p: number): number | null {
  if (!isCount(n) || !isProbability(p)) return null
  const j = Math.floor(k)
  if (j < 0 || j > n) return 0
  if (p === 0) return j === 0 ? 1 : 0
  if (p === 1) return j === n ? 1 : 0
  return Math.exp(logGamma(n + 1) - logGamma(j + 1) - logGamma(n - j + 1) + j * Math.log(p) + (n - j) * Math.log1p(-p))
}

export function binomialCdf(k: number, n: number, p: number): number | null {
  if (!isCount(n) || !isProbability(p)) return null
  const j = Math.floor(k)
  if (j < 0) return 0
  if (j >= n) return 1
  // P(X ≤ j) = I_{1−p}(n − j, j + 1).
  return betaRegularized(n - j, j + 1, 1 - p, p, false)
}

export function poissonPdf(k: number, mean: number): number | null {
  if (!(mean >= 0 && Number.isFinite(mean))) return null
  const j = Math.floor(k)
  if (j < 0) return 0
  if (mean === 0) return j === 0 ? 1 : 0
  return Math.exp(j * Math.log(mean) - mean - logGamma(j + 1))
}

export function poissonCdf(k: number, mean: number): number | null {
  if (!(mean >= 0 && Number.isFinite(mean))) return null
  const j = Math.floor(k)
  if (j < 0) return 0
  if (mean === 0) return 1
  // P(X ≤ j) = Q(j + 1, mean).
  return gammaRegularized(j + 1, mean, true)
}

// ---- Counting ------------------------------------------------------------------------

const toNumber = (n: bigint) => {
  const x = Number(n)
  return Number.isFinite(x) ? x : null
}

/** n!, exact to the nearest double; whole numbers only (n is rounded down, as in Excel). */
export function factorial(n: number): number | null {
  const m = Math.floor(n)
  if (!(m >= 0) || m > 170) return null
  let product = 1n
  for (let i = 2n; i <= BigInt(m); i++) product *= i
  return toNumber(product)
}

/** The number of ways to choose k of n, exact to the nearest double (n and k rounded down, as in Excel). */
export function combinations(n: number, k: number): number | null {
  const [m, j] = [Math.floor(n), Math.floor(k)]
  if (!(m >= 0) || !(j >= 0) || !Number.isFinite(m)) return null
  if (j > m) return 0
  const r = Math.min(j, m - j)
  if (r > 100_000) return null
  let result = 1n
  for (let i = 1; i <= r; i++) result = (result * BigInt(m - r + i)) / BigInt(i)
  return toNumber(result)
}

// ---- For the formula language --------------------------------------------------------

export interface DistributionFunction {
  /** Required arguments; the rest are optional with these defaults. */
  required: number
  defaults: readonly number[]
  fn: (...args: number[]) => number | null
}

const fixed = (required: number, fn: (...args: number[]) => number | null): DistributionFunction => ({ required, defaults: [], fn })
const normal = (fn: (x: number, mean?: number, sd?: number) => number | null): DistributionFunction => ({
  required: 1,
  defaults: [0, 1],
  fn: (x, mean, sd) => fn(x, mean, sd),
})

/** Formula names, as in NORMCDF(x, mean, sd). */
export const DISTRIBUTION_FUNCTIONS: Record<string, DistributionFunction> = {
  NORMPDF: normal(normalPdf),
  NORMCDF: normal(normalCdf),
  NORMINV: normal(normalInv),
  TPDF: fixed(2, tPdf),
  TCDF: fixed(2, tCdf),
  TINV: fixed(2, tInv),
  CHISQPDF: fixed(2, chiSquarePdf),
  CHISQCDF: fixed(2, chiSquareCdf),
  CHISQINV: fixed(2, chiSquareInv),
  FPDF: fixed(3, fPdf),
  FCDF: fixed(3, fCdf),
  FINV: fixed(3, fInv),
  BINOMPDF: fixed(3, binomialPdf),
  BINOMCDF: fixed(3, binomialCdf),
  POISSONPDF: fixed(2, poissonPdf),
  POISSONCDF: fixed(2, poissonCdf),
  FACT: fixed(1, factorial),
  COMBIN: fixed(2, combinations),
}
