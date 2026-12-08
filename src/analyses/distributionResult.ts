// The results of Graph › Probability plot and Graph › Distribution plot, and the checks that a
// result read from a project file is whole. Kept apart from the scripts (./probabilityPlot.ts,
// ./distributionPlot.ts), so the app loads these checks without the Python.
import { isDistributionId, PARAMETER_COUNTS, type DistributionId } from '../data/distributionIds'
import { isCount, isNumber, isRecord, isStat } from './controlChartResult'
import type { PValue } from './normality'

// ---- Probability plot ----------------------------------------------------------------------

export const PLOT_DISTRIBUTIONS = ['normal', 'lognormal', 'exponential', 'weibull'] as const
export type PlotDistribution = (typeof PLOT_DISTRIBUTIONS)[number]

export interface FittedPercentile {
  percent: number
  value: number
  lower: number | null
  upper: number | null
}

export interface ProbabilityPlotColumn {
  name: string
  /** Decimals of the data; estimates show two more. */
  decimals: number
  n: number
  missing: number
  /** Why there is no fit: a value not above 0 (lognormal, exponential, Weibull), or too few distinct values. */
  problem: 'nonpositive' | 'few' | null
  /** Normal: mean, standard deviation. Lognormal: location, scale. Exponential: scale. Weibull: shape, scale. */
  params: number[]
  ad: number | null
  /** For the normal and lognormal only. */
  p: PValue | null
  sorted: number[]
  percent: number[]
  /** The fitted percentiles and their confidence limits across the plot, by percent. */
  line: { percent: number[]; fit: number[]; lower: (number | null)[]; upper: (number | null)[] } | null
  percentiles: FittedPercentile[]
}

export interface ProbabilityPlotResult {
  kind: 'probability-plot'
  distribution: PlotDistribution
  level: number | null
  columns: ProbabilityPlotColumn[]
}

const PARAM_COUNT: Record<PlotDistribution, number> = { normal: 2, lognormal: 2, exponential: 1, weibull: 2 }
const isNumbers = (value: unknown, length?: number): value is number[] => Array.isArray(value) && value.every(isNumber) && (length === undefined || value.length === length)
const isStats = (value: unknown, length: number): value is (number | null)[] => Array.isArray(value) && value.length === length && value.every(isStat)
export const isBound = (value: unknown): value is '<' | '>' | null => value === null || value === '<' || value === '>'
export const isProblem = (value: unknown): value is ProbabilityPlotColumn['problem'] => value === null || value === 'nonpositive' || value === 'few'

function isLine(value: unknown): value is NonNullable<ProbabilityPlotColumn['line']> {
  if (!isRecord(value) || !isNumbers(value.percent)) return false
  const length = value.percent.length
  return isNumbers(value.fit, length) && isStats(value.lower, length) && isStats(value.upper, length)
}

const isPercentile = (value: unknown): value is FittedPercentile =>
  isRecord(value) && isNumber(value.percent) && isNumber(value.value) && isStat(value.lower) && isStat(value.upper)

function isColumn(value: unknown, distribution: PlotDistribution): value is ProbabilityPlotColumn {
  if (!isRecord(value)) return false
  const { name, decimals, n, missing, problem, params, ad, p, sorted, percent, line, percentiles } = value
  if (typeof name !== 'string' || !isCount(decimals) || decimals > 10 || !isCount(n) || !isCount(missing) || !isProblem(problem)) return false
  if (!isNumbers(sorted, n) || !isNumbers(percent, n) || !isStat(ad) || !Array.isArray(percentiles) || !percentiles.every(isPercentile)) return false
  if (p !== null && !(isRecord(p) && isNumber(p.value) && isBound(p.bound))) return false
  if (problem !== null) return line === null && Array.isArray(params) && params.length === 0
  return isNumbers(params, PARAM_COUNT[distribution]) && isLine(line)
}

/** Whether a value read from a project file is a complete probability plot result. */
export function isProbabilityPlotResult(value: unknown): value is ProbabilityPlotResult {
  if (!isRecord(value) || value.kind !== 'probability-plot') return false
  const { distribution, level, columns } = value
  if (!(PLOT_DISTRIBUTIONS as readonly unknown[]).includes(distribution)) return false
  if (level !== null && !(isNumber(level) && level > 0 && level < 100)) return false
  return Array.isArray(columns) && columns.every((column) => isColumn(column, distribution as PlotDistribution))
}

// ---- Distribution plot ---------------------------------------------------------------------

export const SHADE_AREAS = ['right', 'left', 'both', 'middle'] as const
export type ShadeArea = (typeof SHADE_AREAS)[number]

export interface PlottedDistribution {
  id: DistributionId
  values: number[]
}

export interface ShadeSettings {
  by: 'x' | 'probability'
  area: ShadeArea
  /**
   * By x: one value for a tail, two (in order) for both tails or the middle. By probability: the
   * area's probability; both tails split it evenly, the middle is centered.
   */
  values: number[]
}

export interface DistributionPlotSettings {
  distributions: PlottedDistribution[]
  /** Only with a single distribution. */
  shade: ShadeSettings | null
}

export interface DistributionCurve extends PlottedDistribution {
  discrete: boolean
  /** Points of the density, or every count with its probability; null where the density is infinite. */
  x: number[]
  y: (number | null)[]
  mean: number | null
  sd: number | null
}

export interface DistributionShade extends ShadeSettings {
  /** Where the area starts and ends: one cut for a tail, two for both tails or the middle. */
  cuts: number[]
  /** The probability of the whole shaded area, and of each piece (left tail, right tail) for both tails. */
  probability: number
  pieces: number[]
}

export interface DistributionPlotResult {
  kind: 'distribution-plot'
  curves: DistributionCurve[]
  shade: DistributionShade | null
}

function isCurve(value: unknown): value is DistributionCurve {
  if (!isRecord(value) || !isDistributionId(value.id) || !isNumbers(value.values) || typeof value.discrete !== 'boolean') return false
  // As many values as the distribution has parameters: the view writes each one out.
  if (value.values.length !== PARAMETER_COUNTS[value.id]) return false
  const { x, y, mean, sd } = value
  return isNumbers(x) && Array.isArray(y) && y.length === x.length && y.every(isStat) && isStat(mean) && isStat(sd) && x.length > 0
}

function isShade(value: unknown): value is DistributionShade {
  if (!isRecord(value)) return false
  const { by, area, values, cuts, probability, pieces } = value
  return (
    (by === 'x' || by === 'probability') &&
    (SHADE_AREAS as readonly unknown[]).includes(area) &&
    isNumbers(values) &&
    isNumbers(cuts) &&
    (cuts.length === 1 || cuts.length === 2) &&
    isNumber(probability) &&
    isNumbers(pieces)
  )
}

/** Whether a value read from a project file is a complete distribution plot. */
export function isDistributionPlotResult(value: unknown): value is DistributionPlotResult {
  if (!isRecord(value) || value.kind !== 'distribution-plot') return false
  const { curves, shade } = value
  return Array.isArray(curves) && curves.length >= 1 && curves.length <= 4 && curves.every(isCurve) && (shade === null || isShade(shade))
}
