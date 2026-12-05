// Stat › Quality Tools › Pareto chart: the categories of defects (or causes, or costs) from the
// largest down, with the cumulative percent. The script has the categories written in (what Show
// code shows); the Rust engine (crates/statlab-engine/src/pareto.rs) counts and orders them from
// the same data, as the script does, and the app draws the chart (src/charts/pareto.ts).
import { displayValue } from '../data/format'
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { isCount, isRecord } from './controlChartResult'
import { dataDecimals, variableName } from './descriptive'
import { isParetoResult, type ParetoBar, type ParetoGroup, type ParetoResult } from './qualityResult'

export { isParetoResult, type ParetoBar, type ParetoGroup, type ParetoResult }

export interface ParetoSettings {
  /** The column of categories: one row per defect, or one per category with frequencies. */
  defects: number
  /** The column of counts (or costs) for each row; -1 counts each row once. */
  frequencies: number
  /** One chart per value of this column; -1 for a single chart. */
  by: number
  /** Once the cumulative percent passes this, the remaining categories go into Other; null keeps every category. */
  combine: number | null
}

export interface ParetoMeta {
  defects: string
  frequencies: string | null
  by: string | null
  combine: number | null
  decimals: number
}

/**
 * A cell as a category label: as the worksheet shows it, trimmed; null for a blank or missing cell.
 * Half of a surrogate pair (as LEFT can leave) becomes U+FFFD, so the label is valid text for both
 * engines.
 */
function labelOf(worksheet: Worksheet, column: number, row: number, regional: Regional): string | null {
  const source = worksheet.columns[column]
  const value = source?.values[row] ?? null
  if (!source || value === null) return null
  const text = displayValue(value, source.type, regional).trim().replace(/\p{Cs}/gu, '\ufffd')
  return text === '' ? null : text
}

/** The variables the script starts with, as plain data: the Rust engine's input (crates/statlab-engine/src/pareto.rs). */
export interface ParetoInput {
  defects: (string | null)[]
  /** Null for a missing value (nan in the script). */
  frequencies: (number | null)[] | null
  groups: (string | null)[] | null
  combine: number | null
}

const pyText = (value: string | null) => (value === null ? 'None' : JSON.stringify(value))
const pyNumber = (value: number | null) => (value === null ? 'nan' : String(value))
const finite = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? value : null)

/** A Python list, a few items to a line. */
function pyList(items: string[], perLine: number): string {
  if (items.length === 0) return '[]'
  const lines: string[] = []
  for (let i = 0; i < items.length; i += perLine) lines.push(`    ${items.slice(i, i + perLine).join(', ')},`)
  return `[\n${lines.join('\n')}\n]`
}

