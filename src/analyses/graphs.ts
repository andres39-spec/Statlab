// The Graph menu's core graphs: Histogram, Boxplot, Individual value plot and Time series plot.
// Each builds a Python script with the data written in (what Show code shows); Python works out the
// numbers (bars, quartiles, whiskers, summaries) and the app draws them (src/charts/).
import { displayValue } from '../data/format'
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { dataDecimals, pythonValues, variableName } from './descriptive'
import { BINS_CODE, BOX_CODE, MOMENTS_CODE, QUARTILES_CODE } from './pythonParts'

/** More boxes than this make a graph unreadable; the dialogs ask for a column with fewer groups. */
export const MAX_BOXES = 50

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value)
const isStat = (value: unknown): value is number | null => value === null || isNumber(value)
const isCount = (value: unknown): value is number => Number.isInteger(value) && (value as number) >= 0
const isNumbers = (value: unknown): value is number[] => Array.isArray(value) && value.every(isNumber)
const isDecimals = (value: unknown) => isCount(value) && (value as number) <= 10
const isBins = (value: unknown): value is Bins =>
  isRecord(value) &&
  isNumbers(value.edges) &&
  Array.isArray(value.counts) &&
  value.counts.every(isCount) &&
  (value.edges.length === 0 ? value.counts.length === 0 : value.edges.length === value.counts.length + 1)

const literal = (name: string, values: readonly CellValue[]) => `    ${JSON.stringify(name)}: [\n${pythonValues(values)}\n    ],`

const HEADER = (title: string) => `# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the graph.
import math

import numpy as np

nan = float("nan")
`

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

export interface HistogramMeta {
  variables: { name: string; decimals: number }[]
  fit: boolean
}

const HISTOGRAM_CODE = (columns: string, decimals: string, fit: boolean) => `${HEADER('Histogram')}
# The columns drawn; nan marks a missing value (*).
columns = {
${columns}
}
# Decimals each column is recorded to, which sets the narrowest bar.
decimals = {${decimals}}
fit_normal = ${fit ? 'True' : 'False'}


${MOMENTS_CODE}

${BINS_CODE}

def skewness(data, mean, sd):
    """Skewness with the usual small-sample adjustment (G1, as Excel's SKEW)."""
    n = data.size
    if n < 3 or not sd > 0:
        return nan
    return n / ((n - 1) * (n - 2)) * np.sum(((data - mean) / sd) ** 3)


def describe(values, resolution):
    x = np.array(values, dtype=float)
    data = np.sort(x[~np.isnan(x)])
    mean, sd = mean_sd(data)
    return {"N": data.size, "N*": x.size - data.size, "Mean": mean, "StDev": sd, "Skewness": skewness(data, mean, sd), "bins": histogram(data, resolution)}


result = {name: describe(values, 10.0 ** -decimals[name]) for name, values in columns.items()}

for name, row in result.items():
    print(f"{name}: N {row['N']}, mean {row['Mean']:.6g}, StDev {row['StDev']:.6g}, {len(row['bins']['counts'])} bars")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for name, row in result.items():
        edges, counts = row["bins"]["edges"], row["bins"]["counts"]
        if len(counts) == 0:
            continue
        fig, ax = plt.subplots()
        ax.stairs(counts, edges, fill=True)
        if fit_normal and row["StDev"] > 0:
            x = np.linspace(edges[0], edges[-1], 121)
            width = edges[1] - edges[0]
            pdf = np.exp(-0.5 * ((x - row["Mean"]) / row["StDev"]) ** 2) / (row["StDev"] * math.sqrt(2 * math.pi))
            ax.plot(x, pdf * row["N"] * width)
        ax.set_xlabel(name)
        ax.set_ylabel("Frequency")
        ax.set_title(f"Histogram of {name}")
    plt.show()
`

