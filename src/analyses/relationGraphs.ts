// Graph › Scatterplot, Matrix plot and Bubble plot: how variables move together. Python pairs the
// values, fits least-squares lines and works out correlations; ./relationGraphsView.ts draws them.
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import { displayValue } from '../data/format'
import type { PythonScript } from '../engine/protocol'
import { dataDecimals, finiteOrNull, pythonValues, variableName } from './descriptive'
import { groupIndex } from './graphs'
import { isCount, isNumbers, isRecord, isStat } from './graphsResult'
import { MOMENTS_CODE } from './pythonParts'
import {
  isLineFit,
  type BubblePlotResult,
  type BubbleStats,
  type LineFit,
  type MatrixPlotResult,
  type PlottedVariable,
  type ScatterGroup,
  type ScatterLine,
  type ScatterplotResult,
} from './relationGraphsResult'

/** More groups than this run out of distinct colors and symbols. */
export const MAX_GROUPS = 16
/** More variables than this make a matrix plot's panels too small to read. */
export const MAX_MATRIX = 10
/** Bubbles tell groups apart by color alone, and the palette has four. */
export const MAX_BUBBLE_GROUPS = 4

const HEADER = (title: string) => `# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the graph.
import math

import numpy as np

nan = float("nan")
`

/** The least-squares line, from the deviations from the means so that large offsets lose no digits. */
const LINE_CODE = `def line_fit(x, y):
    """The least-squares line y = b0 + b1·x, its residual standard deviation S = √(SSE / (n − 2)),
    R² = 1 − SSE / Syy and Pearson's r, worked out from the deviations from the means."""
    out = {"r": nan, "Intercept": nan, "Slope": nan, "S": nan, "R-sq": nan}
    n = x.size
    if n < 2:
        return out
    xm, _ = mean_sd(x)
    ym, _ = mean_sd(y)
    dx, dy = x - xm, y - ym
    sxx, syy, sxy = np.sum(dx * dx), np.sum(dy * dy), np.sum(dx * dy)
    if sxx > 0:
        b1 = sxy / sxx
        e = dy - b1 * dx
        sse = np.sum(e * e)
        out.update({"Intercept": ym - b1 * xm, "Slope": b1})
        if n > 2:
            out["S"] = math.sqrt(sse / (n - 2))
        if syy > 0:
            out["R-sq"] = 1 - sse / syy
            out["r"] = sxy / math.sqrt(sxx * syy)
    return out
`

const variable = (worksheet: Worksheet, index: number): PlottedVariable => ({ name: variableName(worksheet, index), decimals: dataDecimals(worksheet.columns[index]?.values ?? []) })
const valuesOf = (worksheet: Worksheet, index: number, rows: number): CellValue[] => Array.from({ length: rows }, (_, row) => worksheet.columns[index]?.values[row] ?? null)
const rowCount = (worksheet: Worksheet, columns: readonly number[]) => Math.max(0, ...columns.map((index) => worksheet.columns[index]?.values.length ?? 0))
const list = (values: readonly CellValue[]) => `[\n${pythonValues(values)}\n    ]`

function readFit(value: unknown): LineFit | null {
  if (!isRecord(value)) return null
  const fit = { r: value.r, intercept: value.Intercept, slope: value.Slope, s: value.S, rsq: value['R-sq'] }
  return isLineFit(fit) ? fit : null
}

// ——— Scatterplot ———

export interface ScatterSettings {
  /** The Y columns, each plotted against the X column on its own graph. */
  ys: number[]
  x: number
  /** A group column, or -1. */
  group: number
  line: ScatterLine
}

export interface ScatterMeta {
  groupName: string | null
  line: ScatterLine
  pairs: { y: PlottedVariable; x: PlottedVariable; groups: (string | null)[]; ungrouped: number }[]
}

