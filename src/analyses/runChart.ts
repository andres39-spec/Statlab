// Stat › Quality Tools › Run chart: the data in time order around their median, with the tests
// for runs about the median and runs up or down. The script has the data written in (what Show
// code shows); Python counts the runs and works out the p-values, and the app draws the chart
// (src/charts/runChart.ts).
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { columnSubgroups, rowSubgroups, type SubgroupSpec } from './controlData'
import { isCount, isRecord, isStat, isStats } from './controlChartResult'
import { dataDecimals, pythonValues, variableName } from './descriptive'
import { isRunChartResult, type RunChartPlot, type RunChartResult, type RunChartRow, type RunsAbout, type RunsUpDown } from './qualityResult'

export { isRunChartResult, type RunChartPlot, type RunChartResult, type RunChartRow }

export interface RunChartSettings {
  layout: 'column' | 'rows'
  /** Column layout: one chart per column. Rows layout: the columns that hold one subgroup per row (one chart). */
  columns: number[]
  /** Column layout: the subgroup size (1 for single values) or a subgroup ID column. */
  subgroup: SubgroupSpec
  /** What a subgroup's point shows. */
  plot: RunChartPlot
}

interface PreparedChart {
  name: string
  decimals: number
  grouped: boolean
  labels: string[] | null
  rows: [number, number][]
  observations: (number | null)[][] | null
  literal: string
  /** The same data as plain values, for the Rust engine. */
  data: QualitySeries
}

/** One chart's data as the script's `charts` holds it, as plain data (null for nan). */
export interface QualitySeries {
  name: string
  values?: (number | null)[]
  subgroups?: (number | null)[][]
}

/** The run chart script's variables, as plain data: the Rust engine's input. */
export interface RunChartInput {
  charts: QualitySeries[]
  plot: RunChartPlot
}

export interface RunChartMeta {
  plot: RunChartPlot
  charts: Omit<PreparedChart, 'literal' | 'data'>[]
}

const pythonNumber = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? String(value) : 'nan')
const asNumber = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? value : null)

function prepare(worksheet: Worksheet, settings: RunChartSettings, regional: Regional): PreparedChart[] {
  const sets =
    settings.layout === 'rows'
      ? [{ name: settings.columns.map((index) => variableName(worksheet, index)).join(', '), values: settings.columns.flatMap((index) => worksheet.columns[index]?.values ?? []), data: rowSubgroups(worksheet, settings.columns) }]
      : settings.columns.map((index) => ({ name: variableName(worksheet, index), values: worksheet.columns[index]?.values ?? [], data: columnSubgroups(worksheet, index, settings.subgroup, regional) }))
  return sets.map(({ name, values, data }) => {
    const grouped = data.subgroups.some((group) => group.length > 1)
    const literal = grouped
      ? `    ${JSON.stringify(name)}: {\n        "subgroups": [\n${data.subgroups.map((group) => `            [${group.map(pythonNumber).join(', ')}],`).join('\n')}\n        ],\n    },`
      : `    ${JSON.stringify(name)}: {\n        "values": [\n${pythonValues(data.subgroups.map((group) => group[0] ?? null))}\n        ],\n    },`
    return {
      name,
      decimals: dataDecimals(values),
      grouped,
      labels: data.labels,
      rows: data.rows,
      observations: grouped ? data.subgroups.map((group) => group.map(asNumber)) : null,
      literal,
      data: grouped ? { name, subgroups: data.subgroups.map((group) => group.map(asNumber)) } : { name, values: data.subgroups.map((group) => asNumber(group[0] ?? null)) },
    }
  })
}

const CODE = (data: string, plot: RunChartPlot, grouped: boolean) => `# Run chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the chart.
import math

import numpy as np

nan = float("nan")

# Each chart's data in time order: single values, or subgroups (nan marks a missing value).
charts = {
${data}
}
${grouped ? `# A subgroup's point: its "mean" or its "median".` : '# A subgroup\'s point: its "mean" or its "median" (single values are plotted as they are).'}
plot = ${JSON.stringify(plot)}


