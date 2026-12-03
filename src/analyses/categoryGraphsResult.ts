// The results of Graph › Bar chart and Graph › Pie chart, their settings' choices, and the checks
// that a result read from a project file is whole. Kept apart from the scripts in
// ./categoryGraphs.ts, so the app loads these checks without the Python.
import { isCount, isNumber, isRecord, isStat } from './graphsResult'

/** What the bars show: counts of each category, a statistic of a variable, or values as they are. */
export const BAR_SOURCES = ['counts', 'function', 'table'] as const
export type BarSource = (typeof BAR_SOURCES)[number]

/** The statistic a bar shows for a function of a variable. */
export const BAR_STATS = ['sum', 'mean', 'median', 'minimum', 'maximum', 'stdev', 'count', 'missing'] as const
export type BarStat = (typeof BAR_STATS)[number]

/** Statistics that add up, so their bars can be shown as percents and stacked into a total. */
export const ADDITIVE_STATS: readonly BarStat[] = ['sum', 'count', 'missing']

/** Bars within a category side by side, or stacked into one. */
export const BAR_LAYOUTS = ['cluster', 'stack'] as const
export type BarLayout = (typeof BAR_LAYOUTS)[number]

/** Bars as they are, as a percent of every bar, or as a percent of their category's bars. */
export const BAR_PERCENTS = ['none', 'total', 'category'] as const
export type BarPercent = (typeof BAR_PERCENTS)[number]

/**
 * The order of the categories: alphabetical (numbers and dates ascending, numbers inside text
 * compared as numbers), as they first appear in the worksheet, or by the size of their bars or slices.
 */
export const CATEGORY_ORDERS = ['alphabetical', 'worksheet', 'increasing', 'decreasing'] as const
export type CategoryOrder = (typeof CATEGORY_ORDERS)[number]

/** A pie per column of categories (counting rows), or per column of values with a column of labels. */
export const PIE_SOURCES = ['counts', 'table'] as const
export type PieSource = (typeof PIE_SOURCES)[number]

/** What each slice's label shows besides its name. */
export const PIE_LABELS = ['percent', 'count', 'both'] as const
export type PieLabels = (typeof PIE_LABELS)[number]

/** Slices that keep their own name (and color); the smallest of the rest go into Other. */
export const MAX_NAMED_SLICES = 7

const isText = (value: unknown): value is string => typeof value === 'string'
const isTexts = (value: unknown): value is string[] => Array.isArray(value) && value.every(isText)
const isDecimals = (value: unknown) => isCount(value) && (value as number) <= 10
const isOneOf = <T extends string>(list: readonly T[], value: unknown): value is T => (list as readonly unknown[]).includes(value)
/** A table of rows × columns. */
const isGrid = <T>(value: unknown, rows: number, columns: number, cell: (value: unknown) => value is T): value is T[][] =>
  Array.isArray(value) && value.length === rows && value.every((row: unknown) => Array.isArray(row) && row.length === columns && row.every(cell))

// ——— Bar chart ———

export interface BarChartResult {
  kind: 'bar-chart'
  bars: BarSource
  /** The statistic of a function of a variable; null for counts and values from a table. */
  stat: BarStat | null
  /** The variables summarized or plotted (none for counts). */
  yNames: string[]
  /** The category variables: the first sets the bars along the axis, the second the bars within each. */
  categoryNames: string[]
  layout: BarLayout
  percent: BarPercent
  order: CategoryOrder
  /** Write each bar's value on it. */
  labels: boolean
  /** Decimals of the data, for the values shown. */
  decimals: number
  /** The bars along the axis, in order. */
  outer: string[]
  /** The bars within each: the second category's values or the variables; null when there is one. */
  inner: string[] | null
  /** Each bar's value, by outer and inner bar; null for a bar with no value. */
  values: (number | null)[][]
  /** Each bar as a percent, when the chart shows percents. */
  percents: (number | null)[][] | null
  /** For a function of a variable, the number of values behind each bar. */
  n: number[][] | null
  /** Rows left out for a missing category. */
  missing: number
}

