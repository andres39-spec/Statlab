// @vitest-environment node
//
// Runs the scripts behind Stat › Control Charts in Pyodide (NumPy, as in the browser), against
// scripts/references/controlCharts.py (Minitab's documented formulas worked out point by point, and
// the NIST/SEMATECH e-Handbook examples) and against sequences built by hand for each test for
// special causes.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { controlChartScript, PANELS, readControlChart, type ControlChartKind, type ControlChartResult, type ControlChartSettings } from './controlCharts'
import references from './references/control-charts.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const text = (name: string, values: CellValue[]): Column => ({ name, type: 'text', values })

async function run(worksheet: Worksheet, settings: ControlChartSettings): Promise<ControlChartResult> {
  const { script, meta } = controlChartScript(worksheet, settings, REGIONAL)
  expect(script.packages).toEqual(['numpy'])
  const result = readControlChart((await runScript(pyodide, script)).value, meta)
  expect(result).not.toBeNull()
  return result!
}

const base = (kind: ControlChartKind, columns: number[]): ControlChartSettings => ({
  kind,
  columns,
  layout: 'column',
  subgroup: { kind: 'number', value: 1 },
  stage: -1,
  tests: [1, 2, 3, 4, 5, 6, 7, 8],
  sigma: 'rbar',
  historical: { mean: [], sigma: [] },
})

/** Equal to within 1e-10 of the larger of the two, or both missing. */
function close(actual: readonly (number | null)[], expected: readonly (number | null)[]) {
  expect(actual).toHaveLength(expected.length)
  actual.forEach((value, i) => {
    const want = expected[i]
    if (want === null) expect(value, `point ${i + 1}`).toBeNull()
    else expect(Math.abs((value ?? NaN) - want), `point ${i + 1}: ${value} vs ${want}`).toBeLessThanOrEqual(1e-10 * Math.max(1, Math.abs(want)))
  })
}

type Case = (typeof references.cases)[number]

/** The worksheet and settings that give a reference case. */
function setup(ref: Case): { worksheet: Worksheet; settings: ControlChartSettings } {
  const kind = ref.chart as ControlChartKind
  const data = ref.data as {
    counts?: (number | null)[]
    sizes?: number[]
    size?: number
    values?: (number | null)[]
    ids?: number[]
    rows?: number[][]
    stage?: string[]
  }
  const given = ref.settings as { sigma?: 'rbar' | 'sbar' | 'pooled'; mean?: (number | null)[]; sd?: (number | null)[] }
  const columns: Column[] = []
  const settings = base(kind, [0])
  settings.sigma = given.sigma ?? 'rbar'
  settings.historical = { mean: given.mean ?? [], sigma: given.sd ?? [] }
  if (data.rows) {
    const width = data.rows[0].length
    for (let j = 0; j < width; j++) columns.push(numeric(`X${j + 1}`, data.rows.map((row) => row[j])))
    settings.layout = 'rows'
    settings.columns = columns.map((_, j) => j)
  } else columns.push(numeric('Data', data.counts ?? data.values ?? []))
  if (data.size !== undefined) settings.subgroup = { kind: 'number', value: data.size }
  if (data.sizes) {
    columns.push(numeric('Size', data.sizes))
    settings.subgroup = { kind: 'column', column: columns.length - 1 }
  }
  if (data.ids) {
    columns.push(numeric('ID', data.ids))
    settings.subgroup = { kind: 'column', column: columns.length - 1 }
  }
  if (data.stage) {
    columns.push(text('Phase', data.stage))
    settings.stage = columns.length - 1
  }
  return { worksheet: { columns }, settings }
}

describe('control chart constants', () => {
  it('computes d2 and d3 for 2 to 100 values to 12 digits, and c4 to 13', async () => {
    const sizes = Object.keys(references.constants)
    const code = `import json, math\nimport numpy as np\n${
      // The constants exactly as the engine's scripts define them.
      controlChartScript({ columns: [numeric('X', [1, 2, 3, 4])] }, { ...base('xbar-r', [0]), subgroup: { kind: 'number', value: 2 } }, REGIONAL)
        .script.code.split('\n\n\n')
        .filter((part) => part.startsWith('def range_constants') || part.startsWith('def c4'))
        .join('\n\n\n')
    }\nresult = {n: [*range_constants(int(n)), c4(int(n))] for n in ${JSON.stringify(sizes)}}`
    const { value } = await runScript(pyodide, { code, packages: ['numpy'] })
    const computed = value as Record<string, [number, number, number]>
    for (const [n, ref] of Object.entries(references.constants)) {
      const [d2, d3, c4] = computed[n]
      expect(Math.abs(d2 - ref.d2) / ref.d2, `d2(${n})`).toBeLessThan(1e-12)
      expect(Math.abs(d3 - ref.d3) / ref.d3, `d3(${n})`).toBeLessThan(1e-12)
      expect(Math.abs(c4 - ref.c4) / ref.c4, `c4(${n})`).toBeLessThan(1e-13)
    }
  })
})