const SCATTER_CODE = (plots: string, groupName: string | null, line: ScatterLine) => `${HEADER('Scatterplot')}
# Each graph: y against x${groupName === null ? '' : `, by ${groupName}`}, row by row; nan marks a missing value (*).
plots = [
${plots}
]
# "none", "linear" (the least-squares line) or "connect" (the points joined from the smallest x).
line = "${line}"


${MOMENTS_CODE}

${LINE_CODE}

def pairs(g):
    x, y = np.array(g["x"], dtype=float), np.array(g["y"], dtype=float)
    keep = ~np.isnan(x) & ~np.isnan(y)
    return x[keep], y[keep], int(x.size - keep.sum())


result = []
for plot in plots:
    groups, missing = [], 0
    for g in plot["groups"]:
        x, y, left_out = pairs(g)
        missing += left_out
        groups.append({"x": x, "y": y, "fit": line_fit(x, y)})
    result.append({"N*": missing, "groups": groups})

for plot, out in zip(plots, result):
    for g, row in zip(plot["groups"], out["groups"]):
        name = plot["y"] if g["group"] is None else f"{plot['y']}, {g['group']}"
        fit = row["fit"]
        print(f"{name} = {fit['Intercept']:.6g} + {fit['Slope']:.6g} {plot['x']} (N {row['x'].size}, r {fit['r']:.4f})")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for plot, out in zip(plots, result):
        fig, ax = plt.subplots()
        for g, row in zip(plot["groups"], out["groups"]):
            ax.plot(row["x"], row["y"], "o", label=g["group"])
            if line == "linear" and not math.isnan(row["fit"]["Slope"]):
                xs = np.array([row["x"].min(), row["x"].max()])
                ax.plot(xs, row["fit"]["Intercept"] + row["fit"]["Slope"] * xs)
            elif line == "connect":
                order = np.argsort(row["x"], kind="stable")
                ax.plot(row["x"][order], row["y"][order])
        ax.set_xlabel(plot["x"])
        ax.set_ylabel(plot["y"])
    plt.show()
`

/** The scatterplot script's variables, as plain data: the Rust engine's input. */
export interface ScatterInput {
  plots: { y: string; x: string; groups: { group: string | null; x: (number | null)[]; y: (number | null)[] }[] }[]
  line: ScatterLine
}

/** The Python behind Graph › Scatterplot, its meta and the Rust engine's input. */
export function scatterScript(
  worksheet: Worksheet,
  settings: ScatterSettings,
  regional: Regional,
): { script: PythonScript; meta: ScatterMeta; input: ScatterInput } {
  const groups = groupIndex(worksheet, settings.group, regional)
  const x = variable(worksheet, settings.x)
  const plots = settings.ys.map((yIndex) => {
    const rows = rowCount(worksheet, [yIndex, settings.x])
    const xs = valuesOf(worksheet, settings.x, rows)
    const ys = valuesOf(worksheet, yIndex, rows)
    const inGroup = (g: number | null) => Array.from({ length: rows }, (_, row) => row).filter((row) => (groups ? (groups.of[row] ?? null) === g : true))
    const sets = groups ? groups.labels.map((label, g) => ({ label, rows: inGroup(g) })) : [{ label: null, rows: inGroup(null) }]
    const ungrouped = groups ? Array.from({ length: rows }, (_, row) => row).filter((row) => (groups.of[row] ?? null) === null).length : 0
    return { y: variable(worksheet, yIndex), sets, xs, ys, ungrouped }
  })
  const literal = plots
    .map((plot) => {
      const sets = plot.sets
        .map(
          (set) =>
            `        {"group": ${set.label === null ? 'None' : JSON.stringify(set.label)}, "x": ${list(set.rows.map((row) => plot.xs[row]))}, "y": ${list(set.rows.map((row) => plot.ys[row]))}},`,
        )
        .join('\n')
      return `    {"y": ${JSON.stringify(plot.y.name)}, "x": ${JSON.stringify(x.name)}, "groups": [\n${sets}\n    ]},`
    })
    .join('\n')
  return {
    script: { code: SCATTER_CODE(literal, groups?.name ?? null, settings.line), packages: ['numpy'] },
    meta: {
      groupName: groups?.name ?? null,
      line: settings.line,
      pairs: plots.map((plot) => ({ y: plot.y, x, groups: plot.sets.map((set) => set.label), ungrouped: plot.ungrouped })),
    },
    input: {
      plots: plots.map((plot) => ({
        y: plot.y.name,
        x: x.name,
        groups: plot.sets.map((set) => ({
          group: set.label,
          x: set.rows.map((row) => finiteOrNull(plot.xs[row])),
          y: set.rows.map((row) => finiteOrNull(plot.ys[row])),
        })),
      })),
      line: settings.line,
    },
  }
}

