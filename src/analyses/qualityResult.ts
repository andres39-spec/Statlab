// The results of Stat › Quality Tools' run chart, Pareto chart, cause-and-effect diagram and
// chunky-data check, and the checks that a result read back from a project file has the right
// shape. Kept apart from the script builders so that opening a saved result does not load their
// Python.
import { isCount, isNumber, isRecord, isStat, isStats, isText } from './controlChartResult'

// ----------------------------------------------------------------------------------------------
// Run chart

/** Runs above and below the median; a point on the median counts as below it. */
export interface RunsAbout {
  runs: number
  expected: number
  /** Points above the median, and on or below it. */
  above: number
  below: number
  /** Points exactly on the median. */
  onMedian: number
  /** The longest run, in points, and where it starts and ends (point positions, counting from 0). */
  longest: number
  first: number
  last: number
  /** Null when the test cannot be made, such as with no point above the median. */
  z: number | null
  clustering: number | null
  mixtures: number | null
}

/** Runs up and runs down; a step to an equal value counts as part of a run down. */
export interface RunsUpDown {
  runs: number
  expected: number
  /** Steps between equal neighbours. */
  flat: number
  longest: number
  first: number
  last: number
  z: number | null
  trends: number | null
  oscillation: number | null
}

export interface RunChartRow {
  name: string
  decimals: number
  /** Observations and missing values. */
  n: number
  missing: number
  /** Whether each point stands for a subgroup of several values (its mean or median). */
  grouped: boolean
  /** Under each point: subgroup IDs, or null for 1, 2, 3… */
  labels: string[] | null
  /** The worksheet rows each point comes from, first and last. */
  rows: [number, number][]
  points: (number | null)[]
  /** Each subgroup's values, drawn as small marks behind the points; null for single values. */
  observations: (number | null)[][] | null
  median: number | null
  about: RunsAbout | null
  updown: RunsUpDown | null
}

export type RunChartPlot = 'mean' | 'median'

export interface RunChartResult {
  kind: 'run-chart'
  plot: RunChartPlot
  rows: RunChartRow[]
}

// ----------------------------------------------------------------------------------------------
// Pareto chart

export interface ParetoBar {
  /** The category; null for Other, which holds `combined` categories. */
  label: string | null
  count: number
  percent: number | null
  cumulative: number | null
  combined: number
}

export interface ParetoGroup {
  /** The By column's value; null without one. */
  name: string | null
  total: number
  /** Rows left out: no category, or a missing or negative frequency. */
  missing: number
  bars: ParetoBar[]
}

export interface ParetoResult {
  kind: 'pareto'
  defects: string
  frequencies: string | null
  by: string | null
  /** Categories after the cumulative percent passes this go into Other; null never combines. */
  combine: number | null
  /** Decimals of the frequencies (0 for counts). */
  decimals: number
  /** Rows without a By value, left out. */
  missingBy: number
  groups: ParetoGroup[]
}

// ----------------------------------------------------------------------------------------------
// Chunky-data check

export const CHUNKY_VERDICTS = ['adequate', 'borderline', 'chunky', 'severe'] as const
export type ChunkyVerdict = (typeof CHUNKY_VERDICTS)[number]

/** The range chart's limits for one subgroup size, and the possible ranges within them. */
export interface ChunkyLimits {
  /** Subgroup size (2 for moving ranges). */
  n: number
  ranges: number
  zeros: number
  center: number | null
  ucl: number | null
  /** Null where the chart has no lower limit (subgroups of up to 6). */
  lcl: number | null
  /** Multiples of the increment, zero included, within the limits. */
  values: number
  verdict: ChunkyVerdict
}

export interface ChunkyRow {
  name: string
  decimals: number
  n: number
  missing: number
  /** Moving ranges of single values, rather than subgroup ranges. */
  individual: boolean
  increment: number | null
  /** Whether the increment was typed in the dialog rather than found in the data. */
  given: boolean
  /** Different values among the data. */
  distinct: number
  /** σ within subgroups from the average range. */
  sigma: number | null
  labels: string[] | null
  rows: [number, number][]
  /** The chart, point by point. */
  ranges: (number | null)[]
  center: (number | null)[]
  ucl: (number | null)[]
  lcl: (number | null)[]
  limits: ChunkyLimits[]
}

export interface ChunkyResult {
  kind: 'chunky'
  rows: ChunkyRow[]
}

// ----------------------------------------------------------------------------------------------
// Cause-and-effect diagram

export interface CauseEffectBranch {
  label: string
  causes: string[]
}

export interface CauseEffectResult {
  kind: 'cause-effect'
  /** The problem at the head of the diagram; empty when none was typed. */
  effect: string
  branches: CauseEffectBranch[]
}

// ----------------------------------------------------------------------------------------------
// Checks

