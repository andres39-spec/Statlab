// The results of the Graph menu's core graphs (histogram, boxplot, individual value plot, time
// series plot), and the checks that a result read from a project file is whole. Kept apart from
// the scripts in ./graphs.ts, so the app loads these checks without the Python.

export const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
export const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value)
export const isStat = (value: unknown): value is number | null => value === null || isNumber(value)
export const isCount = (value: unknown): value is number => Number.isInteger(value) && (value as number) >= 0
export const isNumbers = (value: unknown): value is number[] => Array.isArray(value) && value.every(isNumber)
const isDecimals = (value: unknown) => isCount(value) && (value as number) <= 10
export const isBins = (value: unknown): value is Bins =>
  isRecord(value) &&
  isNumbers(value.edges) &&
  Array.isArray(value.counts) &&
  value.counts.every(isCount) &&
  (value.edges.length === 0 ? value.counts.length === 0 : value.edges.length === value.counts.length + 1)

// ——— Histogram ———

export interface Bins {
  edges: number[]
  counts: number[]
}

export interface HistogramRow {
  name: string
  decimals: number
  n: number
  missing: number
  mean: number | null
  stdev: number | null
  skewness: number | null
  bins: Bins
}

export interface HistogramResult {
  kind: 'histogram'
  /** Whether the graph draws the normal curve over the bars. */
  fit: boolean
  rows: HistogramRow[]
}

export function isHistogramResult(value: unknown): value is HistogramResult {
  if (!isRecord(value) || value.kind !== 'histogram' || typeof value.fit !== 'boolean' || !Array.isArray(value.rows)) return false
  return value.rows.every(
    (row: unknown) =>
      isRecord(row) &&
      typeof row.name === 'string' &&
      isDecimals(row.decimals) &&
      isCount(row.n) &&
      isCount(row.missing) &&
      isStat(row.mean) &&
      isStat(row.stdev) &&
      isStat(row.skewness) &&
      isBins(row.bins),
  )
}

// ——— Boxplot and individual value plot ———

export interface GroupRow {
  variable: string
  group: string | null
  decimals: number
  n: number
  missing: number
  mean: number | null
  stdev: number | null
  minimum: number | null
  q1: number | null
  median: number | null
  q3: number | null
  maximum: number | null
  /** Where the whiskers end: the most extreme values within 1.5 × IQR of the box. */
  low: number | null
  high: number | null
  outliers: number[]
  /** Every value, sorted (individual value plot only). */
  values?: number[]
}

export type GroupedKind = 'boxplot' | 'individual-value'

export interface GroupedResult {
  kind: GroupedKind
  /** The group column's name, when the values are split by one. */
  groupName: string | null
  showMean: boolean
  rows: GroupRow[]
}

export function isGroupedResult(value: unknown): value is GroupedResult {
  if (!isRecord(value) || (value.kind !== 'boxplot' && value.kind !== 'individual-value')) return false
  if (!(value.groupName === null || typeof value.groupName === 'string') || typeof value.showMean !== 'boolean' || !Array.isArray(value.rows)) return false
  const kind = value.kind
  return value.rows.every(
    (row: unknown) =>
      isRecord(row) &&
      typeof row.variable === 'string' &&
      (row.group === null || typeof row.group === 'string') &&
      isDecimals(row.decimals) &&
      isCount(row.n) &&
      isCount(row.missing) &&
      ['mean', 'stdev', 'minimum', 'q1', 'median', 'q3', 'maximum', 'low', 'high'].every((key) => isStat(row[key])) &&
      isNumbers(row.outliers) &&
      (kind === 'boxplot' || isNumbers(row.values)),
  )
}

// ——— Time series plot ———

export interface SeriesRow {
  name: string
  decimals: number
  n: number
  missing: number
  mean: number | null
  stdev: number | null
  minimum: number | null
  maximum: number | null
  /** In worksheet order; null for a missing value, which leaves a gap in the line. */
  values: (number | null)[]
}

export interface TimeSeriesResult {
  kind: 'time-series'
  /** All series on one graph, or one graph each. */
  overlay: boolean
  /** The column that labels the time axis, and its labels row by row; null for the index 1, 2, 3… */
  stampName: string | null
  stamps: string[] | null
  rows: SeriesRow[]
}

export const isSeriesValues = (value: unknown): value is (number | null)[] => Array.isArray(value) && value.every(isStat)

export function isTimeSeriesResult(value: unknown): value is TimeSeriesResult {
  if (!isRecord(value) || value.kind !== 'time-series' || typeof value.overlay !== 'boolean' || !Array.isArray(value.rows)) return false
  if (!(value.stampName === null || typeof value.stampName === 'string')) return false
  if (!(value.stamps === null || (Array.isArray(value.stamps) && value.stamps.every((stamp) => typeof stamp === 'string')))) return false
  return value.rows.every(
    (row: unknown) =>
      isRecord(row) &&
      typeof row.name === 'string' &&
      isDecimals(row.decimals) &&
      isCount(row.n) &&
      isCount(row.missing) &&
      [row.mean, row.stdev, row.minimum, row.maximum].every(isStat) &&
      isSeriesValues(row.values),
  )
}
