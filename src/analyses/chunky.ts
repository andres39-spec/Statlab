// Stat › Quality Tools › Chunky-data check: whether the data were recorded finely enough to show
// the process's variation, by Wheeler's rule ("What is Chunky Data?", Quality Digest manuscript
// 235): count the values the range can take (multiples of the measurement increment, zero
// included) within the range chart's limits. The script has the data written in (what Show code
// shows); Python finds the increment, the limits and the count, and the app draws the range chart
// with the possible values (src/charts/controlChart.ts).
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { columnSubgroups, rowSubgroups, type SubgroupSpec } from './controlData'
import { isCount, isRecord, isStat, isStats } from './controlChartResult'
import { RANGE_CONSTANTS } from './controlPython'
import { dataDecimals, pythonValues, variableName } from './descriptive'
import type { QualitySeries } from './runChart'
import { isChunkyResult, type ChunkyLimits, type ChunkyResult, type ChunkyRow } from './qualityResult'

export { isChunkyResult, type ChunkyLimits, type ChunkyResult, type ChunkyRow }

export interface ChunkySettings {
  layout: 'column' | 'rows'
  /** Column layout: one check per column. Rows layout: the columns that hold one subgroup per row (one check). */
  columns: number[]
  /** Column layout: the subgroup size (1 for single values, checked on their moving ranges) or a subgroup ID column. */
  subgroup: SubgroupSpec
  /** The measurement increment, such as 0.01; null finds it in the data. */
  increment: number | null
}

interface PreparedCheck {
  name: string
  decimals: number
  individual: boolean
  labels: string[] | null
  rows: [number, number][]
  literal: string
  /** The same data as plain values, for the Rust engine. */
  data: QualitySeries
}

/** The chunky-data check script's variables, as plain data: the Rust engine's input. */
export interface ChunkyInput {
  charts: QualitySeries[]
  increment: number | null
}

export interface ChunkyMeta {
  given: boolean
  checks: Omit<PreparedCheck, 'literal' | 'data'>[]
}

const pythonNumber = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? String(value) : 'nan')
const asNumber = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? value : null)

function prepare(worksheet: Worksheet, settings: ChunkySettings, regional: Regional): PreparedCheck[] {
  const sets =
    settings.layout === 'rows'
      ? [{ name: settings.columns.map((index) => variableName(worksheet, index)).join(', '), values: settings.columns.flatMap((index) => worksheet.columns[index]?.values ?? []), data: rowSubgroups(worksheet, settings.columns) }]
      : settings.columns.map((index) => ({ name: variableName(worksheet, index), values: worksheet.columns[index]?.values ?? [], data: columnSubgroups(worksheet, index, settings.subgroup, regional) }))
  return sets.map(({ name, values, data }) => {
    // Single values (subgroups of one, without an ID column) are checked on their moving ranges.
    const individual = data.labels === null && data.subgroups.every((group) => group.length <= 1)
    const literal = individual
      ? `    ${JSON.stringify(name)}: {\n        "values": [\n${pythonValues(data.subgroups.map((group) => group[0] ?? null))}\n        ],\n    },`
      : `    ${JSON.stringify(name)}: {\n        "subgroups": [\n${data.subgroups.map((group) => `            [${group.map(pythonNumber).join(', ')}],`).join('\n')}\n        ],\n    },`
    const plain: QualitySeries = individual ? { name, values: data.subgroups.map((group) => asNumber(group[0] ?? null)) } : { name, subgroups: data.subgroups.map((group) => group.map(asNumber)) }
    return { name, decimals: dataDecimals(values), individual, labels: data.labels, rows: data.rows, literal, data: plain }
  })
}

/** The measurement increment found in the data. */
export const INCREMENT_OF = `def increment_of(values):
    """The step between recorded values: the greatest common divisor of their differences, from the
    values as written to 12 significant digits (so 0.1 + 0.2 counts as 0.3). None if all are equal."""
    if not values:
        return None
    decimals = [Decimal(f"{v:.12g}") for v in values]
    exponent = min(d.as_tuple().exponent for d in decimals)
    whole = [int(d.scaleb(-exponent)) for d in decimals]
    step = 0
    for w in whole:
        step = math.gcd(step, w - whole[0])
    return float(Decimal(step).scaleb(exponent)) if step else None`

/** Wheeler's count and his verdict. */
export const POSSIBLE_VALUES = `def possible_values(increment, lcl, ucl):
    """The values the range can take, multiples of the increment with zero included, from the lower
    limit (from zero when the chart has none) up to the upper limit, limits included."""
    if increment is None:
        return 1  # all the values are equal: the only range is zero
    first = math.ceil((lcl if lcl is not None else 0) / increment - 1e-9)
    last = math.floor(ucl / increment + 1e-9)
    return max(0, last - first + 1)


def verdict(count, n):
    """Wheeler's rule: with subgroups of 2 and with moving ranges, three or fewer possible values
    mean chunky data and four is the borderline; with subgroups of 3 or more, four or fewer mean
    chunky data and five is the borderline. Fewer than the threshold is severe chunkiness."""
    threshold = 3 if n == 2 else 4
    if count > threshold + 1:
        return "adequate"
    if count == threshold + 1:
        return "borderline"
    return "chunky" if count == threshold else "severe"`