export function readScatter(value: unknown, meta: ScatterMeta): ScatterplotResult | null {
  if (!Array.isArray(value) || value.length !== meta.pairs.length) return null
  const pairs = []
  for (const [i, pair] of meta.pairs.entries()) {
    const out: unknown = value[i]
    if (!isRecord(out) || !isCount(out['N*']) || !Array.isArray(out.groups) || out.groups.length !== pair.groups.length) return null
    const groups: ScatterGroup[] = []
    for (const [g, label] of pair.groups.entries()) {
      const row: unknown = out.groups[g]
      if (!isRecord(row) || !isNumbers(row.x) || !isNumbers(row.y) || row.x.length !== row.y.length) return null
      const fit = readFit(row.fit)
      if (!fit) return null
      groups.push({ group: label, x: row.x, y: row.y, fit })
    }
    pairs.push({ y: pair.y, x: pair.x, missing: out['N*'] + pair.ungrouped, groups })
  }
  return { kind: 'scatterplot', groupName: meta.groupName, line: meta.line, pairs }
}

// ——— Matrix plot ———

export interface MatrixSettings {
  columns: number[]
  group: number
  layout: 'full' | 'lower'
  line: boolean
}

export interface MatrixMeta {
  layout: 'full' | 'lower'
  line: boolean
  groupName: string | null
  groupNames: string[]
  groups: number[] | null
  variables: (PlottedVariable & { values: (number | null)[] })[]
}

const MATRIX_CODE = (columns: string, groups: string, groupName: string | null, line: boolean) => `${HEADER('Matrix plot')}
# The variables, row by row${groupName === null ? '' : ` (rows with no ${groupName} left out)`}; nan marks a missing value (*).
columns = {
${columns}
}
# Each row's group (${groupName === null ? 'none' : groupName}), numbered from 0.
groups = ${groups}
fit_lines = ${line ? 'True' : 'False'}


${MOMENTS_CODE}

${LINE_CODE}

names = list(columns)
data = [np.array(columns[name], dtype=float) for name in names]
k = len(names)
group_ids = sorted(set(groups)) if groups is not None else [None]
labels = np.array(groups) if groups is not None else None


def both(i, j, g=None):
    keep = ~np.isnan(data[i]) & ~np.isnan(data[j])
    if g is not None:
        keep &= labels == g
    return data[j][keep], data[i][keep]


# Pearson's r of each pair of variables over the rows that have both (pairwise deletion), and the
# least-squares line of the row variable on the column variable in each group.
result = {"r": [[nan] * k for _ in range(k)], "N": [[0] * k for _ in range(k)], "fits": None}
for i in range(k):
    for j in range(k):
        x, y = both(i, j)
        result["N"][i][j] = x.size
        result["r"][i][j] = 1.0 if i == j and x.size > 1 and np.ptp(x) > 0 else line_fit(x, y)["r"]
if fit_lines:
    result["fits"] = [[None if i == j else [line_fit(*both(i, j, g)) for g in group_ids] for j in range(k)] for i in range(k)]

for i in range(1, k):
    print("  ".join(f"r({names[i]}, {names[j]}) = {result['r'][i][j]:.4f}" for j in range(i)))

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, axes = plt.subplots(k, k, squeeze=False)
    for i in range(k):
        for j in range(k):
            if i == j:
                axes[i][j].text(0.5, 0.5, names[i], ha="center", va="center", transform=axes[i][j].transAxes)
            else:
                axes[i][j].plot(data[j], data[i], "o", markersize=3)
    plt.show()
`

/** The matrix plot script's variables, as plain data: the Rust engine's input. */
export interface MatrixInput {
  columns: { name: string; values: (number | null)[] }[]
  groups: number[] | null
  fit_lines: boolean
}

