// Graph › Dotplot and Graph › Interval plot: one or more variables, optionally split by a group
// column, as stacks of dots on a shared scale or as each mean with an interval around it. The Rust
// engine works out the numbers since R2 (crates/statlab-engine/src/spread_graphs.rs), from the same
// variables the Python script, kept for Show code, starts with; ./spreadGraphsView.ts draws them.
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { finiteOrNull, pythonValues } from './descriptive'
import { groupedSeries } from './graphs'
import { isCount, isNumbers, isRecord, isStat } from './graphsResult'
import { MOMENTS_CODE } from './pythonParts'
import type { DotplotResult, DotRow, IntervalBars, IntervalPlotResult, IntervalRow, PooledStdev } from './spreadGraphsResult'

/** More rows of dots, or intervals, than this make a graph unreadable. */
export const MAX_ROWS = 50

const HEADER = (title: string, scipy: boolean) => `# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy${scipy ? ' and SciPy' : ''}; with matplotlib installed, it also draws the graph.
import math

import numpy as np${scipy ? '\nfrom scipy import stats' : ''}

nan = float("nan")
`

interface SeriesMeta {
  variable: string
  group: string | null
  decimals: number
}

/** The rows of a script: each variable, or each variable's values in one group. */
function rowsLiteral(series: readonly (SeriesMeta & { values: readonly (number | string | null)[] })[]): string {
  return series
    .map((s) => `    {"variable": ${JSON.stringify(s.variable)}, "group": ${s.group === null ? 'None' : JSON.stringify(s.group)}, "values": [\n${pythonValues(s.values)}\n    ]},`)
    .join('\n')
}

/** The rows as plain data: the Rust engine's input. */
const rowsInput = (series: readonly (SeriesMeta & { values: readonly (number | string | null)[] })[]) =>
  series.map((s) => ({ variable: s.variable, group: s.group, values: s.values.map(finiteOrNull) }))

type RowsInput = ReturnType<typeof rowsInput>

/** The dotplot script's variables, as plain data: the Rust engine's input. */
export interface DotplotInput {
  rows: RowsInput
  decimals: number
}

/** The interval plot script's variables, as plain data: the Rust engine's input. */
export interface IntervalInput {
  rows: RowsInput
  bars: IntervalBars
  level: number
  pooled: boolean
  show_data: boolean
}

const isRows = (value: unknown, length: number): value is Record<string, unknown>[] => Array.isArray(value) && value.length === length && value.every(isRecord)

// ——— Dotplot ———

export interface DotplotMeta {
  groupName: string | null
  series: SeriesMeta[]
}

const DOTPLOT_CODE = (rows: string, groupName: string | null, decimals: number) => `${HEADER('Dotplot', false)}
# The values of each row of dots${groupName === null ? '' : `, split by ${groupName}`}; nan marks a missing value (*).
rows = [
${rows}
]
# The finest step the values are recorded to.
resolution = ${decimals === 0 ? '1.0' : `1e-${decimals}`}


${MOMENTS_CODE}

def interval_width(values, resolution):
    """The width of the intervals in which dots stack, the same for every row: the data's resolution
    when the range spans at most 60 of them, so each possible value gets its own column; otherwise
    the smallest of 1, 2 or 5 times a power of ten that is at least the range / 60."""
    if values.size == 0:
        return resolution
    spread = values.max() - values.min()
    if spread / resolution <= 60 + 1e-9:
        return resolution
    raw = spread / 60
    power = 10 ** math.floor(math.log10(raw))
    for unit in (1, 2, 5, 10):
        if unit * power >= raw * (1 - 1e-9):
            return max(float(f"{unit * power:.12g}"), resolution)


def stacks(data, width):
    """Each value goes to the interval centred on the nearest multiple of the width (halves upward)."""
    # int64, not int: Pyodide's int is 32 bits, which would stack every value past 2**31 widths together.
    k = np.floor(data / width + 0.5 + 1e-9).astype(np.int64)
    keys, counts = np.unique(k, return_counts=True)
    digits = max(0, 1 - math.floor(math.log10(width) + 1e-9))
    return {"centers": np.round(keys * width, digits), "counts": counts}


def clean(values):
    x = np.array(values, dtype=float)
    return x, np.sort(x[~np.isnan(x)])


data = [clean(r["values"]) for r in rows]
width = interval_width(np.concatenate([d for _, d in data]) if data else np.array([]), resolution)


def describe(x, d):
    mean, sd = mean_sd(d)
    row = {"N": d.size, "N*": x.size - d.size, "Mean": mean, "StDev": sd, "Minimum": nan, "Median": nan, "Maximum": nan}
    if d.size:
        row.update({"Minimum": d[0], "Median": np.median(d), "Maximum": d[-1]})
    row.update(stacks(d, width))
    return row


result = {"width": width, "rows": [describe(x, d) for x, d in data]}

print(f"Intervals of width {width:g}")
for r, row in zip(rows, result["rows"]):
    name = r["variable"] if r["group"] is None else f"{r['variable']}, {r['group']}"
    print(f"{name}: N {row['N']}, tallest stack {max(row['counts'], default=0)}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots()
    for i, row in enumerate(result["rows"]):
        for center, count in zip(row["centers"], row["counts"]):
            ax.plot([center] * count, i + 0.1 * np.arange(1, count + 1), "o", color=f"C{i}")
    ax.set_yticks(range(len(rows)), [r["variable"] if r["group"] is None else r["group"] for r in rows])
    plt.show()
`