def phi(z):
    """P(Z <= z) for a standard normal Z."""
    return 0.5 * math.erfc(-z / math.sqrt(2))


def points_of(chart):
    """The points: each value, or each subgroup's mean or median (nan for a subgroup with no values),
    and the observations behind them."""
    if "values" in chart:
        x = np.array(chart["values"], dtype=float)
        return x, x
    points = []
    for group in chart["subgroups"]:
        g = np.array(group, dtype=float)
        g = g[~np.isnan(g)]
        if g.size == 0:
            points.append(nan)
        elif plot == "median":
            points.append(float(np.median(g)))
        else:
            points.append(math.fsum(g) / g.size)
    return np.array(points), np.array([v for group in chart["subgroups"] for v in group], dtype=float)


def stretches(flags):
    """Runs of equal flags, each as [flag, first, last] (positions counting from 0)."""
    out = []
    for k, flag in enumerate(flags):
        if out and out[-1][0] == flag:
            out[-1][2] = k
        else:
            out.append([flag, k, k])
    return out


def runs_about_median(x, where, median):
    """Runs above and below the median: m points above it, n on or below it (a point on the median
    belongs to the run below), N = m + n, E(R) = 1 + 2mn/N and
    Var(R) = 2mn(2mn − N) / (N²(N − 1)). Fewer runs than expected suggest clustering (p = Φ(Z)),
    more suggest mixtures (p = 1 − Φ(Z))."""
    above = x > median
    N, m = x.size, int(np.sum(above))
    n = N - m
    runs = stretches(above.tolist())
    _, first, last = max(runs, key=lambda run: run[2] - run[1])  # the first of the longest
    expected = 1 + 2 * m * n / N
    variance = 2 * m * n * (2 * m * n - N) / (N * N * (N - 1)) if N > 1 else 0.0
    z = (len(runs) - expected) / math.sqrt(variance) if variance > 0 else None
    return {
        "runs": len(runs),
        "expected": expected,
        "above": m,
        "below": n,
        "on_median": int(np.sum(x == median)),
        "longest": last - first + 1,
        "first": int(where[first]),
        "last": int(where[last]),
        "z": z,
        "clustering": None if z is None else phi(z),
        "mixtures": None if z is None else phi(-z),
    }


def runs_up_down(x, where):
    """Runs up and runs down: a step to an equal value belongs to a run down. E(V) = (2N − 1)/3 and
    Var(V) = (16N − 29)/90. Fewer runs than expected suggest trends (p = Φ(Z)), more suggest
    oscillation (p = 1 − Φ(Z)). The longest run counts its points, one more than its steps."""
    N = x.size
    if N < 2:
        return None
    steps = np.diff(x)
    runs = stretches((steps > 0).tolist())
    _, first, last = max(runs, key=lambda run: run[2] - run[1])
    expected = (2 * N - 1) / 3
    z = (len(runs) - expected) / math.sqrt((16 * N - 29) / 90)
    return {
        "runs": len(runs),
        "expected": expected,
        "flat": int(np.sum(steps == 0)),
        "longest": last - first + 2,
        "first": int(where[first]),
        "last": int(where[last + 1]),
        "z": z,
        "trends": phi(z),
        "oscillation": phi(-z),
    }


def run_chart(chart):
    """The points, their median (the center line) and both tests, over the points there are."""
    points, observations = points_of(chart)
    where = np.flatnonzero(~np.isnan(points))
    x = points[where]
    out = {"N": int(np.sum(~np.isnan(observations))), "N*": int(np.sum(np.isnan(observations))), "points": points}
    if x.size == 0:
        return out | {"median": None, "about": None, "updown": None}
    median = float(np.median(x))
    return out | {"median": median, "about": runs_about_median(x, where, median), "updown": runs_up_down(x, where)}


result = {name: run_chart(chart) for name, chart in charts.items()}