/** The Python behind Graph › Matrix plot, its meta and the Rust engine's input. */
export function matrixScript(worksheet: Worksheet, settings: MatrixSettings, regional: Regional): { script: PythonScript; meta: MatrixMeta; input: MatrixInput } {
  const groups = groupIndex(worksheet, settings.group, regional)
  const rows = Array.from({ length: rowCount(worksheet, settings.columns) }, (_, row) => row).filter((row) => !groups || (groups.of[row] ?? null) !== null)
  const variables = settings.columns.map((index) => ({
    ...variable(worksheet, index),
    values: rows.map((row) => {
      const value = worksheet.columns[index]?.values[row] ?? null
      return typeof value === 'number' ? value : null
    }),
  }))
  const columns = variables.map((v) => `    ${JSON.stringify(v.name)}: ${list(v.values)},`).join('\n')
  const ids = groups ? rows.map((row) => groups.of[row] as number) : null
  return {
    script: { code: MATRIX_CODE(columns, ids ? `[${ids.join(', ')}]` : 'None', groups?.name ?? null, settings.line), packages: ['numpy'] },
    meta: { layout: settings.layout, line: settings.line, groupName: groups?.name ?? null, groupNames: groups?.labels ?? [], groups: ids, variables },
    input: { columns: variables.map((v) => ({ name: v.name, values: v.values.map(finiteOrNull) })), groups: ids, fit_lines: settings.line },
  }
}

export function readMatrix(value: unknown, meta: MatrixMeta): MatrixPlotResult | null {
  const k = meta.variables.length
  if (!isRecord(value) || !Array.isArray(value.r) || !Array.isArray(value.N)) return null
  const square = (rows: unknown, cell: (v: unknown) => boolean) => Array.isArray(rows) && rows.length === k && rows.every((row) => Array.isArray(row) && row.length === k && row.every(cell))
  if (!square(value.r, isStat) || !square(value.N, isCount)) return null
  let fits: (LineFit[] | null)[][] | null = null
  if (meta.line) {
    if (!Array.isArray(value.fits) || value.fits.length !== k) return null
    fits = []
    for (const [i, row] of (value.fits as unknown[]).entries()) {
      if (!Array.isArray(row) || row.length !== k) return null
      const cells: (LineFit[] | null)[] = []
      for (const [j, cell] of row.entries()) {
        if (i === j || cell === null) {
          cells.push(null)
          continue
        }
        if (!Array.isArray(cell)) return null
        const parsed = cell.map(readFit)
        if (parsed.some((fit) => fit === null)) return null
        cells.push(parsed as LineFit[])
      }
      fits.push(cells)
    }
  }
  return {
    kind: 'matrix-plot',
    layout: meta.layout,
    line: meta.line,
    groupName: meta.groupName,
    groupNames: meta.groupNames,
    groups: meta.groups,
    variables: meta.variables,
    r: value.r as (number | null)[][],
    n: value.N as number[][],
    fits,
  }
}

// ——— Bubble plot ———

export interface BubbleSettings {
  y: number
  x: number
  size: number
  /** A group column, or -1. */
  group: number
  /** A column that names each bubble, or -1. */
  label: number
}

export interface BubbleMeta {
  y: PlottedVariable
  x: PlottedVariable
  size: PlottedVariable
  groupName: string | null
  groupNames: string[]
  groups: (number | null)[] | null
  labelName: string | null
  labels: (string | null)[] | null
}

const BUBBLE_CODE = (data: string, groupName: string | null, groups: string) => `${HEADER('Bubble plot')}
# The bubbles, row by row: their position (x, y) and size; nan marks a missing value (*).
${data}
# Each row's group (${groupName === null ? 'none' : groupName}), numbered from 0; None for a row with no group.
groups = ${groups}


${MOMENTS_CODE}

${LINE_CODE}

x, y, size = (np.array(v, dtype=float) for v in (x, y, size))
grouped = groups is not None
has_group = np.array([g is not None for g in groups]) if grouped else np.ones(x.size, dtype=bool)
complete = ~np.isnan(x) & ~np.isnan(y) & ~np.isnan(size) & has_group
# A bubble's area is proportional to its size, so a size must be 0 or more.
keep = complete & (size >= 0)


def describe(v):
    mean, sd = mean_sd(v)
    return {"Mean": mean, "StDev": sd, "Minimum": v.min() if v.size else nan, "Maximum": v.max() if v.size else nan}


result = {
    "rows": np.flatnonzero(keep),
    "x": x[keep],
    "y": y[keep],
    "size": size[keep],
    "N*": int((~complete).sum()),
    "negative": int((complete & ~keep).sum()),
    "r": line_fit(x[keep], y[keep])["r"],
    "stats": {"x": describe(x[keep]), "y": describe(y[keep]), "size": describe(size[keep])},
}

print(f"{keep.sum()} bubbles, {result['N*']} rows with a missing value, {result['negative']} with a negative size; r(x, y) = {result['r']:.4f}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots()
    biggest = result["size"].max() if keep.any() else 1
    order = np.argsort(-result["size"])
    # Marker areas in points², proportional to the size.
    ax.scatter(result["x"][order], result["y"][order], s=900 * result["size"][order] / biggest, alpha=0.5)
    plt.show()
`

