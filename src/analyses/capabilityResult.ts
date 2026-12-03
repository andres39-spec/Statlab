// The results of Stat › Quality Tools › Capability analysis: the normal capability analysis and the
// capability summary, and the check that a result read back from a project file has the right
// shape. Kept apart from the script builder (capability.ts) so that opening a saved result does not
// load the Python.
import type { SubgroupSpec } from './controlData'
import { isControlRow, isCount, isNumber, isRecord, isStat, isText, TEST_K, type ControlChartRow, type ControlStatistic } from './controlChartResult'

export type CapabilityAnalysis = 'normal' | 'summary'

/** How σ within subgroups is estimated when subgroups have 2 or more values. */
export const SUBGROUP_METHODS = ['pooled', 'rbar', 'sbar'] as const
export type SubgroupMethod = (typeof SUBGROUP_METHODS)[number]
/** How σ within is estimated from single values, in time order (moving ranges of 2). */
export const INDIVIDUAL_METHODS = ['average-mr', 'median-mr', 'mssd'] as const
export type IndividualMethod = (typeof INDIVIDUAL_METHODS)[number]
export type WithinMethod = SubgroupMethod | IndividualMethod
const WITHIN_METHODS: readonly string[] = [...SUBGROUP_METHODS, ...INDIVIDUAL_METHODS]

/** The control charts a capability summary draws: Xbar-R up to subgroups of 8, Xbar-S above, I-MR for single values. */
export const SUMMARY_CHARTS = ['xbar-r', 'xbar-s', 'i-mr'] as const
export type SummaryChart = (typeof SUMMARY_CHARTS)[number]
export const SUMMARY_PANELS: Record<SummaryChart, readonly ControlStatistic[]> = { 'xbar-r': ['xbar', 'r'], 'xbar-s': ['xbar', 's'], 'i-mr': ['i', 'mr'] }

/** The capability summary plots this many of the latest subgroups (or values). */
export const LAST_SUBGROUPS = 25

export interface Confidence {
  level: number
  /** 'two': two-sided intervals; 'lower': lower bounds only. */
  sides: 'two' | 'lower'
}

export interface CapabilitySettings {
  analysis: CapabilityAnalysis
  /** 'column': the first of `columns`, in subgroups by `subgroup`; 'rows': one subgroup per row across `columns`. */
  layout: 'column' | 'rows'
  columns: number[]
  subgroup: SubgroupSpec
  lsl: number | null
  usl: number | null
  target: number | null
  subgroupMethod: SubgroupMethod
  individualMethod: IndividualMethod
  /** Divide by the unbiasing constants c4 (pooled standard deviation and Sbar) and c4' (MSSD). */
  unbiased: boolean
  /** Known values that replace the estimates: the mean for every index, σ for the within indices. */
  historical: { mean: number | null; sigma: number | null }
  /** The process spread in standard deviations (6 by default). */
  tolerance: number
  confidence: Confidence | null
  /** Add the benchmark Z values. */
  zValues: boolean
  /** Capability summary: tests for special causes on its control charts. */
  tests: number[]
}

export const INDEX_NAMES = ['Cp', 'CPL', 'CPU', 'Cpk', 'Pp', 'PPL', 'PPU', 'Ppk', 'Cpm'] as const
export type IndexName = (typeof INDEX_NAMES)[number]
export const INTERVAL_NAMES = ['Cp', 'Cpk', 'Pp', 'Ppk', 'Cpm'] as const
export type IntervalName = (typeof INTERVAL_NAMES)[number]

export interface Ppm {
  below: number | null
  above: number | null
  total: number | null
}

export interface ZValues {
  bench: number | null
  lsl: number | null
  usl: number | null
}

/** A p-value, or a bound when it lies beyond what the method can tell. */
export interface PBound {
  value: number
  bound: '<' | null
}

export interface CapabilitySummary {
  chart: SummaryChart
  tests: number[]
  /** The control charts, as Stat › Control Charts gives them (one stage). */
  row: ControlChartRow
  normality: { a2: number | null; p: PBound | null }
  /** The values in order, and the percent each is plotted at on the normal probability plot. */
  sorted: number[]
  percent: number[]
  /** The latest subgroups (or values): where they start, counting from 0, and their values. */
  last: { start: number; subgroups: number[][] }
}

