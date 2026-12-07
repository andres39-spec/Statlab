// Graph › Bar chart and Graph › Pie chart: counts, totals or other statistics by category. The
// script has the data written in (what Show code shows); Python counts and summarizes, and the
// app draws the charts (src/charts/barChart.ts and pieChart.ts).
import { displayValue } from '../data/format'
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import {
  isBarChartResult,
  isPieChartResult,
  MAX_NAMED_SLICES,
  type BarChartResult,
  type BarLayout,
  type BarPercent,
  type BarSource,
  type BarStat,
  type CategoryOrder,
  type PieChartResult,
  type PieLabels,
  type PieSource,
} from './categoryGraphsResult'
import { isRecord } from './graphsResult'
import { dataDecimals, finiteOrNull, variableName } from './descriptive'

export { isBarChartResult, isPieChartResult, type BarChartResult, type PieChartResult }

export interface BarChartSettings {
  bars: BarSource
  /** The variables: summarized (a function) or plotted as they are (a table); none for counts. */
  ys: number[]
  /** The statistic of a function of a variable. */
  stat: BarStat
  /** Up to two category columns: the first sets the bars along the axis, the second the bars within each. */
  categories: number[]
  layout: BarLayout
  percent: BarPercent
  order: CategoryOrder
  /** Write each bar's value on it. */
  labels: boolean
}

export interface PieChartSettings {
  pies: PieSource
  /** Columns of categories to count, or columns of values: a pie each. */
  columns: number[]
  /** For values from a table, the column naming each row's slice; -1 for counts. */
  categories: number
  /** One pie per value of this column; -1 for none. */
  by: number
  order: CategoryOrder
  /** Slices under this percent of the pie go into Other; null keeps them. */
  combine: number | null
  labels: PieLabels
}

export type BarChartMeta = Pick<BarChartResult, 'bars' | 'stat' | 'yNames' | 'categoryNames' | 'layout' | 'percent' | 'order' | 'labels' | 'decimals'>
export type PieChartMeta = Pick<PieChartResult, 'pies' | 'categoryName' | 'byName' | 'order' | 'combine' | 'labels' | 'decimals'>

// ——— Categories ———

/** A cell as a category: as the worksheet shows it, trimmed; null for a blank or missing cell. */
function labelOf(value: CellValue, type: Worksheet['columns'][number]['type'], regional: Regional): string | null {
  if (value === null) return null
  const text = displayValue(value, type, regional).trim()
  return text === '' ? null : text
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

export interface CategoryColumn {
  name: string
  /** Each row's category; null for a row without one. */
  labels: (string | null)[]
  /**
   * The categories in order: as they first appear for `worksheet`; otherwise numbers and dates
   * ascending and text alphabetically, with numbers inside text compared as numbers.
   */
  levels: string[]
}

export function categoryColumn(worksheet: Worksheet, index: number, regional: Regional, order: CategoryOrder): CategoryColumn {
  const column = worksheet.columns[index]
  const values = column?.values ?? []
  const type = column?.type ?? 'text'
  const labels = values.map((value) => labelOf(value, type, regional))
  const first = new Map<string, CellValue>()
  values.forEach((value, row) => {
    const label = labels[row]
    if (label !== null && !first.has(label)) first.set(label, value)
  })
  const levels = [...first.keys()]
  if (order !== 'worksheet') {
    if (type === 'text') levels.sort((a, b) => collator.compare(a, b))
    else levels.sort((a, b) => Number(first.get(a)) - Number(first.get(b)))
  }
  return { name: variableName(worksheet, index), labels, levels }
}

// ——— Python literals ———

const pyText = (value: string | null) => (value === null ? 'None' : JSON.stringify(value))
const pyNumber = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? String(value) : 'nan')

/** A Python list, a few items to a line, indented under its parent. */
function pyList(items: string[], perLine: number, indent: string): string {
  if (items.length === 0) return '[]'
  const lines: string[] = []
  for (let i = 0; i < items.length; i += perLine) lines.push(`${indent}    ${items.slice(i, i + perLine).join(', ')},`)
  return `[\n${lines.join('\n')}\n${indent}]`
}

