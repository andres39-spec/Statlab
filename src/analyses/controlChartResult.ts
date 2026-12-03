// The results of Stat › Control Charts: the charts, their panels and tests, and the check that a
// result read back from a project file has the right shape. Kept apart from the script builder
// (controlCharts.ts) so that opening a saved result does not load the charts' Python.
import type { SubgroupSpec } from './controlData'

export const CONTROL_CHARTS = ['xbar-r', 'xbar-s', 'xbar', 'r', 's', 'i-mr', 'i', 'mr', 'p', 'np', 'c', 'u'] as const
export type ControlChartKind = (typeof CONTROL_CHARTS)[number]

/** What a panel plots. */
export type ControlStatistic = 'xbar' | 'r' | 's' | 'i' | 'mr' | 'p' | 'np' | 'c' | 'u'

/** The panels of each chart, top to bottom. */
export const PANELS: Record<ControlChartKind, readonly ControlStatistic[]> = {
  'xbar-r': ['xbar', 'r'],
  'xbar-s': ['xbar', 's'],
  xbar: ['xbar'],
  r: ['r'],
  s: ['s'],
  'i-mr': ['i', 'mr'],
  i: ['i'],
  mr: ['mr'],
  p: ['p'],
  np: ['np'],
  c: ['c'],
  u: ['u'],
}

export type ChartFamily = 'subgroups' | 'individuals' | 'attributes'

export function familyOf(kind: ControlChartKind): ChartFamily {
  if (kind === 'i-mr' || kind === 'i' || kind === 'mr') return 'individuals'
  if (kind === 'p' || kind === 'np' || kind === 'c' || kind === 'u') return 'attributes'
  return 'subgroups'
}

/** How σ within subgroups is estimated. */
export const SIGMA_METHODS = ['rbar', 'sbar', 'pooled'] as const
export type SigmaMethod = (typeof SIGMA_METHODS)[number]

/** The usual estimate for each subgroup chart: ranges for range charts, standard deviations for S charts, pooled for the Xbar chart alone. */
export function defaultSigma(kind: ControlChartKind): SigmaMethod {
  if (kind === 'xbar-r' || kind === 'r') return 'rbar'
  if (kind === 'xbar-s' || kind === 's') return 'sbar'
  return 'pooled'
}

/** The tests for special causes and their usual K. */
export const TEST_K: Readonly<Record<number, number>> = { 1: 3, 2: 9, 3: 6, 4: 14, 5: 2, 6: 4, 7: 15, 8: 8 }

/** Tests a chart can run: all 8 on Xbar and I charts, the first 4 on R, S, MR and attribute charts. */
export const testsFor = (statistic: ControlStatistic): number[] => (statistic === 'xbar' || statistic === 'i' ? [1, 2, 3, 4, 5, 6, 7, 8] : [1, 2, 3, 4])

/** Tests chosen when a dialog opens. */
export const DEFAULT_TESTS: readonly number[] = [1]

export interface ControlChartSettings {
  kind: ControlChartKind
  /** The variables: one chart each; with the 'rows' layout, the columns that hold one subgroup per row (one chart). */
  columns: number[]
  layout: 'column' | 'rows'
  /** Subgroup charts: the subgroup size or ID column. P, NP and U charts: the subgroup sizes. */
  subgroup: SubgroupSpec
  /** Stage column, or -1 for none. */
  stage: number
  tests: number[]
  sigma: SigmaMethod
  /**
   * Known values to use instead of estimates: the mean and σ for variables, the proportion or the
   * mean count for attributes (in `mean`). One value for all stages or one per stage; null estimates.
   */
  historical: Historical
}

export interface Historical {
  mean: (number | null)[]
  sigma: (number | null)[]
}

export interface ControlPanelResult {
  statistic: ControlStatistic
  /** Point by point; null where there is nothing to plot (no data, or a range of fewer than 2 values). */
  values: (number | null)[]
  center: (number | null)[]
  ucl: (number | null)[]
  lcl: (number | null)[]
  /** Each chosen test that this chart runs, with the points (counting from 0) that fail it. */
  tests: { test: number; points: number[] }[]
}

export interface ControlStageResult {
  start: number
  /** The stage column's value; null without stages. */
  name: string | null
  /** μ (variables) or the proportion or mean count (attributes) the limits are built on. */
  mean: number | null
  /** σ within subgroups (variables only). */
  sigma: number | null
}