export function isBarChartResult(value: unknown): value is BarChartResult {
  if (!isRecord(value) || value.kind !== 'bar-chart' || !isOneOf(BAR_SOURCES, value.bars) || !(value.stat === null || isOneOf(BAR_STATS, value.stat))) return false
  if (!isTexts(value.yNames) || !isTexts(value.categoryNames) || !isOneOf(BAR_LAYOUTS, value.layout) || !isOneOf(BAR_PERCENTS, value.percent)) return false
  if (!isOneOf(CATEGORY_ORDERS, value.order) || typeof value.labels !== 'boolean' || !isDecimals(value.decimals) || !isCount(value.missing)) return false
  if (!isTexts(value.outer) || !(value.inner === null || isTexts(value.inner))) return false
  const rows = value.outer.length
  const columns = value.inner === null ? 1 : value.inner.length
  return (
    isGrid(value.values, rows, columns, isStat) &&
    (value.percents === null || isGrid(value.percents, rows, columns, isStat)) &&
    (value.n === null || isGrid(value.n, rows, columns, isCount))
  )
}

// ——— Pie chart ———

export interface PieCategory {
  label: string
  count: number
  /** Of the pie's total; null when the total is zero. */
  percent: number | null
}

export interface PieSlice {
  /** null for Other, the slice that combines small categories. */
  label: string | null
  count: number
  percent: number | null
  /** How many categories Other combines; 0 for a slice of its own. */
  combined: number
}

export interface Pie {
  /** The column of categories counted, or the column of values. */
  variable: string
  /** The By column's value, when there is one. */
  group: string | null
  total: number
  /** Rows left out: no category, or a missing or negative value. */
  missing: number
  /** Every category, in order. */
  categories: PieCategory[]
  /** The slices drawn, in order, with Other last. */
  slices: PieSlice[]
}

export interface PieChartResult {
  kind: 'pie-chart'
  pies: PieSource
  /** The column naming each row's slice, for values from a table. */
  categoryName: string | null
  byName: string | null
  order: CategoryOrder
  /** Slices under this percent go into Other; null keeps them. */
  combine: number | null
  labels: PieLabels
  decimals: number
  charts: Pie[]
  /** Rows left out for a missing By value. */
  missingBy: number
}

const isPieCategory = (value: unknown): value is PieCategory => isRecord(value) && isText(value.label) && isNumber(value.count) && value.count >= 0 && isStat(value.percent)
const isPieSlice = (value: unknown): value is PieSlice =>
  isRecord(value) && (value.label === null || isText(value.label)) && isNumber(value.count) && value.count >= 0 && isStat(value.percent) && isCount(value.combined)
const isPie = (value: unknown): value is Pie =>
  isRecord(value) &&
  isText(value.variable) &&
  (value.group === null || isText(value.group)) &&
  isNumber(value.total) &&
  isCount(value.missing) &&
  Array.isArray(value.categories) &&
  value.categories.every(isPieCategory) &&
  Array.isArray(value.slices) &&
  value.slices.every(isPieSlice)

export function isPieChartResult(value: unknown): value is PieChartResult {
  if (!isRecord(value) || value.kind !== 'pie-chart' || !isOneOf(PIE_SOURCES, value.pies) || !(value.categoryName === null || isText(value.categoryName))) return false
  if (!(value.byName === null || isText(value.byName)) || !isOneOf(CATEGORY_ORDERS, value.order) || !isOneOf(PIE_LABELS, value.labels)) return false
  if (!(value.combine === null || (isNumber(value.combine) && value.combine > 0 && value.combine <= 100))) return false
  return isDecimals(value.decimals) && isCount(value.missingBy) && Array.isArray(value.charts) && value.charts.every(isPie)
}