describe('control charts against reference values', () => {
  it.each(references.cases.map((ref) => [ref.name, ref] as const))('%s', async (_, ref) => {
    const { worksheet, settings } = setup(ref)
    const result = await run(worksheet, settings)
    const [row] = result.rows
    expect(row.stages.map((stage) => stage.start)).toEqual(ref.stages.map((stage) => stage.start))
    close(
      row.stages.map((stage) => stage.mean),
      ref.stages.map((stage) => stage.mean),
    )
    close(
      row.stages.map((stage) => stage.sigma),
      ref.stages.map((stage) => stage.sigma),
    )
    expect(row.panels.map((panel) => panel.statistic)).toEqual(PANELS[settings.kind])
    for (const panel of row.panels) {
      const want = (ref.panels as unknown as Record<string, { values: (number | null)[]; center: (number | null)[]; ucl: (number | null)[]; lcl: (number | null)[] }>)[panel.statistic]
      close(panel.values, want.values)
      close(panel.center, want.center)
      close(panel.ucl, want.ucl)
      close(panel.lcl, want.lcl)
    }
  })

  it('finds the NIST wafer with 31 defects above the C chart limit of 28, but not the one at 28', async () => {
    const ref = references.cases.find((c) => c.name === 'nist-c')!
    const { worksheet, settings } = setup(ref)
    const [row] = (await run(worksheet, { ...settings, tests: [1] })).rows
    expect(row.panels[0].tests).toEqual([{ test: 1, points: [23] }])
    expect(row.n).toBe(25)
  })

  it('finds NIST wafers 15 and 23 above the P chart limit', async () => {
    const ref = references.cases.find((c) => c.name === 'nist-p')!
    const { worksheet, settings } = setup(ref)
    const [row] = (await run(worksheet, settings)).rows
    expect(row.panels[0].tests).toEqual([
      { test: 1, points: [14, 22] },
      { test: 2, points: [] },
      { test: 3, points: [] },
      { test: 4, points: [] },
    ])
  })
})

/** Failing points (counting from 1) of each test, on an I chart with mean 0 and σ 1 so that each value is its own z. */
async function failures(values: (number | null)[], tests: number[], stage?: string[]): Promise<Record<number, number[]>> {
  const columns = [numeric('Z', values)]
  if (stage) columns.push(text('Stage', stage))
  const settings: ControlChartSettings = { ...base('i', [0]), tests, stage: stage ? 1 : -1, historical: { mean: [0], sigma: [1] } }
  const [row] = (await run({ columns }, settings)).rows
  return Object.fromEntries(row.panels[0].tests.map(({ test, points }) => [test, points.map((i) => i + 1)]))
}

