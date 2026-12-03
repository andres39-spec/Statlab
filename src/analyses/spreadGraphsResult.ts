// The results of Graph › Dotplot and Graph › Interval plot, and the checks that a result read from
// a project file is whole. Kept apart from the scripts in ./spreadGraphs.ts, so the app loads these
// checks without the Python.
import { isCount, isNumbers, isRecord, isStat } from './graphsResult'

const isDecimals = (value: unknown) => isCount(value) && (value as number) <= 10
const isName = (value: unknown) => value === null || typeof value === 'string'

/** The statistics every row of dots or interval shows. */
interface SpreadRow {
  variable: string
  /** The group's value, when the graph splits the variable by a group column. */
  group: string | null
  decimals: number
  n: number
  missing: number
  mean: number | null
  stdev: number | null
}

const isSpreadRow = (row: unknown): row is Record<string, unknown> =>
  isRecord(row) && typeof row.variable === 'string' && isName(row.group) && isDecimals(row.decimals) && isCount(row.n) && isCount(row.missing) && isStat(row.mean) && isStat(row.stdev)

// ——— Dotplot ———

export interface DotRow extends SpreadRow {
  minimum: number | null
  median: number | null
  maximum: number | null
  /** The centers of the intervals that hold values, ascending, and how many values each holds. */
  centers: number[]
  counts: number[]
}

export interface DotplotResult {
  kind: 'dotplot'
  groupName: string | null
  /** The width of the intervals in which dots stack, the same for every row. */
  width: number
  rows: DotRow[]
}

export function isDotplotResult(value: unknown): value is DotplotResult {
  if (!isRecord(value) || value.kind !== 'dotplot' || !isName(value.groupName) || !(typeof value.width === 'number' && value.width > 0) || !Array.isArray(value.rows)) return false
  return value.rows.every(
    (row: unknown) =>
      isSpreadRow(row) &&
      isStat(row.minimum) &&
      isStat(row.median) &&
      isStat(row.maximum) &&
      isNumbers(row.centers) &&
      Array.isArray(row.counts) &&
      row.counts.length === row.centers.length &&
      row.counts.every((count) => isCount(count) && count > 0),
  )
}

// ——— Interval plot ———

/** A confidence interval for the mean, or the mean ± 1 standard error. */
export type IntervalBars = 'ci' | 'se'

export interface IntervalRow extends SpreadRow {
  /** The row's own standard error of the mean, s/√n. */
  se: number | null
  /** The degrees of freedom of the t value behind a confidence interval: n − 1, or the pooled ones. */
  df: number | null
  lower: number | null
  upper: number | null
  /** Every value, sorted, when the graph shows the data. */
  values?: number[]
}

/** The pooled standard deviation of one variable's groups, and its degrees of freedom. */
export interface PooledStdev {
  variable: string
  stdev: number | null
  df: number
}

export interface IntervalPlotResult {
  kind: 'interval-plot'
  groupName: string | null
  bars: IntervalBars
  /** The confidence level in percent; null for standard error bars. */
  level: number | null
  /** One per variable when the intervals use a pooled standard deviation. */
  pooled: PooledStdev[] | null
  showData: boolean
  rows: IntervalRow[]
}

export function isIntervalPlotResult(value: unknown): value is IntervalPlotResult {
  if (!isRecord(value) || value.kind !== 'interval-plot' || !isName(value.groupName) || (value.bars !== 'ci' && value.bars !== 'se')) return false
  if (!(value.level === null || (typeof value.level === 'number' && value.level > 0 && value.level < 100)) || typeof value.showData !== 'boolean' || !Array.isArray(value.rows)) return false
  const pooledOk =
    value.pooled === null ||
    (Array.isArray(value.pooled) && value.pooled.every((p: unknown) => isRecord(p) && typeof p.variable === 'string' && isStat(p.stdev) && isCount(p.df)))
  const showData = value.showData
  return (
    pooledOk &&
    value.rows.every(
      (row: unknown) =>
        isSpreadRow(row) && isStat(row.se) && (row.df === null || isCount(row.df)) && isStat(row.lower) && isStat(row.upper) && (!showData || isNumbers(row.values)),
    )
  )
}
