// Stat › Basic Statistics › Graphical summary: for each column, the Anderson-Darling normality test,
// the usual statistics with skewness and kurtosis, confidence intervals for the mean, median and
// standard deviation, and the histogram, boxplot and interval plot that go with them.
// The engine computes every number (Rust, crates/statlab-engine/src/graphical_summary.rs, translated
// from the Python below, which Show code keeps); ./graphicalSummaryView.ts draws them.
import type { Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { dataDecimals, finiteOrNull, pythonValues, variableName } from './descriptive'
import type { PValue } from './normality'
import { BINS_CODE, BOX_CODE, MOMENTS_CODE, QUARTILES_CODE } from './pythonParts'

export const SUMMARY_STATISTICS = [
  'N',
  'N*',
  'A2',
  'P',
  'Mean',
  'StDev',
  'Variance',
  'Skewness',
  'Kurtosis',
  'Minimum',
  'Q1',
  'Median',
  'Q3',
  'Maximum',
  'Mean lower',
  'Mean upper',
  'Median lower',
  'Median upper',
  'StDev lower',
  'StDev upper',
  'Whisker low',
  'Whisker high',
] as const
export type SummaryStatistic = (typeof SUMMARY_STATISTICS)[number]

export interface SummaryRow {
  name: string
  decimals: number
  stats: Record<SummaryStatistic, number | null>
  /** The Anderson-Darling p-value, or its bound. */
  p: PValue | null
  outliers: number[]
  bins: { edges: number[]; counts: number[] }
}

export interface GraphicalSummaryResult {
  kind: 'graphical-summary'
  /** As a fraction: 0.95. */
  confidence: number
  rows: SummaryRow[]
}

export const CONFIDENCE_LEVELS = [0.9, 0.95, 0.99] as const

const CODE = (columns: string, decimals: string, confidence: number) => `# Graphical summary, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import stats

nan = float("nan")

# The columns summarized; nan marks a missing value (*).
columns = {
${columns}
}
# Decimals each column is recorded to, which sets the narrowest histogram bar.
decimals = {${decimals}}
confidence = ${confidence}


${MOMENTS_CODE}

${QUARTILES_CODE}

${BOX_CODE}

${BINS_CODE}

def anderson_darling(data, mean, sd):
    """A² against a normal with the sample mean and standard deviation, and its p-value from
    A*² = A²(1 + 0.75/n + 2.25/n²) (D'Agostino and Stephens, 1986, table 4.9)."""
    n = data.size
    z = (data - mean) / sd
    i = np.arange(1, n + 1)
    a2 = -n - np.sum((2 * i - 1) * (stats.norm.logcdf(z) + stats.norm.logsf(z[::-1]))) / n
    a = a2 * (1 + 0.75 / n + 2.25 / n**2)
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a**2)
    elif a > 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a**2)
    elif a > 0.2:
        p = 1 - math.exp(-8.318 + 42.796 * a - 59.938 * a**2)
    else:
        p = 1 - math.exp(-13.436 + 101.14 * a - 223.73 * a**2)
    # Below 0.005 the approximation is too rough to give more than a bound.
    return a2, (0.005, "<") if p < 0.005 else (min(p, 1.0), None)


def median_interval(data, level):
    """The median's interval by nonlinear interpolation between order statistics (Hettmansperger and
    Sheather, 1986): d is the deepest order statistic whose interval [x(d), x(n−d+1)] still covers the
    median with the confidence asked for. nan when even the minimum and maximum cover less."""
    n = data.size
    coverage = lambda d: 1 - 2 * stats.binom.cdf(d - 1, n, 0.5)
    if n < 2 or coverage(1) < level:
        return nan, nan
    d = 1
    while d + 1 <= n // 2 and coverage(d + 1) >= level:
        d += 1
    above, below = coverage(d), coverage(d + 1)
    share = (above - level) / (above - below)
    lam = (n - d) * share / (d + (n - 2 * d) * share)
    return data[d - 1] + lam * (data[d] - data[d - 1]), data[n - d] - lam * (data[n - d] - data[n - d - 1])


def summarize(values, resolution):
    x = np.array(values, dtype=float)
    data = np.sort(x[~np.isnan(x)])
    n = data.size
    s = dict.fromkeys(${JSON.stringify(SUMMARY_STATISTICS)}, nan)
    s.update({"N": n, "N*": x.size - n})
    summary = {"stats": s, "bound": None, "outliers": [], "bins": histogram(data, resolution)}
    if n == 0:
        return summary
    mean, sd = mean_sd(data)
    q1, median, q3 = quartiles(data)
    whiskers = box(data, q1, q3)
    s.update({"Mean": mean, "StDev": sd, "Variance": sd**2, "Minimum": data[0], "Q1": q1, "Median": median, "Q3": q3, "Maximum": data[-1]})
    s.update({"Whisker low": whiskers["low"], "Whisker high": whiskers["high"]})
    summary["outliers"] = whiskers["outliers"]
    alpha = 1 - confidence
    if n >= 2:
        # Student's t interval for the mean; chi-square interval for the standard deviation.
        half = stats.t.ppf(1 - alpha / 2, n - 1) * sd / math.sqrt(n)
        s.update({"Mean lower": mean - half, "Mean upper": mean + half})
        s["StDev lower"] = sd * math.sqrt((n - 1) / stats.chi2.ppf(1 - alpha / 2, n - 1))
        s["StDev upper"] = sd * math.sqrt((n - 1) / stats.chi2.ppf(alpha / 2, n - 1))
        s["Median lower"], s["Median upper"] = median_interval(data, confidence)
    if n >= 3 and sd > 0:
        # Skewness and kurtosis with the usual small-sample adjustments (G1 and G2).
        s["Skewness"] = stats.skew(data, bias=False)
        s["Kurtosis"] = stats.kurtosis(data, bias=False) if n >= 4 else nan
        s["A2"], (s["P"], summary["bound"]) = anderson_darling(data, mean, sd)
    return summary


result = {name: summarize(values, 10.0 ** -decimals[name]) for name, values in columns.items()}

for name, summary in result.items():
    s = summary["stats"]
    p = "*" if math.isnan(s["P"]) else f"{summary['bound'] or ''}{s['P']:.3f}"
    print(f"{name}: N {s['N']}, mean {s['Mean']:.6g}, StDev {s['StDev']:.6g}, A² {s['A2']:.4f}, P-value {p}")
    print(f"  {confidence:.0%} CI: mean {s['Mean lower']:.6g} to {s['Mean upper']:.6g}, median {s['Median lower']:.6g} to {s['Median upper']:.6g}, StDev {s['StDev lower']:.6g} to {s['StDev upper']:.6g}")
`

/** The Python that summarizes numeric columns, with their data written in. */
export function graphicalSummaryScript(
  worksheet: Worksheet,
  columns: readonly number[],
  confidence: number,
): { script: PythonScript; meta: SummaryMeta; input: GraphicalSummaryInput } {
  const variables = columns.map((index) => ({ name: variableName(worksheet, index), decimals: dataDecimals(worksheet.columns[index]?.values ?? []) }))
  const literal = columns.map((index, i) => `    ${JSON.stringify(variables[i].name)}: [\n${pythonValues(worksheet.columns[index]?.values ?? [])}\n    ],`).join('\n')
  const decimals = variables.map((variable) => `${JSON.stringify(variable.name)}: ${variable.decimals}`).join(', ')
  const input = {
    columns: columns.map((index, i) => ({ name: variables[i].name, values: (worksheet.columns[index]?.values ?? []).map(finiteOrNull), decimals: variables[i].decimals })),
    confidence,
  }
  return { script: { code: CODE(literal, decimals, confidence), packages: ['numpy', 'scipy'] }, meta: { variables, confidence }, input }
}

/** The variables the script starts with, as plain data: the Rust engine's input (crates/statlab-engine/src/graphical_summary.rs). */
export interface GraphicalSummaryInput {
  columns: { name: string; values: (number | null)[]; decimals: number }[]
  confidence: number
}

export interface SummaryMeta {
  variables: { name: string; decimals: number }[]
  confidence: number
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value)
const isStat = (value: unknown): value is number | null => value === null || isNumber(value)
const isCount = (value: unknown): value is number => Number.isInteger(value) && (value as number) >= 0
const isNumbers = (value: unknown): value is number[] => Array.isArray(value) && value.every(isNumber)
const isBins = (value: unknown): value is SummaryRow['bins'] =>
  isRecord(value) &&
  isNumbers(value.edges) &&
  Array.isArray(value.counts) &&
  value.counts.every(isCount) &&
  (value.edges.length === 0 ? value.counts.length === 0 : value.edges.length === value.counts.length + 1)
const isStats = (value: unknown): value is SummaryRow['stats'] => isRecord(value) && SUMMARY_STATISTICS.every((s) => isStat(value[s])) && isCount(value.N) && isCount(value['N*'])

/** The engine's result, one row per column; null if it is not what the script returns. */
export function readGraphicalSummary(value: unknown, meta: SummaryMeta): GraphicalSummaryResult | null {
  if (!isRecord(value)) return null
  const rows: SummaryRow[] = []
  for (const variable of meta.variables) {
    const summary = value[variable.name]
    if (!isRecord(summary) || !isStats(summary.stats) || !isNumbers(summary.outliers) || !isBins(summary.bins)) return null
    const { bound } = summary
    if (bound !== null && bound !== '<') return null
    const stats = Object.fromEntries(SUMMARY_STATISTICS.map((s) => [s, (summary.stats as Record<string, unknown>)[s]])) as SummaryRow['stats']
    rows.push({ ...variable, stats, p: stats.P === null ? null : { value: stats.P, bound }, outliers: summary.outliers, bins: summary.bins })
  }
  return { kind: 'graphical-summary', confidence: meta.confidence, rows }
}

/** Whether a value read from a project file is a complete graphical summary. */
export function isGraphicalSummaryResult(value: unknown): value is GraphicalSummaryResult {
  if (!isRecord(value) || value.kind !== 'graphical-summary' || !isNumber(value.confidence) || !(value.confidence > 0 && value.confidence < 1)) return false
  if (!Array.isArray(value.rows)) return false
  return value.rows.every(
    (row: unknown) =>
      isRecord(row) &&
      typeof row.name === 'string' &&
      isCount(row.decimals) &&
      (row.decimals as number) <= 10 &&
      isStats(row.stats) &&
      (row.p === null || (isRecord(row.p) && isNumber(row.p.value) && (row.p.bound === null || row.p.bound === '<'))) &&
      isNumbers(row.outliers) &&
      isBins(row.bins),
  )
}