describe('tests for special causes', () => {
  it('test 1: a point more than 3 σ away, strictly', async () => {
    expect(await failures([0, 3.01, -3, 3, -3.5], [1])).toEqual({ 1: [2, 5] })
  })

  it('test 2: 9 points in a row on one side, flagged from the 9th on; a point on the center line breaks the run', async () => {
    const nine = [0.5, 0.2, 1, 0.1, 2, 0.3, 0.4, 0.1, 0.6]
    expect(await failures([-1, ...nine, 0.2, -0.1], [2])).toEqual({ 2: [10, 11] })
    expect(await failures([0.5, 0.2, 1, 0.1, 0, 0.3, 0.4, 0.1, 0.6, 0.6], [2])).toEqual({ 2: [] })
    expect(await failures(nine.map((z) => -z), [2])).toEqual({ 2: [9] })
  })

  it('test 3: 6 points in a row all rising or all falling; equal neighbours break it', async () => {
    expect(await failures([0, -1, -0.5, -0.2, 0.1, 0.4, 0.9, 0.3], [3])).toEqual({ 3: [7] })
    expect(await failures([1, 0.8, 0.5, 0.2, 0, -0.4, -0.5], [3])).toEqual({ 3: [6, 7] })
    expect(await failures([0, 0.1, 0.2, 0.2, 0.3, 0.4, 0.5], [3])).toEqual({ 3: [] })
  })

  it('test 4: 14 points in a row alternating up and down', async () => {
    const zigzag = Array.from({ length: 14 }, (_, i) => (i % 2 ? 0.5 : -0.5))
    expect(await failures(zigzag, [4])).toEqual({ 4: [14] })
    expect(await failures(zigzag.slice(0, 13), [4])).toEqual({ 4: [] })
  })

  it('test 5: 2 out of 3 points more than 2 σ away on one side, the flagged point being one of them', async () => {
    expect(await failures([2.5, 0, 2.1], [5])).toEqual({ 5: [3] })
    expect(await failures([2.5, 2.1, 0, 0], [5])).toEqual({ 5: [2] })
    expect(await failures([2.5, -2.5, 2.5], [5])).toEqual({ 5: [3] })
    expect(await failures([2.5, -2.5, 0.5, -2.2], [5])).toEqual({ 5: [4] })
    expect(await failures([2.5, -2.5, 0.5, 2.2], [5])).toEqual({ 5: [] })
  })

  it('test 6: 4 out of 5 points more than 1 σ away on one side', async () => {
    expect(await failures([1.5, 1.2, 0, 1.1, 1.9], [6])).toEqual({ 6: [5] })
    expect(await failures([1.5, 1.2, 0, 1.1, -1.9, 1.3], [6])).toEqual({ 6: [] })
  })

  it('test 7: 15 points in a row within 1 σ, either side', async () => {
    const calm = Array.from({ length: 15 }, (_, i) => (i % 3) * 0.3 - 0.3)
    expect(await failures([1.5, ...calm, 0.2], [7])).toEqual({ 7: [16, 17] })
  })

  it('test 8: 8 points in a row more than 1 σ away, either side', async () => {
    expect(await failures([1.5, -1.2, 1.1, -2, 1.3, 1.4, -1.6, 1.2, 0], [8])).toEqual({ 8: [8] })
  })

  it('passes over missing values and starts again at each stage', async () => {
    const run = [0.5, 0.2, 1, null, 0.1, 2, 0.3, 0.4, 0.1, 0.6]
    expect(await failures(run, [2])).toEqual({ 2: [10] })
    const stage = ['A', 'A', 'A', 'A', 'A', 'B', 'B', 'B', 'B', 'B']
    expect(await failures([0.5, 0.2, 1, 0.1, 2, 0.3, 0.4, 0.1, 0.6, 0.6], [2], stage)).toEqual({ 2: [] })
  })

  it('runs only tests 1 to 4 on the moving range chart', async () => {
    const values = [0, 5, 0, 0.1, 0.2, 0.1, 0, 0.1, 0.2, 0.1, 0, 0.2, 0.1]
    const [row] = (await run({ columns: [numeric('X', values)] }, { ...base('i-mr', [0]), tests: [1, 2, 5, 7] })).rows
    expect(row.panels[0].tests.map((t) => t.test)).toEqual([1, 2, 5, 7])
    expect(row.panels[1].tests.map((t) => t.test)).toEqual([1, 2])
  })
})

describe('control chart scripts', () => {
  it('make one chart per variable, each with its own limits', async () => {
    const worksheet: Worksheet = { columns: [numeric('A', [1, 2, 3, 2, 1, 2]), numeric('B', [10, 12, 11, 13, 12, 11])] }
    const result = await run(worksheet, { ...base('i-mr', [0, 1]), tests: [1] })
    expect(result.rows.map((row) => row.name)).toEqual(['A', 'B'])
    expect(result.rows[1].stages[0].mean).toBeCloseTo(11.5, 12)
  })

  it('leave a subgroup of one value without a range, and an empty subgroup without a point', async () => {
    const worksheet: Worksheet = { columns: [numeric('X', [1, 2, 3, null, 5, 6, null, null, 4, 8])] }
    const [row] = (await run(worksheet, { ...base('xbar-r', [0]), subgroup: { kind: 'number', value: 2 } })).rows
    expect(row.panels[0].values).toEqual([1.5, 3, 5.5, null, 6])
    expect(row.panels[1].values).toEqual([1, null, 1, null, 4])
    expect(row.sizes).toEqual([2, 1, 2, 0, 2])
    expect(row.n).toBe(7)
    expect(row.missing).toBe(3)
  })
})
