// @vitest-environment node
//
// Runs the scripts behind Graph › Bar chart and Graph › Pie chart in Pyodide, as in the browser,
// against the reference values of scripts/references/categoryGraphs.py: Freedman, Pisani and
// Purves's Berkeley admissions table, Montgomery's etch rates (Table 3.1) and the Learn articles'
// examples, worked out with exact fractions.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import type { PythonScript } from '../engine/protocol'
import { runScript } from '../engine/run'
import { barChartScript, pieChartScript, readBarChart, readPieChart, type BarChartSettings, type PieChartSettings } from './categoryGraphs'
import type { BarChartResult, PieChartResult } from './categoryGraphsResult'
import references from './references/category-graphs.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
}, 120_000)

type Labels = (string | null)[] | { runs: [string | null, number][] }
/** Labels written as runs ({"runs": [[label, count], ...]}) in the reference file, expanded. */
const expand = (labels: Labels): (string | null)[] => (Array.isArray(labels) ? labels : labels.runs.flatMap(([label, count]) => Array<string | null>(count).fill(label)))
/** A category column: numeric when every label is a number (as the etch powers), else text. */
function categoryColumn(name: string, labels: Labels): Column {
  const values = expand(labels)
  const numeric = values.every((v) => v === null || /^-?\d+(\.\d+)?$/.test(v))
  return numeric ? { name, type: 'numeric', values: values.map((v) => (v === null ? null : Number(v))) } : { name, type: 'text', values }
}
const numeric = (name: string, values: (number | null)[]): Column => ({ name, type: 'numeric', values: values as CellValue[] })

function close(actual: (number | null)[][] | null, expected: (number | null)[][] | null, what: string) {
  if (expected === null) return expect(actual, what).toBeNull()
  expect(actual?.length, what).toBe(expected.length)
  expected.forEach((row, i) =>
    row.forEach((value, j) => {
      const got = actual![i][j]
      if (value === null) expect(got, `${what} [${i}][${j}]`).toBeNull()
      else expect(Math.abs((got ?? NaN) - value) / Math.max(1, Math.abs(value)), `${what} [${i}][${j}]: ${got} vs ${value}`).toBeLessThan(1e-13)
    }),
  )
}

async function run<T>(script: PythonScript, read: (value: unknown) => T | null): Promise<T> {
  expect(script.packages).toEqual([])
  const outcome = await runScript(pyodide, script)
  const result = read(outcome.value)
  if (!result) throw new Error(`unexpected result: ${JSON.stringify(outcome.value).slice(0, 300)}`)
  return result
}

interface BarCase {
  name: string
  input: { bars: BarChartSettings['bars']; stat?: BarChartSettings['stat']; ys?: [string, (number | null)[]][]; categories?: { name: string; labels: Labels }[]; layout?: BarChartSettings['layout']; percent?: BarChartSettings['percent']; order?: BarChartSettings['order'] }
  expected: { outer: string[]; inner: string[] | null; values: (number | null)[][]; percents: (number | null)[][] | null; n: number[][] | null; missing: number }
}

describe('bar chart reference values', () => {
  it.each((references.bar as unknown as BarCase[]).map((c) => [c.name, c] as const))('%s', async (_name, { input, expected }) => {
    const ys = input.ys ?? []
    const categories = input.categories ?? []
    const worksheet: Worksheet = { columns: [...ys.map(([name, values]) => numeric(name, values)), ...categories.map((c) => categoryColumn(c.name, c.labels))] }
    const settings: BarChartSettings = {
      bars: input.bars,
      ys: ys.map((_, i) => i),
      stat: input.stat ?? 'sum',
      categories: categories.map((_, i) => ys.length + i),
      layout: input.layout ?? 'cluster',
      percent: input.percent ?? 'none',
      order: input.order ?? 'alphabetical',
      labels: true,
    }
    const { script, meta } = barChartScript(worksheet, settings, REGIONAL)
    const result: BarChartResult = await run(script, (value) => readBarChart(value, meta))
    expect(result.outer).toEqual(expected.outer)
    expect(result.inner).toEqual(expected.inner)
    close(result.values, expected.values, 'values')
    close(result.percents, expected.percents, 'percents')
    expect(result.n).toEqual(expected.n)
    expect(result.missing).toBe(expected.missing)
  })
})

interface PieCase {
  name: string
  input: {
    pies: PieChartSettings['pies']
    columns: { name: string; labels?: Labels; values?: (number | null)[] }[]
    categories?: { name: string; labels: Labels }
    by?: { name: string; labels: Labels }
    order?: PieChartSettings['order']
    combine?: number
  }
  expected: { pies: { variable: string; group: string | null; total: number; missing: number; categories: unknown[]; slices: { label: string | null; count: number; percent: number | null; combined: number }[] }[]; missing_by: number }
}

describe('pie chart reference values', () => {
  it.each((references.pie as unknown as PieCase[]).map((c) => [c.name, c] as const))('%s', async (_name, { input, expected }) => {
    const columns = input.columns.map((c) => (c.values ? numeric(c.name, c.values) : categoryColumn(c.name, c.labels!)))
    const extra = [input.categories, input.by].filter((c) => c !== undefined).map((c) => categoryColumn(c.name, c.labels))
    const worksheet: Worksheet = { columns: [...columns, ...extra] }
    const settings: PieChartSettings = {
      pies: input.pies,
      columns: columns.map((_, i) => i),
      categories: input.categories ? columns.length : -1,
      by: input.by ? columns.length + (input.categories ? 1 : 0) : -1,
      order: input.order ?? 'alphabetical',
      combine: input.combine ?? null,
      labels: 'percent',
    }
    const { script, meta } = pieChartScript(worksheet, settings, REGIONAL)
    const result: PieChartResult = await run(script, (value) => readPieChart(value, meta))
    expect(result.missingBy).toBe(expected.missing_by)
    expect(result.charts.map((p) => [p.variable, p.group, p.missing])).toEqual(expected.pies.map((p) => [p.variable, p.group, p.missing]))
    result.charts.forEach((pie, k) => {
      const want = expected.pies[k]
      expect(pie.total).toBeCloseTo(want.total, 9)
      expect(pie.categories).toEqual(want.categories.map((c) => expect.objectContaining({ ...(c as object), percent: expect.any(Number) })))
      expect(pie.slices.map((s) => [s.label, s.count, s.combined])).toEqual(want.slices.map((s) => [s.label, s.count, s.combined]))
      close([pie.slices.map((s) => s.percent)], [want.slices.map((s) => s.percent)], `${pie.variable} percents`)
      close([pie.categories.map((c) => c.percent)], [want.categories.map((c) => (c as { percent: number | null }).percent)], `${pie.variable} category percents`)
    })
  })
})
