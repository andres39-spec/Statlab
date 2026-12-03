// The statistics behind the interactive demos in the Learn articles (src/site/demos.ts): a seeded
// random number generator, so a page built on the server and redrawn in the browser shows the
// same data, and the models each demo recomputes when a slider moves. Pure functions, no DOM.
import { normalCdf } from '../data/distributions.ts'

// ---- Random numbers ------------------------------------------------------------------------------

/**
 * Mulberry32 (Tommy Ettinger, public domain): a small 32-bit generator. The same seed gives the
 * same numbers in Node and in every browser, since it only uses 32-bit integer arithmetic.
 * Returns numbers in [0, 1).
 */
export function createRandom(seed: number): () => number {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

/** `count` standard normal numbers from the seed (Box–Muller, both values of each pair). */
export function normalDeviates(seed: number, count: number): number[] {
  const random = createRandom(seed)
  const out: number[] = []
  while (out.length < count) {
    const radius = Math.sqrt(-2 * Math.log(1 - random()))
    const angle = 2 * Math.PI * random()
    out.push(radius * Math.cos(angle), radius * Math.sin(angle))
  }
  return out.slice(0, count)
}

// ---- Descriptive statistics ----------------------------------------------------------------------

export const mean = (values: readonly number[]) => values.reduce((s, v) => s + v, 0) / values.length

/** Sample standard deviation (n − 1 denominator). */
export function standardDeviation(values: readonly number[]): number {
  const m = mean(values)
  return Math.sqrt(values.reduce((s, v) => s + (v - m) ** 2, 0) / (values.length - 1))
}

/** Adjusted Fisher–Pearson sample skewness, G1 = n / ((n − 1)(n − 2)) Σ((x − x̄)/s)³. */
export function skewness(values: readonly number[]): number {
  const n = values.length
  const m = mean(values)
  const s = standardDeviation(values)
  if (n < 3 || !(s > 0)) return 0
  return (n / ((n - 1) * (n - 2))) * values.reduce((sum, v) => sum + ((v - m) / s) ** 3, 0)
}

export function pearson(x: readonly number[], y: readonly number[]): number {
  const mx = mean(x)
  const my = mean(y)
  let sxy = 0
  let sxx = 0
  let syy = 0
  x.forEach((xi, i) => {
    sxy += (xi - mx) * (y[i] - my)
    sxx += (xi - mx) ** 2
    syy += (y[i] - my) ** 2
  })
  return sxy / Math.sqrt(sxx * syy)
}

export function leastSquares(x: readonly number[], y: readonly number[]): { intercept: number; slope: number } {
  const mx = mean(x)
  const my = mean(y)
  let sxy = 0
  let sxx = 0
  x.forEach((xi, i) => {
    sxy += (xi - mx) * (y[i] - my)
    sxx += (xi - mx) ** 2
  })
  const slope = sxy / sxx
  return { intercept: my - slope * mx, slope }
}

// ---- Control charts ------------------------------------------------------------------------------

/**
 * Control chart constants for subgroups of n = 2 to 10, as published (Montgomery, Introduction to
 * Statistical Quality Control, Appendix VI; NIST/SEMATECH e-Handbook, section 6.3.2).
 * d2 relates the average range to σ (σ̂ = R̄/d2); A2 = 3/(d2√n) places the Xbar limits at X̄̄ ± A2R̄.
 */
export const D2: Readonly<Record<number, number>> = { 2: 1.128, 3: 1.693, 4: 2.059, 5: 2.326, 6: 2.534, 7: 2.704, 8: 2.847, 9: 2.97, 10: 3.078 }
export const A2: Readonly<Record<number, number>> = { 2: 1.88, 3: 1.023, 4: 0.729, 5: 0.577, 6: 0.483, 7: 0.419, 8: 0.373, 9: 0.337, 10: 0.308 }

export interface Limits {
  center: number
  ucl: number
  lcl: number
  /** The estimate of σ the limits use. */
  sigma: number
}

/** Individuals chart limits: X̄ ± 3σ̂, with σ̂ = MR̄/d2 from moving ranges of length 2 (d2 = 1.128). */
export function individualsLimits(values: readonly number[]): Limits & { mrBar: number } {
  const center = mean(values)
  const mrBar = mean(values.slice(1).map((v, i) => Math.abs(v - values[i])))
  const sigma = mrBar / D2[2]
  return { center, mrBar, sigma, ucl: center + 3 * sigma, lcl: center - 3 * sigma }
}

/** Test 1: the points (0-based) beyond a control limit. */
export function test1(values: readonly number[], ucl: number, lcl: number): number[] {
  return values.flatMap((v, i) => (v > ucl || v < lcl ? [i] : []))
}

/**
 * Test 2: `run` (9) points in a row on one side of the center line. Flags the 9th point of the
 * run and every later point while it lasts. A point on the center line is on neither side.
 */
export function test2(values: readonly number[], center: number, run = 9): number[] {
  const flagged: number[] = []
  let side = 0
  let length = 0
  values.forEach((v, i) => {
    const s = Math.sign(v - center)
    length = s !== 0 && s === side ? length + 1 : s === 0 ? 0 : 1
    side = s
    if (length >= run) flagged.push(i)
  })
  return flagged
}

/**
 * Test 3: `run` (6) points in a row, all increasing or all decreasing, that is 5 rises or 5 falls
 * in a row. Flags the 6th point of the trend and every later point while it lasts. Equal
 * neighbours break the trend.
 */
export function test3(values: readonly number[], run = 6): number[] {
  const flagged: number[] = []
  let direction = 0
  let steps = 0
  for (let i = 1; i < values.length; i++) {
    const d = Math.sign(values[i] - values[i - 1])
    steps = d !== 0 && d === direction ? steps + 1 : d === 0 ? 0 : 1
    direction = d
    if (steps >= run - 1) flagged.push(i)
  }
  return flagged
}

export type TestNumber = 1 | 2 | 3

export interface Signal {
  test: TestNumber
  /** 0-based indexes of the flagged points. */
  points: number[]
}

/** The tests that fire (1, 2 and 3, in that order), each with its flagged points. */
export function specialCauses(values: readonly number[], center: number, ucl: number, lcl: number): Signal[] {
  const all: Signal[] = [
    { test: 1, points: test1(values, ucl, lcl) },
    { test: 2, points: test2(values, center) },
    { test: 3, points: test3(values) },
  ]
  return all.filter((signal) => signal.points.length > 0)
}

// ---- control-shift: an individuals chart, then a change in the process ---------------------------

export const SHIFT_BASELINE = 25
export const SHIFT_NEW = 25

export interface ShiftSettings {
  mean: number
  sigma: number
  seed: number
}

export interface ShiftChange {
  /** Shift of the mean, in σ. */
  shift: number
  /** Multiplies σ. */
  spread: number
  /** Added to the mean at every new point, in σ. */
  drift: number
}

/**
 * 25 baseline points from the stable process set the limits; the 25 new points have their mean
 * moved by `shift` σ plus `drift` σ per point, and their noise scaled by `spread`. The noise is
 * the same draws whatever the change, so moving a slider moves the points smoothly.
 */
export function controlShift(settings: ShiftSettings, change: ShiftChange): { values: number[]; limits: Limits & { mrBar: number }; signals: Signal[] } {
  const z = normalDeviates(settings.seed, SHIFT_BASELINE + SHIFT_NEW)
  const values = z.map((zi, i) => {
    if (i < SHIFT_BASELINE) return settings.mean + settings.sigma * zi
    const k = i - SHIFT_BASELINE + 1
    return settings.mean + settings.sigma * (change.shift + change.drift * k + change.spread * zi)
  })
  const limits = individualsLimits(values.slice(0, SHIFT_BASELINE))
  return { values, limits, signals: specialCauses(values, limits.center, limits.ucl, limits.lcl) }
}

// ---- xbar-subgroup: an Xbar chart for subgroups of n = 2 to 10 -----------------------------------

export const XBAR_BASELINE = 20
export const XBAR_AFTER = 10
export const XBAR_MAX_N = 10

export interface XbarSettings {
  mean: number
  sigma: number
  /** Shift of the mean after the baseline subgroups, in σ. */
  shift: number
  seed: number
}

export interface XbarModel {
  means: number[]
  ranges: number[]
  center: number
  ucl: number
  lcl: number
  rBar: number
  /** R̄/d2 */
  sigmaHat: number
  /** 0-based subgroups beyond the limits (Test 1). */
  beyond: number[]
  /** How many of the subgroups after the shift fall beyond the limits. */
  detected: number
}

/**
 * 20 baseline subgroups set the limits (X̄̄ ± A2R̄); 10 more come after the mean shifts. Every
 * subgroup draws from the same row of 10 numbers, so a larger n adds measurements to it.
 */
export function xbarSubgroups(settings: XbarSettings, n: number): XbarModel {
  const z = normalDeviates(settings.seed, (XBAR_BASELINE + XBAR_AFTER) * XBAR_MAX_N)
  const groups = Array.from({ length: XBAR_BASELINE + XBAR_AFTER }, (_, i) =>
    z.slice(i * XBAR_MAX_N, i * XBAR_MAX_N + n).map((zi) => settings.mean + settings.sigma * (zi + (i >= XBAR_BASELINE ? settings.shift : 0))),
  )
  const means = groups.map((g) => mean(g))
  const ranges = groups.map((g) => Math.max(...g) - Math.min(...g))
  const center = mean(means.slice(0, XBAR_BASELINE))
  const rBar = mean(ranges.slice(0, XBAR_BASELINE))
  const ucl = center + A2[n] * rBar
  const lcl = center - A2[n] * rBar
  const beyond = test1(means, ucl, lcl)
  return { means, ranges, center, ucl, lcl, rBar, sigmaHat: rBar / D2[n], beyond, detected: beyond.filter((i) => i >= XBAR_BASELINE).length }
}

/**
 * The chance that one subgroup mean falls beyond 3-sigma limits after the mean shifts by `shift` σ:
 * Φ(δ√n − 3) + Φ(−3 − δ√n). One over it is the average run length.
 */
export function detectionChance(shift: number, n: number): number {
  const d = shift * Math.sqrt(n)
  return normalCdf(d - 3)! + normalCdf(-3 - d)!
}

// ---- capability ---------------------------------------------------------------------------------

export interface Capability {
  cp: number
  cpk: number
  cpl: number
  cpu: number
  /** Expected parts per million below the LSL and above the USL, from the normal model. */
  ppmBelow: number
  ppmAbove: number
  ppm: number
}

/**
 * Capability indices for a normal process with this mean and σ. With the process σ these are Cp
 * and Cpk; with the overall standard deviation of a sample, Pp and Ppk.
 */
export function capability({ lsl, usl, mean: mu, sigma }: { lsl: number; usl: number; mean: number; sigma: number }): Capability {
  const cpl = (mu - lsl) / (3 * sigma)
  const cpu = (usl - mu) / (3 * sigma)
  const ppmBelow = normalCdf(lsl, mu, sigma)! * 1e6
  const ppmAbove = normalCdf(-usl, -mu, sigma)! * 1e6
  return { cp: (usl - lsl) / (6 * sigma), cpk: Math.min(cpl, cpu), cpl, cpu, ppmBelow, ppmAbove, ppm: ppmBelow + ppmAbove }
}

// ---- normal-area --------------------------------------------------------------------------------

/** P(a ≤ X ≤ b) for X ~ N(mean, sd²), with the bounds in either order. */
export function normalArea(mu: number, sd: number, a: number, b: number): number {
  const lo = Math.min(a, b)
  const hi = Math.max(a, b)
  // In the upper half, subtract upper tails, which keep their precision.
  if (lo > mu) return normalCdf(-lo, -mu, sd)! - normalCdf(-hi, -mu, sd)!
  return normalCdf(hi, mu, sd)! - normalCdf(lo, mu, sd)!
}

// ---- sample-means -------------------------------------------------------------------------------

/** `rows` samples of `cols` draws each from an exponential population with this mean (σ = mean). */
export function exponentialDraws(seed: number, populationMean: number, rows: number, cols: number): number[][] {
  const random = createRandom(seed)
  return Array.from({ length: rows }, () => Array.from({ length: cols }, () => -populationMean * Math.log(1 - random())))
}

/** The mean of the first n draws of each sample. */
export function sampleMeans(draws: readonly (readonly number[])[], n: number): number[] {
  return draws.map((row) => mean(row.slice(0, n)))
}

// ---- correlation --------------------------------------------------------------------------------

const standardize = (values: readonly number[]) => {
  const m = mean(values)
  const s = standardDeviation(values)
  return values.map((v) => (v - m) / s)
}

/**
 * `count` standardized pairs whose sample correlation is exactly r: x is fixed by the seed, and
 * y = r·x + √(1 − r²)·e, where e is noise made uncorrelated with x and scaled to standard deviation 1.
 */
export function correlatedPairs(seed: number, count: number, r: number): { x: number[]; y: number[] } {
  const z = normalDeviates(seed, 2 * count)
  const x = standardize(z.slice(0, count))
  const noise = z.slice(count)
  const noiseMean = mean(noise)
  const centered = noise.map((v) => v - noiseMean)
  const b = centered.reduce((s, v, i) => s + v * x[i], 0) / x.reduce((s, v) => s + v * v, 0)
  const e = standardize(centered.map((v, i) => v - b * x[i]))
  const k = Math.sqrt(1 - r * r)
  return { x, y: x.map((xi, i) => r * xi + k * e[i]) }
}