const pyLabels = (labels: (string | null)[], indent: string) => pyList(labels.map(pyText), 6, indent)
const pyCategory = (c: CategoryColumn, indent: string) =>
  `(${JSON.stringify(c.name)}, ${pyLabels(c.labels, indent)}, ${pyList(c.levels.map(pyText), 6, indent)})`
const pyValues = (values: readonly CellValue[], indent: string) => pyList(values.map(pyNumber), 10, indent)

// ——— Rust inputs ———

/** A category variable as the scripts write it, as plain data. */
type CategoryInput = Pick<CategoryColumn, 'name' | 'labels' | 'levels'>
const categoryInput = (c: CategoryColumn): CategoryInput => ({ name: c.name, labels: c.labels, levels: c.levels })
const valuesInput = (worksheet: Worksheet, index: number) => ({ name: variableName(worksheet, index), values: (worksheet.columns[index]?.values ?? []).map(finiteOrNull) })

/** The bar chart script's variables, as plain data: the Rust engine's input. */
export interface BarChartInput {
  bars: BarSource
  stat: BarStat
  ys: { name: string; values: (number | null)[] }[]
  categories: CategoryInput[]
  order: CategoryOrder
  percent: BarPercent
  layout: BarLayout
}

/** The pie chart script's variables, as plain data: the Rust engine's input. Each column is a
 * category variable for counts, or a column of values for a table. */
export interface PieChartInput {
  pies: PieSource
  columns: (CategoryInput | { name: string; values: (number | null)[] })[]
  categories: CategoryInput | null
  by: CategoryInput | null
  order: CategoryOrder
  combine: number | null
}

// ——— Bar chart ———