p_value = lambda p: "*" if p is None else f"{p:.3f}"
for name, row in result.items():
    about, updown = row["about"], row["updown"]
    if about is None:
        print(f"{name}: no values to plot")
        continue
    print(f"{name}: median {row['median']:.6g}")
    print(f"  Runs about the median: {about['runs']} (expected {about['expected']:.4g}), longest {about['longest']}")
    print(f"    p for clustering {p_value(about['clustering'])}, for mixtures {p_value(about['mixtures'])}")
    if updown is not None:
        print(f"  Runs up or down: {updown['runs']} (expected {updown['expected']:.4g}), longest {updown['longest']}")
        print(f"    p for trends {p_value(updown['trends'])}, for oscillation {p_value(updown['oscillation'])}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for name, row in result.items():
        fig, ax = plt.subplots()
        x = np.arange(1, row["points"].size + 1)
        ax.plot(x, row["points"], "o-", color="black", markersize=3)
        if row["median"] is not None:
            ax.axhline(row["median"], color="green")
        ax.set_title(f"Run chart of {name}")
    plt.show()
`

/** The Python behind a run chart. */
export function runChartScript(worksheet: Worksheet, settings: RunChartSettings, regional: Regional): { script: PythonScript; meta: RunChartMeta; input: RunChartInput } {
  const charts = prepare(worksheet, settings, regional)
  const grouped = charts.some((chart) => chart.grouped)
  return {
    script: { code: CODE(charts.map((chart) => chart.literal).join('\n'), settings.plot, grouped), packages: ['numpy'] },
    input: { charts: charts.map((chart) => chart.data), plot: settings.plot },
    meta: { plot: settings.plot, charts: charts.map(({ name, decimals, grouped, labels, rows, observations }) => ({ name, decimals, grouped, labels, rows, observations })) },
  }
}

const isProbability = (value: unknown): value is number | null => value === null || (typeof value === 'number' && Number.isFinite(value) && value >= 0 && value <= 1)
const isPosition = (value: unknown, length: number): value is number => isCount(value) && value < length

function readAbout(value: unknown, length: number): RunsAbout | null | undefined {
  if (value === null) return null
  if (!isRecord(value)) return undefined
  const { runs, expected, above, below, on_median, longest, first, last, z, clustering, mixtures } = value
  if (![runs, above, below, on_median, longest].every(isCount) || typeof expected !== 'number' || !isPosition(first, length) || !isPosition(last, length)) return undefined
  if (!isStat(z) || !isProbability(clustering) || !isProbability(mixtures)) return undefined
  return { runs: runs as number, expected, above: above as number, below: below as number, onMedian: on_median as number, longest: longest as number, first, last, z, clustering, mixtures }
}

function readUpDown(value: unknown, length: number): RunsUpDown | null | undefined {
  if (value === null) return null
  if (!isRecord(value)) return undefined
  const { runs, expected, flat, longest, first, last, z, trends, oscillation } = value
  if (![runs, flat, longest].every(isCount) || typeof expected !== 'number' || !isPosition(first, length) || !isPosition(last, length)) return undefined
  if (!isStat(z) || !isProbability(trends) || !isProbability(oscillation)) return undefined
  return { runs: runs as number, expected, flat: flat as number, longest: longest as number, first, last, z, trends, oscillation }
}

/** The engine's result as one row per chart; null if it is not what the script returns. */
export function readRunChart(value: unknown, meta: RunChartMeta): RunChartResult | null {
  if (!isRecord(value)) return null
  const rows: RunChartRow[] = []
  for (const chart of meta.charts) {
    const row = value[chart.name]
    const length = chart.rows.length
    if (!isRecord(row) || !isCount(row.N) || !isCount(row['N*']) || !isStats(row.points, length) || !isStat(row.median)) return null
    const about = readAbout(row.about, length)
    const updown = readUpDown(row.updown, length)
    if (about === undefined || updown === undefined) return null
    rows.push({ ...chart, n: row.N, missing: row['N*'], points: row.points, median: row.median, about, updown })
  }
  const result: RunChartResult = { kind: 'run-chart', plot: meta.plot, rows }
  return isRunChartResult(result) ? result : null
}
