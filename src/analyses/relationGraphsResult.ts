// The results of Graph › Scatterplot, Matrix plot and Bubble plot, and the checks that a result read
// from a project file is whole. Kept apart from the scripts in ./relationGraphs.ts, so the app loads
// these checks without the Python.
import { isCount, isNumbers, isRecord, isStat } from './graphsResult'

const isDecimals = (value: unknown) => isCount(value) && (value as number) <= 10
const isName = (value: unknown) => value === null || typeof value === 'string'
const isNames = (value: unknown): value is string[] => Array.isArray(value) && value.every((name) => typeof name === 'string')

/** The least-squares line y = intercept + slope·x through a set of points, with how well it fits. */
export interface LineFit {
  /** Pearson's correlation of x and y. */
  r: number | null
  intercept: number | null
  slope: number | null
  /** The residual standard deviation, √(SSE / (n − 2)). */
  s: number | null
  rsq: number | null
}

export const isLineFit = (value: unknown): value is LineFit => isRecord(value) && [value.r, value.intercept, value.slope, value.s, value.rsq].every(isStat)

/** A column the graph plots, with the decimals its values are recorded to. */
export interface PlottedVariable {
  name: string
  decimals: number
}

const isVariable = (value: unknown): value is PlottedVariable & Record<string, unknown> => isRecord(value) && typeof value.name === 'string' && isDecimals(value.decimals)

// ——— Scatterplot ———

/** Nothing, the least-squares line, or a line joining the points from the smallest x to the largest. */
export type ScatterLine = 'none' | 'linear' | 'connect'

export interface ScatterGroup {
  /** The group's value; null when the graph is not split by groups. */
  group: string | null
  /** Points with both values, in worksheet order. */
  x: number[]
  y: number[]
  fit: LineFit
}

export interface ScatterPair {
  y: PlottedVariable
  x: PlottedVariable
  /** Rows left out: a missing x or y, or no group. */
  missing: number
  groups: ScatterGroup[]
}

export interface ScatterplotResult {
  kind: 'scatterplot'
  groupName: string | null
  line: ScatterLine
  pairs: ScatterPair[]
}

export function isScatterplotResult(value: unknown): value is ScatterplotResult {
  if (!isRecord(value) || value.kind !== 'scatterplot' || !isName(value.groupName) || !['none', 'linear', 'connect'].includes(value.line as string) || !Array.isArray(value.pairs)) return false
  return value.pairs.every(
    (pair: unknown) =>
      isRecord(pair) &&
      isVariable(pair.y) &&
      isVariable(pair.x) &&
      isCount(pair.missing) &&
      Array.isArray(pair.groups) &&
      pair.groups.every(
        (group: unknown) => isRecord(group) && isName(group.group) && isNumbers(group.x) && isNumbers(group.y) && group.x.length === group.y.length && isLineFit(group.fit),
      ),
  )
}

// ——— Matrix plot ———

export interface MatrixPlotResult {
  kind: 'matrix-plot'
  /** Every panel, or only those below the diagonal. */
  layout: 'full' | 'lower'
  /** Whether each panel shows the least-squares line. */
  line: boolean
  groupName: string | null
  groupNames: string[]
  /** Each row's group, as an index into groupNames; null when the graph is not split by groups. */
  groups: number[] | null
  variables: (PlottedVariable & { values: (number | null)[] })[]
  /** Pearson's r and the number of complete pairs, for each row variable against each column variable. */
  r: (number | null)[][]
  n: number[][]
  /** The line of the row variable on the column variable, one per group (one in all without groups); null on the diagonal or without lines. */
  fits: (LineFit[] | null)[][] | null
}

const isSquare = <T>(value: unknown, k: number, cell: (item: unknown) => item is T): value is T[][] =>
  Array.isArray(value) && value.length === k && value.every((row) => Array.isArray(row) && row.length === k && row.every(cell))

export function isMatrixPlotResult(value: unknown): value is MatrixPlotResult {
  if (!isRecord(value) || value.kind !== 'matrix-plot' || (value.layout !== 'full' && value.layout !== 'lower') || typeof value.line !== 'boolean') return false
  if (!isName(value.groupName) || !isNames(value.groupNames) || !Array.isArray(value.variables)) return false
  const k = value.variables.length
  const rows = (value.variables[0] as { values?: unknown[] } | undefined)?.values?.length ?? 0
  const groupCount = value.groupNames.length
  if (!value.variables.every((v: unknown) => isVariable(v) && Array.isArray(v.values) && v.values.length === rows && v.values.every(isStat))) return false
  if (!(value.groups === null || (Array.isArray(value.groups) && value.groups.length === rows && value.groups.every((g) => isCount(g) && g < groupCount)))) return false
  if (!isSquare(value.r, k, isStat) || !isSquare(value.n, k, isCount)) return false
  const isFits = (cell: unknown): cell is LineFit[] | null => cell === null || (Array.isArray(cell) && cell.every(isLineFit))
  return value.fits === null || isSquare(value.fits, k, isFits)
}

// ——— Bubble plot ———

export interface BubblePoint {
  x: number
  y: number
  /** Zero or more: the bubble's area is proportional to it. */
  size: number
  /** An index into the result's groupNames; null when the graph is not split by groups. */
  group: number | null
  /** From the label column, when one is chosen. */
  label: string | null
}

/** A variable's statistics over the plotted bubbles. */
export interface BubbleStats extends PlottedVariable {
  mean: number | null
  stdev: number | null
  minimum: number | null
  maximum: number | null
}

export interface BubblePlotResult {
  kind: 'bubble-plot'
  y: BubbleStats
  x: BubbleStats
  size: BubbleStats
  groupName: string | null
  groupNames: string[]
  labelName: string | null
  /** In worksheet order. */
  points: BubblePoint[]
  /** Rows left out for a missing value (or no group), and for a negative size. */
  missing: number
  negative: number
  /** Pearson's correlation of x and y over the bubbles. */
  r: number | null
}

const isStats = (value: unknown): value is BubbleStats => isVariable(value) && [value.mean, value.stdev, value.minimum, value.maximum].every((x) => isStat(x))

export function isBubblePlotResult(value: unknown): value is BubblePlotResult {
  if (!isRecord(value) || value.kind !== 'bubble-plot' || !isStats(value.y) || !isStats(value.x) || !isStats(value.size)) return false
  if (!isName(value.groupName) || !isNames(value.groupNames) || !isName(value.labelName) || !isCount(value.missing) || !isCount(value.negative) || !isStat(value.r)) return false
  const groups = value.groupNames.length
  return (
    Array.isArray(value.points) &&
    value.points.every(
      (point: unknown) =>
        isRecord(point) &&
        isNumbers([point.x, point.y, point.size]) &&
        (point.size as number) >= 0 &&
        (point.group === null || (isCount(point.group) && point.group < groups)) &&
        isName(point.label),
    )
  )
}