export interface CapabilityResult {
  kind: 'capability'
  analysis: CapabilityAnalysis
  name: string
  decimals: number
  lsl: number | null
  usl: number | null
  target: number | null
  /** The method that estimated σ within (one for subgroups, or one for single values). */
  method: WithinMethod
  unbiased: boolean
  historical: { mean: number | null; sigma: number | null }
  tolerance: number
  confidence: Confidence | null
  zValues: boolean
  n: number
  missing: number
  subgroups: number
  /** Every subgroup has at most one value: σ within comes from moving ranges. */
  individuals: boolean
  /** The sample mean (the indices use the historical mean instead, when there is one). */
  mean: number | null
  sigma: { within: number | null; overall: number | null }
  /** Degrees of freedom of each σ, for the confidence intervals. */
  dof: { within: number | null; overall: number | null }
  indices: Record<IndexName, number | null>
  /** Each index's interval (lower and upper; the upper is null for lower bounds), or null where there is none. */
  intervals: Record<IntervalName, [number | null, number | null] | null> | null
  z: { within: ZValues; overall: ZValues }
  ppm: { observed: Ppm; within: Ppm; overall: Ppm }
  bins: { edges: number[]; counts: number[] }
  summary: CapabilitySummary | null
}

export const isNumbers = (value: unknown): value is number[] => Array.isArray(value) && value.every(isNumber)
export const isBins = (value: unknown): value is CapabilityResult['bins'] =>
  isRecord(value) &&
  isNumbers(value.edges) &&
  Array.isArray(value.counts) &&
  value.counts.every(isCount) &&
  (value.edges.length === 0 ? value.counts.length === 0 : value.edges.length === value.counts.length + 1)
export const isPpm = (value: unknown): value is Ppm => isRecord(value) && isStat(value.below) && isStat(value.above) && isStat(value.total)
export const isZ = (value: unknown): value is ZValues => isRecord(value) && isStat(value.bench) && isStat(value.lsl) && isStat(value.usl)
export const isPair = (value: unknown): value is [number | null, number | null] => Array.isArray(value) && value.length === 2 && value.every(isStat)
export const isIndices = (value: unknown): value is CapabilityResult['indices'] => isRecord(value) && INDEX_NAMES.every((name) => isStat(value[name]))
export const isIntervals = (value: unknown): value is NonNullable<CapabilityResult['intervals']> =>
  isRecord(value) && INTERVAL_NAMES.every((name) => value[name] === null || isPair(value[name]))
const isSpec = (value: unknown) => isStat(value)
const isConfidence = (value: unknown): value is Confidence | null =>
  value === null || (isRecord(value) && isNumber(value.level) && value.level > 0 && value.level < 1 && (value.sides === 'two' || value.sides === 'lower'))

function isSummary(value: unknown): value is CapabilitySummary {
  if (!isRecord(value) || !(SUMMARY_CHARTS as readonly unknown[]).includes(value.chart)) return false
  if (!Array.isArray(value.tests) || !value.tests.every((test) => isCount(test) && test in TEST_K)) return false
  if (!isControlRow(value.row, SUMMARY_PANELS[value.chart as SummaryChart])) return false
  const { normality, sorted, percent, last } = value
  if (!isRecord(normality) || !isStat(normality.a2)) return false
  if (!(normality.p === null || (isRecord(normality.p) && isNumber(normality.p.value) && (normality.p.bound === null || normality.p.bound === '<')))) return false
  if (!isNumbers(sorted) || !isNumbers(percent) || sorted.length !== percent.length) return false
  return isRecord(last) && isCount(last.start) && Array.isArray(last.subgroups) && last.subgroups.every(isNumbers)
}

/** Whether a value read from a project file is a complete capability result. */
export function isCapabilityResult(value: unknown): value is CapabilityResult {
  if (!isRecord(value) || value.kind !== 'capability' || (value.analysis !== 'normal' && value.analysis !== 'summary')) return false
  const v = value
  if (!isText(v.name) || !isCount(v.decimals) || (v.decimals as number) > 10) return false
  if (!isSpec(v.lsl) || !isSpec(v.usl) || !isSpec(v.target) || (v.lsl === null && v.usl === null)) return false
  if (!WITHIN_METHODS.includes(v.method as string) || typeof v.unbiased !== 'boolean' || typeof v.zValues !== 'boolean') return false
  if (!isRecord(v.historical) || !isStat(v.historical.mean) || !isStat(v.historical.sigma)) return false
  if (!isNumber(v.tolerance) || v.tolerance <= 0 || !isConfidence(v.confidence)) return false
  if (!isCount(v.n) || !isCount(v.missing) || !isCount(v.subgroups) || typeof v.individuals !== 'boolean' || !isStat(v.mean)) return false
  if (!isRecord(v.sigma) || !isStat(v.sigma.within) || !isStat(v.sigma.overall)) return false
  if (!isRecord(v.dof) || !isStat(v.dof.within) || !isStat(v.dof.overall)) return false
  if (!isIndices(v.indices) || !(v.intervals === null || isIntervals(v.intervals))) return false
  if (!isRecord(v.z) || !isZ(v.z.within) || !isZ(v.z.overall)) return false
  if (!isRecord(v.ppm) || !isPpm(v.ppm.observed) || !isPpm(v.ppm.within) || !isPpm(v.ppm.overall) || !isBins(v.bins)) return false
  return v.analysis === 'normal' ? v.summary === null : isSummary(v.summary)
}