const BAR_CODE = (bars: BarSource, stat: BarStat, ys: string, categories: string, order: CategoryOrder, percent: BarPercent, layout: BarLayout) => `# Bar chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the chart.
import math
import statistics

nan = float("nan")

# What the bars show: "counts" of the rows in each category, a "function" (statistic) of each
# variable, or the values of a "table" as they are (added up when a category has several rows).
bars = ${JSON.stringify(bars)}
# The statistic: sum, mean, median, minimum, maximum, stdev (the sample standard deviation),
# count (of values) or missing (the number of missing values).
stat = ${JSON.stringify(stat)}
# The variables: each one's name and values (nan for a missing value).
ys = ${ys}
# The category variables, the first for the bars along the axis and the second for the bars
# within each: each one's name, each row's category (None for a row without one) and the order
# of the categories.
categories = ${categories}
# "increasing" or "decreasing" sort the bars along the axis by size (by the total of the bars
# within each), ties in the order above; anything else keeps the order above.
order = ${JSON.stringify(order)}
# "total": each bar as a percent of all bars; "category": as a percent of its category's bars.
percent = ${JSON.stringify(percent)}
# The bars within each category side by side ("cluster") or stacked ("stack"); for the drawing.
layout = ${JSON.stringify(layout)}


def statistic(values):
    """The statistic of one bar's values; None when there is none."""
    present = [v for v in values if not math.isnan(v)]
    if stat == "count":
        return len(present)
    if stat == "missing":
        return len(values) - len(present)
    if not present:
        return None
    if stat == "sum":
        return math.fsum(present)
    if stat == "mean":
        return math.fsum(present) / len(present)
    if stat == "median":
        return statistics.median(present)
    if stat == "minimum":
        return min(present)
    if stat == "maximum":
        return max(present)
    return statistics.stdev(present) if len(present) > 1 else None


def at(values, row, missing=None):
    return values[row] if row < len(values) else missing


length = max(len(values) for values in [y for _, y in ys] + [labels for _, labels, _ in categories])
# Rows without a category are left out.
rows = [r for r in range(length) if all(at(labels, r) is not None for _, labels, _ in categories)]
missing = length - len(rows)
present = [{at(labels, r) for r in rows} for _, labels, _ in categories]
used = [[level for level in levels if level in seen] for (_, _, levels), seen in zip(categories, present)]
names = [name for name, _ in ys]

# Each bar's values (or rows, for counts), by the bar along the axis and the bar within it.
groups = {}
add = lambda o, i, value: groups.setdefault((o, i), []).append(value)
if bars == "counts" or categories:
    first = categories[0][1]
    outer = used[0]
    if len(ys) > 1:
        inner, inner_keys = names, list(range(len(ys)))
        for r in rows:
            for k, (_, y) in enumerate(ys):
                add(first[r], k, at(y, r, nan))
    else:
        inner = used[1] if len(categories) > 1 else None
        inner_keys = inner or [None]
        second = categories[1][1] if inner else None
        for r in rows:
            add(first[r], second[r] if inner else None, 1 if bars == "counts" else at(ys[0][1], r, nan))
    outer_keys = outer
elif bars == "function":
    # No category: one bar per variable.
    outer, outer_keys, inner, inner_keys = names, list(range(len(ys))), None, [None]
    for k, (_, y) in enumerate(ys):
        for r in rows:
            add(k, None, at(y, r, nan))
else:
    # A table without a category: a bar for each row (a cluster, with several variables).
    outer = [str(r + 1) for r in rows]
    outer_keys = rows
    inner = names if len(ys) > 1 else None
    inner_keys = list(range(len(ys))) if inner else [None]
    for r in rows:
        for k, (_, y) in enumerate(ys):
            add(r, k if inner else None, at(y, r, nan))

if bars == "counts":
    values = [[len(groups.get((o, i), [])) for i in inner_keys] for o in outer_keys]
    n = None
else:
    values = [[statistic(groups.get((o, i), [])) for i in inner_keys] for o in outer_keys]
    n = [[sum(1 for v in groups.get((o, i), []) if not math.isnan(v)) for i in inner_keys] for o in outer_keys] if bars == "function" else None

if order in ("increasing", "decreasing"):
    sign = 1 if order == "increasing" else -1
    totals = [math.fsum(v for v in row if v is not None) if any(v is not None for v in row) else None for row in values]
    # Bars without a value go last; the sort is stable, so ties keep their order.
    ranked = sorted(range(len(outer)), key=lambda k: (totals[k] is None, 0 if totals[k] is None else sign * totals[k]))
    outer = [outer[k] for k in ranked]
    values = [values[k] for k in ranked]
    n = None if n is None else [n[k] for k in ranked]


def percents_of(row_values, total):
    return [None if v is None or total == 0 else 100 * v / total for v in row_values]


if percent == "total":
    grand = math.fsum(v for row in values for v in row if v is not None)
    percents = [percents_of(row, grand) for row in values]
elif percent == "category":
    percents = [percents_of(row, math.fsum(v for v in row if v is not None)) for row in values]
else:
    percents = None

result = {"outer": outer, "inner": inner, "values": values, "percents": percents, "n": n, "missing": missing}

shown = percents if percents is not None else values
print(f"{'':24}" + "".join(f"{str(name)[:13]:>14}" for name in (inner or ["Value" if percents is None else "Percent"])))
for name, row in zip(outer, shown):
    print(f"{name[:23]:24}" + "".join(f"{'*' if v is None else f'{v:.6g}':>14}" for v in row))
if missing:
    print(f"{missing} rows without a category were left out.")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None and outer:
    fig, ax = plt.subplots()
    k = len(inner or [None])
    width = 0.8 / k
    bottom = [0.0] * len(outer)
    for j, name in enumerate(inner or [None]):
        heights = [0 if row[j] is None else row[j] for row in shown]
        if k == 1 or layout == "stack":
            ax.bar(range(len(outer)), heights, 0.8, bottom=bottom, label=name)
            bottom = [b + h for b, h in zip(bottom, heights)]
        else:
            ax.bar([x - 0.4 + width * (j + 0.5) for x in range(len(outer))], heights, width, label=name)
    ax.set_xticks(range(len(outer)), outer)
    if inner:
        ax.legend()
    ax.set_title("Bar chart")
    plt.show()
`