const isPosition = (value: unknown, length: number): value is number => isCount(value) && value < length
const isRows = (value: unknown): value is [number, number][] => Array.isArray(value) && value.every((pair) => Array.isArray(pair) && pair.length === 2 && pair.every(isCount))
const isLabels = (value: unknown, length: number) => value === null || (Array.isArray(value) && value.length === length && value.every(isText))
const isProbability = (value: unknown) => value === null || (isNumber(value) && value >= 0 && value <= 1)
const isBase = (row: Record<string, unknown>) => isText(row.name) && isCount(row.decimals) && (row.decimals as number) <= 10 && isCount(row.n) && isCount(row.missing)

function isRunsAbout(value: unknown, length: number): value is RunsAbout {
  if (!isRecord(value)) return false
  const { runs, expected, above, below, onMedian, longest, first, last, z, clustering, mixtures } = value
  return [runs, above, below, onMedian, longest].every(isCount) && isNumber(expected) && isPosition(first, length) && isPosition(last, length) && isStat(z) && isProbability(clustering) && isProbability(mixtures)
}

function isRunsUpDown(value: unknown, length: number): value is RunsUpDown {
  if (!isRecord(value)) return false
  const { runs, expected, flat, longest, first, last, z, trends, oscillation } = value
  return [runs, flat, longest].every(isCount) && isNumber(expected) && isPosition(first, length) && isPosition(last, length) && isStat(z) && isProbability(trends) && isProbability(oscillation)
}

function isRunChartRow(value: unknown): value is RunChartRow {
  if (!isRecord(value) || !isBase(value) || typeof value.grouped !== 'boolean' || !isRows(value.rows)) return false
  const length = value.rows.length
  if (!isLabels(value.labels, length) || !isStats(value.points, length) || !isStat(value.median)) return false
  if (!(value.observations === null || (Array.isArray(value.observations) && value.observations.length === length && value.observations.every((group) => Array.isArray(group) && group.every(isStat))))) return false
  return (value.about === null || isRunsAbout(value.about, length)) && (value.updown === null || isRunsUpDown(value.updown, length))
}

export function isRunChartResult(value: unknown): value is RunChartResult {
  return isRecord(value) && value.kind === 'run-chart' && (value.plot === 'mean' || value.plot === 'median') && Array.isArray(value.rows) && value.rows.every(isRunChartRow)
}

function isParetoBar(value: unknown): value is ParetoBar {
  return isRecord(value) && (value.label === null || isText(value.label)) && isNumber(value.count) && isStat(value.percent) && isStat(value.cumulative) && isCount(value.combined)
}

function isParetoGroup(value: unknown): value is ParetoGroup {
  return isRecord(value) && (value.name === null || isText(value.name)) && isNumber(value.total) && isCount(value.missing) && Array.isArray(value.bars) && value.bars.every(isParetoBar)
}

export function isParetoResult(value: unknown): value is ParetoResult {
  if (!isRecord(value) || value.kind !== 'pareto' || !isText(value.defects)) return false
  if (!(value.frequencies === null || isText(value.frequencies)) || !(value.by === null || isText(value.by))) return false
  if (!(value.combine === null || (isNumber(value.combine) && value.combine > 0 && value.combine <= 100))) return false
  return isCount(value.decimals) && (value.decimals as number) <= 10 && isCount(value.missingBy) && Array.isArray(value.groups) && value.groups.every(isParetoGroup)
}

function isChunkyLimits(value: unknown): value is ChunkyLimits {
  if (!isRecord(value)) return false
  return isCount(value.n) && (value.n as number) >= 2 && isCount(value.ranges) && isCount(value.zeros) && isStat(value.center) && isStat(value.ucl) && isStat(value.lcl) && isCount(value.values) && (CHUNKY_VERDICTS as readonly unknown[]).includes(value.verdict)
}

function isChunkyRow(value: unknown): value is ChunkyRow {
  if (!isRecord(value) || !isBase(value) || typeof value.individual !== 'boolean' || typeof value.given !== 'boolean' || !isRows(value.rows)) return false
  const length = value.rows.length
  if (!isStat(value.increment) || !isCount(value.distinct) || !isStat(value.sigma) || !isLabels(value.labels, length)) return false
  if (![value.ranges, value.center, value.ucl, value.lcl].every((list) => isStats(list, length))) return false
  return Array.isArray(value.limits) && value.limits.every(isChunkyLimits)
}

export function isChunkyResult(value: unknown): value is ChunkyResult {
  return isRecord(value) && value.kind === 'chunky' && Array.isArray(value.rows) && value.rows.every(isChunkyRow)
}

export function isCauseEffectResult(value: unknown): value is CauseEffectResult {
  if (!isRecord(value) || value.kind !== 'cause-effect' || !isText(value.effect) || !Array.isArray(value.branches)) return false
  return value.branches.every((branch) => isRecord(branch) && isText(branch.label) && Array.isArray(branch.causes) && branch.causes.every(isText))
}