/** The Python behind Graph › Dotplot: one row of dots per variable, or per variable and group. */
export function dotplotScript(
  worksheet: Worksheet,
  columns: readonly number[],
  groupColumn: number,
  regional: Regional,
): { script: PythonScript; meta: DotplotMeta; input: DotplotInput } {
  const { series, groupName } = groupedSeries(worksheet, columns, groupColumn, regional)
  const decimals = Math.max(0, ...series.map((s) => s.decimals))
  return {
    script: { code: DOTPLOT_CODE(rowsLiteral(series), groupName, decimals), packages: ['numpy'] },
    meta: { groupName, series: series.map(({ variable, group, decimals }) => ({ variable, group, decimals })) },
    input: { rows: rowsInput(series), decimals },
  }
}

export function readDotplot(value: unknown, meta: DotplotMeta): DotplotResult | null {
  if (!isRecord(value) || !(typeof value.width === 'number' && value.width > 0) || !isRows(value.rows, meta.series.length)) return null
  const rows: DotRow[] = []
  for (const [i, series] of meta.series.entries()) {
    const row = (value.rows as Record<string, unknown>[])[i]
    if (!isCount(row.N) || !isCount(row['N*']) || !['Mean', 'StDev', 'Minimum', 'Median', 'Maximum'].every((key) => isStat(row[key]))) return null
    if (!isNumbers(row.centers) || !Array.isArray(row.counts) || !row.counts.every(isCount) || row.counts.length !== row.centers.length) return null
    rows.push({
      ...series,
      n: row.N,
      missing: row['N*'],
      mean: row.Mean as number | null,
      stdev: row.StDev as number | null,
      minimum: row.Minimum as number | null,
      median: row.Median as number | null,
      maximum: row.Maximum as number | null,
      centers: row.centers,
      counts: row.counts as number[],
    })
  }
  return { kind: 'dotplot', groupName: meta.groupName, width: value.width, rows }
}

// ——— Interval plot ———

export interface IntervalSettings {
  bars: IntervalBars
  /** The confidence level in percent, for confidence intervals. */
  level: number
  /** Whether each variable's groups share a pooled standard deviation. */
  pooled: boolean
  /** Whether the graph shows the values behind each interval. */
  showData: boolean
}

export interface IntervalMeta extends Omit<IntervalSettings, 'level'> {
  level: number | null
  groupName: string | null
  series: SeriesMeta[]
}