const CODE = (defects: string, frequencies: string, groups: string, combine: number | null) => `# Pareto chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the chart.
import math

nan = float("nan")

# The category of each row (None for a row without one).
defects = ${defects}
# How much each row counts, such as a number of defects or a cost (nan for a missing value);
# None counts every row once.
frequencies = ${frequencies}
# One chart for each value of the By variable (None for a row without one); None for one chart.
groups = ${groups}
# Once the cumulative percent passes this, the remaining categories go into one bar, Other;
# None keeps every category.
combine = ${combine === null ? 'None' : String(combine)}


def pareto(labels, counts):
    """Counts per category, from the largest down (ties in the order the categories first appear),
    with the percent and the cumulative percent of the total. Once the cumulative percent passes
    \`combine\`, the remaining categories go into Other, placed last; a single category left over
    keeps its own name. Rows without a category, or with a missing or negative count, are left out."""
    totals, missing = {}, 0
    for label, count in zip(labels, counts):
        if label is None or not count >= 0:
            missing += 1
            continue
        totals[label] = totals.get(label, 0) + count
    order = sorted(totals.items(), key=lambda item: -item[1])  # a stable sort keeps ties in order
    total = math.fsum(count for _, count in order)
    share = lambda value: 100 * value / total if total > 0 else None
    bars, cumulative = [], 0.0
    for k, (label, count) in enumerate(order):
        if combine is not None and bars and total > 0 and 100 * cumulative / total > combine and len(order) - k > 1:
            rest = math.fsum(c for _, c in order[k:])
            cumulative += rest
            bars.append({"label": None, "count": rest, "percent": share(rest), "cumulative": share(cumulative), "combined": len(order) - k})
            break
        cumulative += count
        bars.append({"label": label, "count": count, "percent": share(count), "cumulative": share(cumulative), "combined": 0})
    return {"total": total, "missing": missing, "bars": bars}


counts = [1] * len(defects) if frequencies is None else frequencies
if groups is None:
    result = {"groups": [{"name": None, **pareto(defects, counts)}], "missing_by": 0}
else:
    names = list(dict.fromkeys(g for g in groups if g is not None))  # in the order they first appear
    result = {
        "groups": [
            {"name": name, **pareto([d for d, g in zip(defects, groups) if g == name], [c for c, g in zip(counts, groups) if g == name])}
            for name in names
        ],
        "missing_by": sum(1 for g in groups if g is None),
    }

for group in result["groups"]:
    if group["name"] is not None:
        print(group["name"])
    print(f"{'Category':24}{'Count':>12}{'Percent':>10}{'Cum %':>10}")
    for bar in group["bars"]:
        label = bar["label"] if bar["label"] is not None else f"Other ({bar['combined']})"
        percent = "*" if bar["percent"] is None else f"{bar['percent']:.1f}"
        cumulative = "*" if bar["cumulative"] is None else f"{bar['cumulative']:.1f}"
        print(f"{label[:23]:24}{bar['count']:>12.6g}{percent:>10}{cumulative:>10}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for group in result["groups"]:
        bars = group["bars"]
        if not bars:
            continue
        fig, ax = plt.subplots()
        names = [b["label"] if b["label"] is not None else "Other" for b in bars]
        ax.bar(names, [b["count"] for b in bars], color="steelblue")
        right = ax.twinx()
        right.plot(names, [b["cumulative"] for b in bars], "o-", color="black")
        right.set_ylim(0, 100)
        ax.set_title("Pareto chart" + ("" if group["name"] is None else f" ({group['name']})"))
    plt.show()
`

/** The Python behind a Pareto chart, and the same data for the Rust engine. */
export function paretoScript(worksheet: Worksheet, settings: ParetoSettings, regional: Regional): { script: PythonScript; meta: ParetoMeta; input: ParetoInput } {
  const used = [settings.defects, settings.frequencies, settings.by].filter((index) => index >= 0)
  const length = Math.max(0, ...used.map((index) => worksheet.columns[index]?.values.length ?? 0))
  const rows = Array.from({ length }, (_, row) => row)
  const frequencyValues = settings.frequencies >= 0 ? rows.map((row) => worksheet.columns[settings.frequencies]?.values[row] ?? null) : null
  const input: ParetoInput = {
    defects: rows.map((row) => labelOf(worksheet, settings.defects, row, regional)),
    frequencies: frequencyValues ? frequencyValues.map(finite) : null,
    groups: settings.by >= 0 ? rows.map((row) => labelOf(worksheet, settings.by, row, regional)) : null,
    combine: settings.combine,
  }
  const defects = pyList(input.defects.map(pyText), 6)
  const frequencies = input.frequencies ? pyList(input.frequencies.map(pyNumber), 10) : 'None'
  const groups = input.groups ? pyList(input.groups.map(pyText), 6) : 'None'
  return {
    script: { code: CODE(defects, frequencies, groups, settings.combine), packages: [] },
    meta: {
      defects: variableName(worksheet, settings.defects),
      frequencies: settings.frequencies >= 0 ? variableName(worksheet, settings.frequencies) : null,
      by: settings.by >= 0 ? variableName(worksheet, settings.by) : null,
      combine: settings.combine,
      decimals: frequencyValues ? dataDecimals(frequencyValues) : 0,
    },
    input,
  }
}

/** The engine's result; null if it is not what the script returns. */
export function readPareto(value: unknown, meta: ParetoMeta): ParetoResult | null {
  if (!isRecord(value) || !Array.isArray(value.groups) || !isCount(value.missing_by)) return null
  const result: ParetoResult = { kind: 'pareto', ...meta, missingBy: value.missing_by, groups: value.groups as ParetoGroup[] }
  return isParetoResult(result) ? result : null
}