const CODE = (data: string, increment: number | null) => `# Chunky-data check, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
#
# Data are chunky when they are recorded too coarsely to show the process's variation: the range
# chart then has too few possible values within its limits (Donald J. Wheeler, "What is Chunky
# Data?", Quality Digest, manuscript 235).
import math
from decimal import Decimal

import numpy as np

nan = float("nan")

# Each check's data: single values (checked on their moving ranges) or subgroups, in time order;
# nan marks a missing value.
charts = {
${data}
}
# The measurement increment, such as 0.01; None finds it in the data.
increment = ${increment === null ? 'None' : String(increment)}


${RANGE_CONSTANTS}


${INCREMENT_OF}


${POSSIBLE_VALUES}


def check(chart):
    """The range chart, point by point, from σ within subgroups estimated by the average range
    (weighted by d2²/d3² when the subgroups differ in size), and the possible values of the range
    within its limits for each subgroup size."""
    if "values" in chart:
        x = np.array(chart["values"], dtype=float)
        data = x[~np.isnan(x)]
        # The moving range of each value and the one before; none where either is missing.
        ranges = np.concatenate(([nan], np.abs(np.diff(x))))
        sizes = np.where(np.isnan(ranges), 0, 2)
        observed, missing = data.size, x.size - data.size
    else:
        groups = [np.array(g, dtype=float) for g in chart["subgroups"]]
        present = [g[~np.isnan(g)] for g in groups]
        data = np.concatenate(present) if present else np.array([])
        ranges = np.array([np.ptp(g) if g.size >= 2 else nan for g in present])
        sizes = np.array([g.size if g.size >= 2 else 0 for g in present])
        observed, missing = data.size, sum(g.size for g in groups) - data.size
    step = increment if increment is not None else increment_of(data.tolist())
    out = {
        "N": observed,
        "N*": missing,
        "increment": step,
        "distinct": len({f"{v:.12g}" for v in data}),
        "ranges": ranges,
    }
    used = np.flatnonzero(sizes >= 2)
    if used.size == 0:
        blank = np.full(ranges.size, nan)
        return out | {"sigma": None, "center": blank, "ucl": blank, "lcl": blank, "limits": []}
    d2, d3 = np.array([range_constants(int(n)) for n in sizes[used]]).T
    weights = d2**2 / d3**2
    sigma = float(np.sum(weights * ranges[used] / d2) / np.sum(weights))
    center, ucl, lcl = (np.full(ranges.size, nan) for _ in range(3))
    limits = []
    for n in sorted({int(n) for n in sizes[used]}):
        d2n, d3n = range_constants(n)
        upper, lower = (d2n + 3 * d3n) * sigma, (d2n - 3 * d3n) * sigma
        lower = lower if lower > 0 else None
        points = used[sizes[used] == n]
        center[points], ucl[points], lcl[points] = d2n * sigma, upper, nan if lower is None else lower
        count = possible_values(step, lower, upper)
        limits.append({
            "n": n,
            "ranges": int(points.size),
            "zeros": int(np.sum(ranges[points] == 0)),
            "center": d2n * sigma,
            "ucl": upper,
            "lcl": lower,
            "values": count,
            "verdict": verdict(count, n),
        })
    return out | {"sigma": sigma, "center": center, "ucl": ucl, "lcl": lcl, "limits": limits}


result = {name: check(chart) for name, chart in charts.items()}

for name, row in result.items():
    step = "none (all values equal)" if row["increment"] is None else f"{row['increment']:.12g}"
    print(f"{name}: increment {step}, {row['distinct']} different values")
    for limits in row["limits"]:
        kind = "moving ranges" if "values" in charts[name] else f"subgroups of {limits['n']}"
        print(f"  {kind}: {limits['values']} possible values within the limits (UCL {limits['ucl']:.6g}): {limits['verdict']}")
`

/** The Python behind a chunky-data check. */
export function chunkyScript(worksheet: Worksheet, settings: ChunkySettings, regional: Regional): { script: PythonScript; meta: ChunkyMeta; input: ChunkyInput } {
  const checks = prepare(worksheet, settings, regional)
  const increment = settings.increment !== null && Number.isFinite(settings.increment) && settings.increment > 0 ? settings.increment : null
  return {
    script: { code: CODE(checks.map((check) => check.literal).join('\n'), increment), packages: ['numpy'] },
    input: { charts: checks.map((check) => check.data), increment },
    meta: { given: increment !== null, checks: checks.map(({ name, decimals, individual, labels, rows }) => ({ name, decimals, individual, labels, rows })) },
  }
}

/** The engine's result as one row per check; null if it is not what the script returns. */
export function readChunky(value: unknown, meta: ChunkyMeta): ChunkyResult | null {
  if (!isRecord(value)) return null
  const rows: ChunkyRow[] = []
  for (const check of meta.checks) {
    const row = value[check.name]
    const length = check.rows.length
    if (!isRecord(row) || !isCount(row.N) || !isCount(row['N*']) || !isStat(row.increment) || !isCount(row.distinct) || !isStat(row.sigma)) return null
    if (![row.ranges, row.center, row.ucl, row.lcl].every((list) => isStats(list, length)) || !Array.isArray(row.limits)) return null
    rows.push({
      ...check,
      n: row.N,
      missing: row['N*'],
      increment: row.increment,
      given: meta.given,
      distinct: row.distinct,
      sigma: row.sigma,
      ranges: row.ranges as (number | null)[],
      center: row.center as (number | null)[],
      ucl: row.ucl as (number | null)[],
      lcl: row.lcl as (number | null)[],
      limits: row.limits as ChunkyLimits[],
    })
  }
  const result: ChunkyResult = { kind: 'chunky', rows }
  return isChunkyResult(result) ? result : null
}
