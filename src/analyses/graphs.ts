// The Graph menu's core graphs: Histogram, Boxplot, Individual value plot and Time series plot.
// Each builds a Python script with the data written in (what Show code shows) and the same variables
// as plain data for the Rust engine (crates/statlab-engine/src/graphs.rs), which runs them since R2;
// the engine works out the numbers (bars, quartiles, whiskers, summaries) and the app draws them
// (src/charts/).
import { displayValue } from '../data/format'
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { dataDecimals, finiteOrNull, pythonValues, variableName } from './descriptive'
import {
  isBins,
  isCount,
  isNumbers,
  isRecord,
  isSeriesValues,
  isStat,
  type GroupedKind,
  type GroupedResult,
  type GroupRow,
  type HistogramResult,
  type HistogramRow,
  type SeriesRow,
  type TimeSeriesResult,
} from './graphsResult'
import { BINS_CODE, BOX_CODE, MOMENTS_CODE, QUARTILES_CODE } from './pythonParts'

/** More boxes than this make a graph unreadable; the dialogs ask for a column with fewer groups. */
export const MAX_BOXES = 50

const literal = (name: string, values: readonly CellValue[]) => `    ${JSON.stringify(name)}: [\n${pythonValues(values)}\n    ],`

const HEADER = (title: string) => `# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the graph.
import math

import numpy as np

nan = float("nan")
`

// ——— Histogram ———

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

/** The histogram script's variables, as plain data: the Rust engine's input. */
export interface HistogramInput {
  columns: { name: string; values: (number | null)[]; decimals: number }[]
}

/** The Python behind Graph › Histogram, one histogram per column. */
export function histogramScript(worksheet: Worksheet, columns: readonly number[], fit: boolean): { script: PythonScript; meta: HistogramMeta; input: HistogramInput } {
  const variables = columns.map((index) => ({ name: variableName(worksheet, index), decimals: dataDecimals(worksheet.columns[index]?.values ?? []) }))
  const data = columns.map((index, i) => literal(variables[i].name, worksheet.columns[index]?.values ?? [])).join('\n')
  const decimals = variables.map((variable) => `${JSON.stringify(variable.name)}: ${variable.decimals}`).join(', ')
  const input = {
    columns: columns.map((index, i) => ({ name: variables[i].name, values: (worksheet.columns[index]?.values ?? []).map(finiteOrNull), decimals: variables[i].decimals })),
  }
  return { script: { code: HISTOGRAM_CODE(data, decimals, fit), packages: ['numpy'] }, meta: { variables, fit }, input }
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

// ——— Boxplot and individual value plot ———

/** One box (or column of points): a variable, or a variable's values in one group. */
export interface GraphSeries {
  variable: string
  group: string | null
  decimals: number
  values: readonly CellValue[]
}

/** A group column's groups in order (numbers and dates ascending, text alphabetically), and each row's group. */
export interface GroupIndex {
  name: string
  /** Each group's value as the worksheet shows it. */
  labels: string[]
  /** Each row's group, as an index into labels; null for a row with no group. */
  of: (number | null)[]
}

/** The groups of a column, or null for no column (-1). */
export function groupIndex(worksheet: Worksheet, groupColumn: number, regional: Regional): GroupIndex | null {
  const group = groupColumn >= 0 ? worksheet.columns[groupColumn] : undefined
  if (!group) return null
  const keys = [...new Set(group.values.filter((value): value is number | string => value !== null))]
  if (group.type === 'text') {
    const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
    keys.sort((a, b) => collator.compare(String(a), String(b)))
  } else keys.sort((a, b) => Number(a) - Number(b))
  const position = new Map(keys.map((key, i) => [key, i]))
  return {
    name: variableName(worksheet, groupColumn),
    labels: keys.map((key) => displayValue(key, group.type, regional)),
    of: group.values.map((value) => (value === null ? null : (position.get(value) ?? null))),
  }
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
  const groups = groupIndex(worksheet, groupColumn, regional)
  if (!groups) {
    return {
      series: columns.map((index) => {
        const values = worksheet.columns[index]?.values ?? []
        return { variable: variableName(worksheet, index), group: null, decimals: dataDecimals(values), values }
      }),
      groupName: null,
    }
  }
  const series = columns.flatMap((index) => {
    const values = worksheet.columns[index]?.values ?? []
    const variable = variableName(worksheet, index)
    const decimals = dataDecimals(values)
    return groups.labels.map((label, g) => ({
      variable,
      group: label,
      decimals,
      values: groups.of.flatMap((of, row) => (of === g ? [values[row] ?? null] : [])),
    }))
  })
  return { series, groupName: groups.name }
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

/** The boxes, as plain data, and whether the plot lists every value: the Rust engine's input. */
export interface GroupedInput {
  boxes: { variable: string; group: string | null; values: (number | null)[] }[]
  individual: boolean
}

/** The Python behind Graph › Boxplot and Graph › Individual value plot. */
export function groupedScript(
  kind: GroupedKind,
  worksheet: Worksheet,
  columns: readonly number[],
  groupColumn: number,
  showMean: boolean,
  regional: Regional,
): { script: PythonScript; meta: GroupedMeta; input: GroupedInput } {
  const { series, groupName } = groupedSeries(worksheet, columns, groupColumn, regional)
  const boxes = series
    .map((s) => `    {"variable": ${JSON.stringify(s.variable)}, "group": ${s.group === null ? 'None' : JSON.stringify(s.group)}, "values": [\n${pythonValues(s.values)}\n    ]},`)
    .join('\n')
  return {
    script: { code: GROUPED_CODE(kind, boxes, groupName, showMean), packages: ['numpy'] },
    meta: { kind, groupName, showMean, series: series.map(({ variable, group, decimals }) => ({ variable, group, decimals })) },
    input: { boxes: series.map((s) => ({ variable: s.variable, group: s.group, values: s.values.map(finiteOrNull) })), individual: kind === 'individual-value' },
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

// ——— Time series plot ———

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

/** The series, as plain data: the Rust engine's input. */
export interface TimeSeriesInput {
  series: { name: string; values: (number | null)[] }[]
}

/** The Python behind Graph › Time series plot; `stampColumn` (-1 for none) labels the time axis. */
export function timeSeriesScript(
  worksheet: Worksheet,
  columns: readonly number[],
  stampColumn: number,
  overlay: boolean,
  regional: Regional,
): { script: PythonScript; meta: TimeSeriesMeta; input: TimeSeriesInput } {
  const variables = columns.map((index) => ({ name: variableName(worksheet, index), decimals: dataDecimals(worksheet.columns[index]?.values ?? []) }))
  const data = columns.map((index, i) => literal(variables[i].name, worksheet.columns[index]?.values ?? [])).join('\n')
  const stamp = stampColumn >= 0 ? worksheet.columns[stampColumn] : undefined
  const stamps = stamp ? stamp.values.map((value) => (value === null ? '' : displayValue(value, stamp.type, regional))) : null
  return {
    script: { code: TIME_SERIES_CODE(data, overlay && columns.length > 1), packages: ['numpy'] },
    meta: { overlay: overlay && columns.length > 1, stampName: stamp ? variableName(worksheet, stampColumn) : null, stamps, variables },
    input: { series: columns.map((index, i) => ({ name: variables[i].name, values: (worksheet.columns[index]?.values ?? []).map(finiteOrNull) })) },
  }
}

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