export interface ControlChartRow {
  /** The variable, or the columns of a subgroup per row. */
  name: string
  decimals: number
  /** Observations (or counts) and missing values. */
  n: number
  missing: number
  /** Under each point: subgroup IDs, or null for 1, 2, 3… */
  labels: string[] | null
  /** Each point's subgroup size (subgroup and P, NP, U charts); null when there is none. */
  sizes: (number | null)[] | null
  /** The worksheet rows each point comes from, first and last. */
  rows: [number, number][]
  stages: ControlStageResult[]
  panels: ControlPanelResult[]
}

export interface ControlChartResult {
  kind: 'control-chart'
  chart: ControlChartKind
  tests: number[]
  /** Subgroup charts: how σ was estimated. */
  sigma: SigmaMethod | null
  historical: Historical
  stageName: string | null
  rows: ControlChartRow[]
}

export const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
export const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value)
export const isStat = (value: unknown): value is number | null => value === null || isNumber(value)
export const isCount = (value: unknown): value is number => Number.isInteger(value) && (value as number) >= 0
export const isStats = (value: unknown, length: number): value is (number | null)[] => Array.isArray(value) && value.length === length && value.every(isStat)
export const isPoints = (value: unknown, length: number): value is number[] => Array.isArray(value) && value.every((point) => isCount(point) && point < length)
export const isText = (value: unknown): value is string => typeof value === 'string'
const isStatList = (value: unknown): value is (number | null)[] => Array.isArray(value) && value.every(isStat)

/** One chart's panel as the script returns it; null if it is not what the script returns. */
export function readPanel(value: unknown, statistic: ControlStatistic, length: number, chosen: readonly number[]): ControlPanelResult | null {
  if (!isRecord(value)) return null
  const { values, center, ucl, lcl, tests } = value
  if (!isStats(values, length) || !isStats(center, length) || !isStats(ucl, length) || !isStats(lcl, length) || !isRecord(tests)) return null
  const runs = chosen.filter((test) => testsFor(statistic).includes(test))
  const failed: ControlPanelResult['tests'] = []
  for (const test of runs) {
    const points = tests[String(test)]
    if (!isPoints(points, length)) return null
    failed.push({ test, points })
  }
  return { statistic, values, center, ucl, lcl, tests: failed }
}

/** Whether a value read from a project file is a complete chart row with these panels. */
export function isControlRow(row: unknown, panels: readonly ControlStatistic[]): row is ControlChartRow {
  if (!isRecord(row) || !isText(row.name) || !isCount(row.decimals) || (row.decimals as number) > 10 || !isCount(row.n) || !isCount(row.missing)) return false
  if (!Array.isArray(row.rows) || !row.rows.every((pair) => Array.isArray(pair) && pair.length === 2 && pair.every(isCount))) return false
  const length = row.rows.length
  if (!(row.labels === null || (Array.isArray(row.labels) && row.labels.length === length && row.labels.every(isText)))) return false
  if (!(row.sizes === null || isStats(row.sizes, length))) return false
  if (!Array.isArray(row.stages) || row.stages.length === 0) return false
  const stagesOk = row.stages.every(
    (stage: unknown) => isRecord(stage) && isCount(stage.start) && (stage.start as number) <= length && (stage.name === null || isText(stage.name)) && isStat(stage.mean) && isStat(stage.sigma),
  )
  if (!stagesOk || !Array.isArray(row.panels) || row.panels.length !== panels.length) return false
  return row.panels.every((panel: unknown, k: number) => {
    if (!isRecord(panel) || panel.statistic !== panels[k]) return false
    if (![panel.values, panel.center, panel.ucl, panel.lcl].every((list) => isStats(list, length))) return false
    return Array.isArray(panel.tests) && panel.tests.every((entry: unknown) => isRecord(entry) && isCount(entry.test) && entry.test in TEST_K && isPoints(entry.points, length))
  })
}

export function isControlChartResult(value: unknown): value is ControlChartResult {
  if (!isRecord(value) || value.kind !== 'control-chart' || !(CONTROL_CHARTS as readonly unknown[]).includes(value.chart)) return false
  const kind = value.chart as ControlChartKind
  if (!Array.isArray(value.tests) || !value.tests.every((test) => isCount(test) && test in TEST_K)) return false
  if (!(value.sigma === null || (SIGMA_METHODS as readonly unknown[]).includes(value.sigma))) return false
  if (!isRecord(value.historical) || !isStatList(value.historical.mean) || !isStatList(value.historical.sigma)) return false
  if (!(value.stageName === null || isText(value.stageName)) || !Array.isArray(value.rows)) return false
  return value.rows.every((row: unknown) => isControlRow(row, PANELS[kind]))
}