const INTERVAL_CODE = (rows: string, groupName: string | null, settings: IntervalMeta) => `${HEADER('Interval plot', true)}
# The values behind each interval${groupName === null ? '' : `, split by ${groupName}`}; nan marks a missing value (*).
rows = [
${rows}
]
# "ci": a confidence interval for the mean, x̄ ± t × s/√n; "se": the mean ± 1 standard error, x̄ ± s/√n.
bars = "${settings.bars}"
level = ${settings.level ?? 95}
# Whether each variable's groups share one pooled standard deviation.
pooled = ${settings.pooled ? 'True' : 'False'}
show_data = ${settings.showData ? 'True' : 'False'}


${MOMENTS_CODE}

def clean(values):
    x = np.array(values, dtype=float)
    return x, np.sort(x[~np.isnan(x)])


data = [clean(r["values"]) for r in rows]
summaries = [(d.size,) + mean_sd(d) for _, d in data]

# The pooled standard deviation of each variable's groups, √(Σ(n − 1)s² / Σ(n − 1)), on Σ(n − 1)
# degrees of freedom; groups of one value add nothing to it.
pool = {}
for r, (n, mean, sd) in zip(rows, summaries):
    ss, df = pool.get(r["variable"], (0.0, 0))
    if n > 1:
        ss, df = ss + (n - 1) * sd**2, df + n - 1
    pool[r["variable"]] = (ss, df)
pool = {name: {"StDev": math.sqrt(ss / df) if df else nan, "DF": df} for name, (ss, df) in pool.items()}


def interval(r, n, mean, sd):
    s, df = (pool[r["variable"]]["StDev"], pool[r["variable"]]["DF"]) if pooled else (sd, n - 1)
    if n == 0 or not s >= 0 or df < 1:
        return nan, nan, (df if df >= 1 else None)
    factor = stats.t.ppf(1 - (1 - level / 100) / 2, df) if bars == "ci" else 1.0
    half = factor * s / math.sqrt(n)
    return mean - half, mean + half, df


result = {"rows": [], "pooled": pool if pooled else None}
for r, (x, d), (n, mean, sd) in zip(rows, data, summaries):
    lower, upper, df = interval(r, n, mean, sd)
    row = {"N": n, "N*": x.size - n, "Mean": mean, "StDev": sd, "SE Mean": sd / math.sqrt(n) if n > 1 else nan, "DF": df, "Lower": lower, "Upper": upper}
    if show_data:
        row["values"] = d
    result["rows"].append(row)

for r, row in zip(rows, result["rows"]):
    name = r["variable"] if r["group"] is None else f"{r['variable']}, {r['group']}"
    print(f"{name}: N {row['N']}, mean {row['Mean']:.6g}, interval {row['Lower']:.6g} to {row['Upper']:.6g}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots()
    means = np.array([row["Mean"] for row in result["rows"]])
    lower = np.array([row["Lower"] for row in result["rows"]])
    upper = np.array([row["Upper"] for row in result["rows"]])
    ax.errorbar(range(len(rows)), means, yerr=[means - lower, upper - means], fmt="o", capsize=6)
    ax.set_xticks(range(len(rows)), [r["variable"] if r["group"] is None else r["group"] for r in rows])
    plt.show()
`

/** The Python behind Graph › Interval plot. */
export function intervalScript(
  worksheet: Worksheet,
  columns: readonly number[],
  groupColumn: number,
  settings: IntervalSettings,
  regional: Regional,
): { script: PythonScript; meta: IntervalMeta; input: IntervalInput } {
  const { series, groupName } = groupedSeries(worksheet, columns, groupColumn, regional)
  const meta: IntervalMeta = {
    bars: settings.bars,
    level: settings.bars === 'ci' ? settings.level : null,
    // Pooling needs groups to pool.
    pooled: settings.pooled && groupName !== null,
    showData: settings.showData,
    groupName,
    series: series.map(({ variable, group, decimals }) => ({ variable, group, decimals })),
  }
  const input = { rows: rowsInput(series), bars: meta.bars, level: meta.level ?? 95, pooled: meta.pooled, show_data: meta.showData }
  return { script: { code: INTERVAL_CODE(rowsLiteral(series), groupName, meta), packages: ['numpy', 'scipy'] }, meta, input }
}

export function readInterval(value: unknown, meta: IntervalMeta): IntervalPlotResult | null {
  if (!isRecord(value) || !isRows(value.rows, meta.series.length)) return null
  const rows: IntervalRow[] = []
  for (const [i, series] of meta.series.entries()) {
    const row = (value.rows as Record<string, unknown>[])[i]
    if (!isCount(row.N) || !isCount(row['N*']) || !['Mean', 'StDev', 'SE Mean', 'Lower', 'Upper'].every((key) => isStat(row[key])) || !(row.DF === null || isCount(row.DF))) return null
    if (meta.showData && !isNumbers(row.values)) return null
    rows.push({
      ...series,
      n: row.N,
      missing: row['N*'],
      mean: row.Mean as number | null,
      stdev: row.StDev as number | null,
      se: row['SE Mean'] as number | null,
      df: row.DF as number | null,
      lower: row.Lower as number | null,
      upper: row.Upper as number | null,
      ...(meta.showData ? { values: row.values as number[] } : {}),
    })
  }
  let pooled: PooledStdev[] | null = null
  if (meta.pooled) {
    if (!isRecord(value.pooled)) return null
    pooled = []
    for (const variable of new Set(meta.series.map((s) => s.variable))) {
      const entry = value.pooled[variable]
      if (!isRecord(entry) || !isStat(entry.StDev) || !isCount(entry.DF)) return null
      pooled.push({ variable, stdev: entry.StDev, df: entry.DF })
    }
  }
  return { kind: 'interval-plot', groupName: meta.groupName, bars: meta.bars, level: meta.level, pooled, showData: meta.showData, rows }
}