/** The bubble plot script's variables, as plain data: the Rust engine's input. */
export interface BubbleInput {
  x: (number | null)[]
  y: (number | null)[]
  size: (number | null)[]
  groups: (number | null)[] | null
}

/** The Python behind Graph › Bubble plot, its meta and the Rust engine's input. */
export function bubbleScript(worksheet: Worksheet, settings: BubbleSettings, regional: Regional): { script: PythonScript; meta: BubbleMeta; input: BubbleInput } {
  const groups = groupIndex(worksheet, settings.group, regional)
  const rows = rowCount(worksheet, [settings.y, settings.x, settings.size])
  const data = (['x', 'y', 'size'] as const).map((key) => `${key} = ${list(valuesOf(worksheet, settings[key], rows))}`).join('\n')
  const ids = groups ? Array.from({ length: rows }, (_, row) => groups.of[row] ?? null) : null
  const labelColumn = settings.label >= 0 ? worksheet.columns[settings.label] : undefined
  const labels = labelColumn ? Array.from({ length: rows }, (_, row) => {
    const value = labelColumn.values[row] ?? null
    return value === null ? null : displayValue(value, labelColumn.type, regional)
  }) : null
  const code = BUBBLE_CODE(data, groups?.name ?? null, ids ? `[${ids.map((id) => (id === null ? 'None' : String(id))).join(', ')}]` : 'None')
  return {
    script: { code, packages: ['numpy'] },
    meta: {
      y: variable(worksheet, settings.y),
      x: variable(worksheet, settings.x),
      size: variable(worksheet, settings.size),
      groupName: groups?.name ?? null,
      groupNames: groups?.labels ?? [],
      groups: ids,
      labelName: labelColumn ? variableName(worksheet, settings.label) : null,
      labels,
    },
    input: {
      x: valuesOf(worksheet, settings.x, rows).map(finiteOrNull),
      y: valuesOf(worksheet, settings.y, rows).map(finiteOrNull),
      size: valuesOf(worksheet, settings.size, rows).map(finiteOrNull),
      groups: ids,
    },
  }
}

export function readBubble(value: unknown, meta: BubbleMeta): BubblePlotResult | null {
  if (!isRecord(value) || !Array.isArray(value.rows) || !value.rows.every(isCount) || !isNumbers(value.x) || !isNumbers(value.y) || !isNumbers(value.size)) return null
  const n = value.rows.length
  if (value.x.length !== n || value.y.length !== n || value.size.length !== n || !isCount(value['N*']) || !isCount(value.negative) || !isStat(value.r) || !isRecord(value.stats)) return null
  const stats = (key: 'x' | 'y' | 'size'): BubbleStats | null => {
    const s = (value.stats as Record<string, unknown>)[key]
    if (!isRecord(s) || ![s.Mean, s.StDev, s.Minimum, s.Maximum].every(isStat)) return null
    return { ...meta[key], mean: s.Mean as number | null, stdev: s.StDev as number | null, minimum: s.Minimum as number | null, maximum: s.Maximum as number | null }
  }
  const [x, y, size] = [stats('x'), stats('y'), stats('size')]
  if (!x || !y || !size) return null
  const rows = value.rows as number[]
  const points = rows.map((row, i) => ({
    x: (value.x as number[])[i],
    y: (value.y as number[])[i],
    size: (value.size as number[])[i],
    group: meta.groups ? (meta.groups[row] ?? null) : null,
    label: meta.labels ? (meta.labels[row] ?? null) : null,
  }))
  return { kind: 'bubble-plot', y, x, size, groupName: meta.groupName, groupNames: meta.groupNames, labelName: meta.labelName, points, missing: value['N*'], negative: value.negative, r: value.r }
}