/** The Python behind a bar chart, its meta and the Rust engine's input. */
export function barChartScript(worksheet: Worksheet, settings: BarChartSettings, regional: Regional): { script: PythonScript; meta: BarChartMeta; input: BarChartInput } {
  const ys = settings.bars === 'counts' ? [] : settings.ys
  const categories = settings.categories.map((index) => categoryColumn(worksheet, index, regional, settings.order))
  const yList = ys.map((index) => `    (${JSON.stringify(variableName(worksheet, index))}, ${pyValues(worksheet.columns[index]?.values ?? [], '    ')}),`)
  const categoryList = categories.map((c) => `    ${pyCategory(c, '    ')},`)
  const stat: BarStat = settings.bars === 'counts' ? 'count' : settings.bars === 'table' ? 'sum' : settings.stat
  const code = BAR_CODE(
    settings.bars,
    stat,
    yList.length ? `[\n${yList.join('\n')}\n]` : '[]',
    categoryList.length ? `[\n${categoryList.join('\n')}\n]` : '[]',
    settings.order,
    settings.percent,
    settings.layout,
  )
  return {
    script: { code, packages: [] },
    meta: {
      bars: settings.bars,
      stat: settings.bars === 'function' ? settings.stat : null,
      yNames: ys.map((index) => variableName(worksheet, index)),
      categoryNames: categories.map((c) => c.name),
      layout: settings.layout,
      percent: settings.percent,
      order: settings.order,
      labels: settings.labels,
      decimals: dataDecimals(ys.flatMap((index) => worksheet.columns[index]?.values ?? [])),
    },
    input: {
      bars: settings.bars,
      stat,
      ys: ys.map((index) => valuesInput(worksheet, index)),
      categories: categories.map(categoryInput),
      order: settings.order,
      percent: settings.percent,
      layout: settings.layout,
    },
  }
}

/** The engine's result; null if it is not what the script returns. */
export function readBarChart(value: unknown, meta: BarChartMeta): BarChartResult | null {
  if (!isRecord(value)) return null
  const result = { kind: 'bar-chart', ...meta, outer: value.outer, inner: value.inner, values: value.values, percents: value.percents, n: value.n, missing: value.missing }
  return isBarChartResult(result) ? result : null
}

// ——— Pie chart ———

const PIE_CODE = (pies: PieSource, columns: string, categories: string, by: string, order: CategoryOrder, combine: number | null) => `# Pie chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the charts.
import math

nan = float("nan")

# "counts": a pie for each column of categories, counting its rows; "table": a pie for each
# column of values, adding up the values of each category of the column of labels below.
pies = ${JSON.stringify(pies)}
# For counts, each column's name, each row's category (None for a row without one) and the
# order of the categories; for a table, each column's name and values (nan for a missing one).
columns = ${columns}
# For a table, the column of labels: its name, each row's category and their order.
categories = ${categories}
# One pie per value of the By variable, in the order given; None for one pie per column.
by = ${by}
# "increasing" or "decreasing" sort the slices by size, ties in the order of the categories.
order = ${JSON.stringify(order)}
# Slices under this percent of the pie go into one slice, Other (unless only one would);
# None keeps them.
combine = ${combine === null ? 'None' : String(combine)}
# At most this many slices keep their own name: the smallest of the rest go into Other, which
# always holds at least two categories.
MAX_NAMED = ${MAX_NAMED_SLICES}


def at(values, row, missing=None):
    return values[row] if row < len(values) else missing


def pie(labels, counts, levels):
    """Every category's count and percent, and the slices drawn: in order, with Other last.
    Rows without a category, or with a missing or negative value, are left out."""
    parts, missing = {}, 0
    for label, count in zip(labels, counts):
        if label is None or not count >= 0:
            missing += 1
            continue
        parts.setdefault(label, []).append(count)
    totals = {label: math.fsum(values) for label, values in parts.items()}
    names = [level for level in levels if level in totals]
    if order in ("increasing", "decreasing"):
        names.sort(key=lambda name: totals[name] if order == "increasing" else -totals[name])
    total = math.fsum(totals.values())
    share = lambda value: 100 * value / total if total > 0 else None
    every = [{"label": name, "count": totals[name], "percent": share(totals[name])} for name in names]

    named = [name for name in names if totals[name] > 0]
    small = [name for name in named if combine is not None and total > 0 and share(totals[name]) < combine]
    other = small if len(small) > 1 else []
    named = [name for name in named if name not in other]
    if len(named) > MAX_NAMED:
        extra = len(named) - MAX_NAMED if other else max(2, len(named) - MAX_NAMED)
        # The smallest go into Other; of equal ones, the later one first.
        smallest = set(sorted(range(len(named)), key=lambda k: (totals[named[k]], -k))[:extra])
        other = other + [name for k, name in enumerate(named) if k in smallest]
        named = [name for k, name in enumerate(named) if k not in smallest]
    slices = [{"label": name, "count": totals[name], "percent": share(totals[name]), "combined": 0} for name in named]
    if other:
        rest = math.fsum(totals[name] for name in other)
        slices.append({"label": None, "count": rest, "percent": share(rest), "combined": len(other)})
    return {"total": total, "missing": missing, "categories": every, "slices": slices}


charts, length_by = [], 0
for column in columns:
    if pies == "counts":
        name, labels, levels = column
        counts = [1] * len(labels)
    else:
        name, counts = column
        _, labels, levels = categories
    length = max(len(labels), len(counts), len(by[1]) if by else 0)
    length_by = max(length_by, length)
    groups = [None] if by is None else by[2]
    for group in groups:
        rows = [r for r in range(length) if by is None or at(by[1], r) == group]
        one = pie([at(labels, r) for r in rows], [at(counts, r, nan) for r in rows], levels)
        charts.append({"variable": name, "group": group, **one})
missing_by = 0 if by is None else sum(1 for r in range(length_by) if at(by[1], r) is None)
result = {"pies": charts, "missing_by": missing_by}

for chart in charts:
    print(chart["variable"] + ("" if chart["group"] is None else f", {chart['group']}"))
    for s in chart["slices"]:
        label = s["label"] if s["label"] is not None else f"Other ({s['combined']})"
        percent = "*" if s["percent"] is None else f"{s['percent']:.1f}%"
        print(f"  {label[:30]:32}{s['count']:>12.6g}{percent:>10}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for chart in charts:
        if not chart["slices"]:
            continue
        fig, ax = plt.subplots()
        ax.pie(
            [s["count"] for s in chart["slices"]],
            labels=[s["label"] if s["label"] is not None else "Other" for s in chart["slices"]],
            autopct="%.1f%%",
            startangle=90,
            counterclock=False,
        )
        ax.set_title(chart["variable"] + ("" if chart["group"] is None else f", {chart['group']}"))
    plt.show()
`