/** The Python behind Graph › Histogram, one histogram per column. */
export function histogramScript(worksheet: Worksheet, columns: readonly number[], fit: boolean): { script: PythonScript; meta: HistogramMeta } {
  const variables = columns.map((index) => ({ name: variableName(worksheet, index), decimals: dataDecimals(worksheet.columns[index]?.values ?? []) }))
  const data = columns.map((index, i) => literal(variables[i].name, worksheet.columns[index]?.values ?? [])).join('\n')
  const decimals = variables.map((variable) => `${JSON.stringify(variable.name)}: ${variable.decimals}`).join(', ')
  return { script: { code: HISTOGRAM_CODE(data, decimals, fit), packages: ['numpy'] }, meta: { variables, fit } }
}

export function readHistogram(value: unknown, meta: HistogramMeta): HistogramResult | null {
  if (!isRecord(value)) return null
  const rows: HistogramRow[] = []
  for (const variable of meta.variables) {
    const row = value[variable.name]
    if (!isRecord(row) || !isCount(row.N) || !isCount(row['N*']) || !isStat(row.Mean) || !isStat(row.StDev) || !isStat(row.Skewness) || !isBins(row.bins)) return null
    rows.push({ ...variable, n: row.N, missing: row['N*'], mean: row.Mean, stdev: row.StDev, skewness: row.Skewness, bins: row.bins })
  }
  return { kind: 'histogram', fit: meta.fit, rows }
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

/** One box (or column of points): a variable, or a variable's values in one group. */
export interface GraphSeries {
  variable: string
  group: string | null
  decimals: number
  values: readonly CellValue[]
}

/**
 * The variables' values, split by the group column when there is one (-1 for none): one series per
 * variable and group, groups in order (numbers and dates ascending, text alphabetically). Rows with
 * no group are left out.
 */
export function groupedSeries(
  worksheet: Worksheet,
  columns: readonly number[],
  groupColumn: number,
  regional: Regional,
): { series: GraphSeries[]; groupName: string | null } {
  const group = groupColumn >= 0 ? worksheet.columns[groupColumn] : undefined
  if (!group) {
    return {
      series: columns.map((index) => {
        const values = worksheet.columns[index]?.values ?? []
        return { variable: variableName(worksheet, index), group: null, decimals: dataDecimals(values), values }
      }),
      groupName: null,
    }
  }
  const keys = [...new Set(group.values.filter((value): value is number | string => value !== null))]
  if (group.type === 'text') {
    const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
    keys.sort((a, b) => collator.compare(String(a), String(b)))
  } else keys.sort((a, b) => Number(a) - Number(b))
  const series = columns.flatMap((index) => {
    const values = worksheet.columns[index]?.values ?? []
    const variable = variableName(worksheet, index)
    const decimals = dataDecimals(values)
    return keys.map((key) => ({
      variable,
      group: displayValue(key, group.type, regional),
      decimals,
      values: group.values.flatMap((value, row) => (value === key ? [values[row] ?? null] : [])),
    }))
  })
  return { series, groupName: variableName(worksheet, groupColumn) }
}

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

export interface GroupedMeta {
  kind: GroupedKind
  groupName: string | null
  showMean: boolean
  series: { variable: string; group: string | null; decimals: number }[]
}

const GROUPED_STATS = ['N', 'N*', 'Mean', 'StDev', 'Minimum', 'Q1', 'Median', 'Q3', 'Maximum', 'Whisker low', 'Whisker high'] as const

const GROUPED_CODE = (kind: GroupedKind, boxes: string, groupName: string | null, showMean: boolean) => `${HEADER(kind === 'boxplot' ? 'Boxplot' : 'Individual value plot')}
# The values of each ${kind === 'boxplot' ? 'box' : 'column of points'}${groupName === null ? '' : `, split by ${groupName}`}; nan marks a missing value (*).
boxes = [
${boxes}
]
show_mean = ${showMean ? 'True' : 'False'}


${MOMENTS_CODE}

${QUARTILES_CODE}

${BOX_CODE}

def describe(values):
    x = np.array(values, dtype=float)
    data = np.sort(x[~np.isnan(x)])
    n = data.size
    row = dict.fromkeys(${JSON.stringify(GROUPED_STATS)}, nan)
    row.update({"N": n, "N*": x.size - n, "outliers": []${kind === 'individual-value' ? ', "values": data' : ''}})
    if n == 0:
        return row
    mean, sd = mean_sd(data)
    q1, median, q3 = quartiles(data)
    whiskers = box(data, q1, q3)
    row.update({"Mean": mean, "StDev": sd, "Minimum": data[0], "Q1": q1, "Median": median, "Q3": q3, "Maximum": data[-1]})
    row.update({"Whisker low": whiskers["low"], "Whisker high": whiskers["high"], "outliers": whiskers["outliers"]})
    return row


result = [describe(b["values"]) for b in boxes]

for b, row in zip(boxes, result):
    name = b["variable"] if b["group"] is None else f"{b['variable']}, {b['group']}"
    print(f"{name}: N {row['N']}, Q1 {row['Q1']:.6g}, median {row['Median']:.6g}, Q3 {row['Q3']:.6g}, {len(row['outliers'])} outliers")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots()
    labels = [b["variable"] if b["group"] is None else b["group"] for b in boxes]
    data = [np.array(b["values"], dtype=float) for b in boxes]
    data = [d[~np.isnan(d)] for d in data]
${
  kind === 'boxplot'
    ? `    ax.boxplot(data, tick_labels=labels, showmeans=show_mean)`
    : `    for i, d in enumerate(data):
        ax.plot(np.full(d.size, i + 1), d, "o", alpha=0.6)
        if show_mean and d.size:
            ax.plot(i + 1, d.mean(), "D")
    ax.set_xticks(range(1, len(labels) + 1), labels)`
}
    plt.show()
`

/** The Python behind Graph › Boxplot and Graph › Individual value plot. */
export function groupedScript(
  kind: GroupedKind,
  worksheet: Worksheet,
  columns: readonly number[],
  groupColumn: number,
  showMean: boolean,
  regional: Regional,
): { script: PythonScript; meta: GroupedMeta } {
  const { series, groupName } = groupedSeries(worksheet, columns, groupColumn, regional)
  const boxes = series
    .map((s) => `    {"variable": ${JSON.stringify(s.variable)}, "group": ${s.group === null ? 'None' : JSON.stringify(s.group)}, "values": [\n${pythonValues(s.values)}\n    ]},`)
    .join('\n')
  return {
    script: { code: GROUPED_CODE(kind, boxes, groupName, showMean), packages: ['numpy'] },
    meta: { kind, groupName, showMean, series: series.map(({ variable, group, decimals }) => ({ variable, group, decimals })) },
  }
}

const isGroupStats = (row: Record<string, unknown>) => isCount(row.N) && isCount(row['N*']) && GROUPED_STATS.every((s) => isStat(row[s])) && isNumbers(row.outliers)

export function readGrouped(value: unknown, meta: GroupedMeta): GroupedResult | null {
  if (!Array.isArray(value) || value.length !== meta.series.length) return null
  const rows: GroupRow[] = []
  for (const [i, series] of meta.series.entries()) {
    const row: unknown = value[i]
    if (!isRecord(row) || !isGroupStats(row)) return null
    if (meta.kind === 'individual-value' && !isNumbers(row.values)) return null
    const stat = (name: (typeof GROUPED_STATS)[number]) => row[name] as number | null
    rows.push({
      ...series,
      n: row.N as number,
      missing: row['N*'] as number,
      mean: stat('Mean'),
      stdev: stat('StDev'),
      minimum: stat('Minimum'),
      q1: stat('Q1'),
      median: stat('Median'),
      q3: stat('Q3'),
      maximum: stat('Maximum'),
      low: stat('Whisker low'),
      high: stat('Whisker high'),
      outliers: row.outliers as number[],
      ...(meta.kind === 'individual-value' ? { values: row.values as number[] } : {}),
    })
  }
  return { kind: meta.kind, groupName: meta.groupName, showMean: meta.showMean, rows }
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

export interface TimeSeriesMeta {
  overlay: boolean
  stampName: string | null
  stamps: string[] | null
  variables: { name: string; decimals: number }[]
}

const TIME_SERIES_CODE = (columns: string, overlay: boolean) => `${HEADER('Time series plot')}
# The series, in time order as in the worksheet; nan marks a missing value (*).
series = {
${columns}
}
overlay = ${overlay ? 'True' : 'False'}


${MOMENTS_CODE}

def describe(values):
    x = np.array(values, dtype=float)
    data = x[~np.isnan(x)]
    mean, sd = mean_sd(data)
    low, high = (data.min(), data.max()) if data.size else (nan, nan)
    return {"N": data.size, "N*": x.size - data.size, "Mean": mean, "StDev": sd, "Minimum": low, "Maximum": high, "values": x}


result = {name: describe(values) for name, values in series.items()}

for name, row in result.items():
    print(f"{name}: N {row['N']}, mean {row['Mean']:.6g}, from {row['Minimum']:.6g} to {row['Maximum']:.6g}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    names = list(result)
    for group in [names] if overlay else [[name] for name in names]:
        fig, ax = plt.subplots()
        for name in group:
            y = result[name]["values"]
            ax.plot(np.arange(1, y.size + 1), y, "o-", label=name)
        ax.set_xlabel("Index")
        if len(group) > 1:
            ax.legend()
        ax.set_title(f"Time series plot of {', '.join(group)}")
    plt.show()
`

/** The Python behind Graph › Time series plot; `stampColumn` (-1 for none) labels the time axis. */
export function timeSeriesScript(
  worksheet: Worksheet,
  columns: readonly number[],
  stampColumn: number,
  overlay: boolean,
  regional: Regional,
): { script: PythonScript; meta: TimeSeriesMeta } {
  const variables = columns.map((index) => ({ name: variableName(worksheet, index), decimals: dataDecimals(worksheet.columns[index]?.values ?? []) }))
  const data = columns.map((index, i) => literal(variables[i].name, worksheet.columns[index]?.values ?? [])).join('\n')
  const stamp = stampColumn >= 0 ? worksheet.columns[stampColumn] : undefined
  const stamps = stamp ? stamp.values.map((value) => (value === null ? '' : displayValue(value, stamp.type, regional))) : null
  return {
    script: { code: TIME_SERIES_CODE(data, overlay && columns.length > 1), packages: ['numpy'] },
    meta: { overlay: overlay && columns.length > 1, stampName: stamp ? variableName(worksheet, stampColumn) : null, stamps, variables },
  }
}

const isSeriesValues = (value: unknown): value is (number | null)[] => Array.isArray(value) && value.every(isStat)

export function readTimeSeries(value: unknown, meta: TimeSeriesMeta): TimeSeriesResult | null {
  if (!isRecord(value)) return null
  const rows: SeriesRow[] = []
  for (const variable of meta.variables) {
    const row = value[variable.name]
    if (!isRecord(row) || !isCount(row.N) || !isCount(row['N*']) || !isSeriesValues(row.values)) return null
    if (![row.Mean, row.StDev, row.Minimum, row.Maximum].every(isStat)) return null
    rows.push({
      ...variable,
      n: row.N,
      missing: row['N*'],
      mean: row.Mean as number | null,
      stdev: row.StDev as number | null,
      minimum: row.Minimum as number | null,
      maximum: row.Maximum as number | null,
      values: row.values,
    })
  }
  return { kind: 'time-series', overlay: meta.overlay, stampName: meta.stampName, stamps: meta.stamps, rows }
}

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