/** The Python behind a pie chart, its meta and the Rust engine's input. */
export function pieChartScript(worksheet: Worksheet, settings: PieChartSettings, regional: Regional): { script: PythonScript; meta: PieChartMeta; input: PieChartInput } {
  const table = settings.pies === 'table'
  const counted = table ? [] : settings.columns.map((index) => categoryColumn(worksheet, index, regional, settings.order))
  const columns = settings.columns.map((index, i) =>
    table
      ? `    (${JSON.stringify(variableName(worksheet, index))}, ${pyValues(worksheet.columns[index]?.values ?? [], '    ')}),`
      : `    ${pyCategory(counted[i], '    ')},`,
  )
  const labels = table && settings.categories >= 0 ? categoryColumn(worksheet, settings.categories, regional, settings.order) : null
  const by = settings.by >= 0 ? categoryColumn(worksheet, settings.by, regional, 'alphabetical') : null
  const code = PIE_CODE(settings.pies, `[\n${columns.join('\n')}\n]`, labels ? pyCategory(labels, '') : 'None', by ? pyCategory(by, '') : 'None', settings.order, settings.combine)
  return {
    script: { code, packages: [] },
    meta: {
      pies: settings.pies,
      categoryName: labels?.name ?? null,
      byName: by?.name ?? null,
      order: settings.order,
      combine: settings.combine,
      labels: settings.labels,
      decimals: table ? dataDecimals(settings.columns.flatMap((index) => worksheet.columns[index]?.values ?? [])) : 0,
    },
    input: {
      pies: settings.pies,
      columns: table ? settings.columns.map((index) => valuesInput(worksheet, index)) : counted.map(categoryInput),
      categories: labels ? categoryInput(labels) : null,
      by: by ? categoryInput(by) : null,
      order: settings.order,
      combine: settings.combine,
    },
  }
}

/** The engine's result; null if it is not what the script returns. */
export function readPieChart(value: unknown, meta: PieChartMeta): PieChartResult | null {
  if (!isRecord(value)) return null
  const result = { kind: 'pie-chart', ...meta, charts: value.pies, missingBy: value.missing_by }
  return isPieChartResult(result) ? result : null
}
