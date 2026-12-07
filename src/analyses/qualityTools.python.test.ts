// @vitest-environment node
//
// Runs the scripts behind Stat › Quality Tools' run chart, Pareto chart, chunky-data check and
// cause-and-effect diagram in Pyodide (NumPy, as in the browser), against
// scripts/references/qualityTools.py: Minitab's documented run chart formulas, the Pareto rules,
// and Wheeler's chunky-data rule with his rheostat example and Figure 9.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { causeEffectScript, readCauseEffect, type CauseEffectSettings } from './causeEffect'
import { chunkyScript, INCREMENT_OF, POSSIBLE_VALUES, readChunky, type ChunkySettings } from './chunky'
import { controlChartScript, readControlChart } from './controlCharts'
import { RANGE_CONSTANTS } from './controlPython'
import { paretoScript, readPareto, type ParetoSettings } from './pareto'
import references from './references/quality-tools.json'
import { readRunChart, runChartScript, type RunChartPlot, type RunChartSettings } from './runChart'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const text = (name: string, values: CellValue[]): Column => ({ name, type: 'text', values })

/** Equal to within 1e-10 of the larger of the two, or both missing. */
function near(actual: number | null | undefined, expected: number | null | undefined, what: string) {
  if (expected === null || expected === undefined) expect(actual ?? null, what).toBeNull()
  else expect(Math.abs((actual ?? NaN) - expected), `${what}: ${actual} vs ${expected}`).toBeLessThanOrEqual(1e-10 * Math.max(1, Math.abs(expected)))
}

const each = (actual: readonly (number | null)[], expected: readonly (number | null)[], what: string) => {
  expect(actual, what).toHaveLength(expected.length)
  actual.forEach((value, i) => near(value, expected[i], `${what}[${i}]`))
}

interface SubgroupData {
  values?: (number | null)[]
  size?: number
  ids?: number[]
  rows?: (number | null)[][]
}

/** The worksheet and layout that hold a reference case's data. */
function subgroupSetup(data: SubgroupData): { worksheet: Worksheet; layout: 'column' | 'rows'; columns: number[]; subgroup: RunChartSettings['subgroup'] } {
  if (data.rows) {
    const width = data.rows[0].length
    const columns = Array.from({ length: width }, (_, j) => numeric(`X${j + 1}`, data.rows!.map((row) => row[j])))
    return { worksheet: { columns }, layout: 'rows', columns: columns.map((_, j) => j), subgroup: { kind: 'number', value: 1 } }
  }
  const columns = [numeric('Data', data.values ?? [])]
  if (data.ids) columns.push(numeric('ID', data.ids))
  return { worksheet: { columns }, layout: 'column', columns: [0], subgroup: data.ids ? { kind: 'column', column: 1 } : { kind: 'number', value: data.size ?? 1 } }
}

describe('run chart against reference values', () => {
  it.each(references.runChart.map((ref) => [ref.name, ref] as const))('%s', async (_, ref) => {
    const { worksheet, layout, columns, subgroup } = subgroupSetup(ref.data as SubgroupData)
    const settings: RunChartSettings = { layout, columns, subgroup, plot: ref.settings.plot as RunChartPlot }
    const { script, meta } = runChartScript(worksheet, settings, REGIONAL)
    expect(script.packages).toEqual(['numpy'])
    const result = readRunChart((await runScript(pyodide, script)).value, meta)
    expect(result).not.toBeNull()
    const [row] = result!.rows
    const want = ref.expected as {
      N: number
      missing: number
      points: (number | null)[]
      median: number | null
      about: Record<string, number | null> | null
      updown: Record<string, number | null> | null
    }
    expect(row.n).toBe(want.N)
    expect(row.missing).toBe(want.missing)
    each(row.points, want.points, 'points')
    near(row.median, want.median, 'median')
    if (want.about === null) expect(row.about).toBeNull()
    else {
      const about = row.about!
      expect([about.runs, about.above, about.below, about.longest, about.first, about.last]).toEqual([want.about.runs, want.about.above, want.about.below, want.about.longest, want.about.longestFrom, want.about.longestTo])
      near(about.expected, want.about.expected, 'E(R)')
      near(about.z, want.about.z, 'Z about the median')
      near(about.clustering, want.about.clustering, 'p for clustering')
      near(about.mixtures, want.about.mixtures, 'p for mixtures')
    }
    if (want.updown === null) expect(row.updown).toBeNull()
    else {
      const updown = row.updown!
      expect([updown.runs, updown.longest, updown.first, updown.last]).toEqual([want.updown.runs, want.updown.longest, want.updown.longestFrom, want.updown.longestTo])
      near(updown.expected, want.updown.expected, 'E(V)')
      near(updown.z, want.updown.z, 'Z up or down')
      near(updown.trends, want.updown.trends, 'p for trends')
      near(updown.oscillation, want.updown.oscillation, 'p for oscillation')
    }
  })

  it('counts the points on the median and the flat steps', async () => {
    const worksheet = { columns: [numeric('X', [5, 3, 5, 7, 5, 5, 2, 8, 5, 6, 4])] }
    const { script, meta } = runChartScript(worksheet, { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, plot: 'mean' }, REGIONAL)
    const [row] = readRunChart((await runScript(pyodide, script)).value, meta)!.rows
    expect(row.about!.onMedian).toBe(5)
    expect(row.updown!.flat).toBe(1)
    expect(row.grouped).toBe(false)
    expect(row.observations).toBeNull()
  })

  it('keeps each subgroup’s values for the chart, and one chart per column', async () => {
    const worksheet = { columns: [numeric('A', [1, 2, null, 4, 5, 6]), numeric('B', [6, 5, 4, 3, 2, 1])] }
    const { script, meta } = runChartScript(worksheet, { layout: 'column', columns: [0, 1], subgroup: { kind: 'number', value: 2 }, plot: 'median' }, REGIONAL)
    const result = readRunChart((await runScript(pyodide, script)).value, meta)!
    expect(result.plot).toBe('median')
    expect(result.rows.map((row) => row.name)).toEqual(['A', 'B'])
    expect(result.rows[0].observations).toEqual([[1, 2], [null, 4], [5, 6]])
    expect(result.rows[0].points).toEqual([1.5, 4, 5.5])
    expect(result.rows[0].rows).toEqual([[1, 2], [3, 4], [5, 6]])
    expect(result.rows[1].points).toEqual([5.5, 3.5, 1.5])
  })
})

describe('Pareto chart against reference values', () => {
  it.each(references.pareto.map((ref) => [ref.name, ref] as const))('%s', async (_, ref) => {
    const data = ref.data as { defects: (string | null)[]; frequencies?: (number | null)[]; by?: (string | null)[] }
    const columns: Column[] = [text('Defect', data.defects)]
    const settings: ParetoSettings = { defects: 0, frequencies: -1, by: -1, combine: ref.settings.combine }
    if (data.frequencies) {
      columns.push(numeric('Count', data.frequencies))
      settings.frequencies = columns.length - 1
    }
    if (data.by) {
      columns.push(text('Shift', data.by))
      settings.by = columns.length - 1
    }
    const { script, meta } = paretoScript({ columns }, settings, REGIONAL)
    expect(script.packages).toEqual([])
    const result = readPareto((await runScript(pyodide, script)).value, meta)
    expect(result).not.toBeNull()
    expect(result!.missingBy).toBe(ref.expected.byMissing)
    expect(result!.groups).toHaveLength(ref.expected.groups.length)
    result!.groups.forEach((group, g) => {
      const want = ref.expected.groups[g]
      expect(group.name).toBe(want.name)
      expect(group.missing).toBe(want.missing)
      near(group.total, want.total, 'total')
      expect(group.bars.map((bar) => [bar.label, bar.combined])).toEqual(want.bars.map((bar) => [bar.label, bar.combined]))
      group.bars.forEach((bar, k) => {
        near(bar.count, want.bars[k].count, `${bar.label} count`)
        near(bar.percent, want.bars[k].percent, `${bar.label} percent`)
        near(bar.cumulative, want.bars[k].cumulative, `${bar.label} cumulative`)
      })
    })
  })

  it('names the columns and reads number and date categories as the worksheet shows them', async () => {
    const worksheet = { columns: [numeric('Station', [3, 1, 3, 2, 3, 1]), numeric('Cost', [1.5, 2.25, 0.5, 4, null, 1])] }
    const { script, meta } = paretoScript(worksheet, { defects: 0, frequencies: 1, by: -1, combine: null }, REGIONAL)
    const result = readPareto((await runScript(pyodide, script)).value, meta)!
    expect([result.defects, result.frequencies, result.by, result.combine, result.decimals]).toEqual(['Station', 'Cost', null, null, 2])
    expect(result.groups[0].bars.map((bar) => [bar.label, bar.count])).toEqual([
      ['2', 4],
      ['1', 3.25],
      ['3', 2],
    ])
    expect(result.groups[0].missing).toBe(1)
  })

  it('gives no percents when every count is zero', async () => {
    const worksheet = { columns: [text('Defect', ['A', 'B']), numeric('N', [0, 0])] }
    const { script, meta } = paretoScript(worksheet, { defects: 0, frequencies: 1, by: -1, combine: 95 }, REGIONAL)
    const [group] = readPareto((await runScript(pyodide, script)).value, meta)!.groups
    expect(group.total).toBe(0)
    expect(group.bars.map((bar) => [bar.label, bar.percent, bar.cumulative])).toEqual([
      ['A', null, null],
      ['B', null, null],
    ])
  })
})

describe('chunky-data check against reference values', () => {
  it.each(references.chunky.cases.map((ref) => [ref.name, ref] as const))('%s', async (_, ref) => {
    const { worksheet, layout, columns, subgroup } = subgroupSetup(ref.data as SubgroupData)
    const settings: ChunkySettings = { layout, columns, subgroup, increment: ref.settings.increment }
    const { script, meta } = chunkyScript(worksheet, settings, REGIONAL)
    expect(script.packages).toEqual(['numpy'])
    const result = readChunky((await runScript(pyodide, script)).value, meta)
    expect(result).not.toBeNull()
    const [row] = result!.rows
    const want = ref.expected
    near(row.increment, want.increment, 'increment')
    expect(row.given).toBe(ref.settings.increment !== null)
    expect(row.distinct).toBe(want.distinct)
    near(row.sigma, want.sigma, 'sigma')
    expect(row.limits.map((limits) => [limits.n, limits.ranges, limits.zeros, limits.values, limits.verdict])).toEqual(want.sizes.map((size) => [size.n, size.ranges, size.zeros, size.values, size.verdict]))
    row.limits.forEach((limits, k) => {
      near(limits.center, want.sizes[k].center, `center, n = ${limits.n}`)
      near(limits.ucl, want.sizes[k].ucl, `UCL, n = ${limits.n}`)
      near(limits.lcl, want.sizes[k].lcl, `LCL, n = ${limits.n}`)
    })
  })

  it('draws the moving ranges point by point, none for the first value or across a missing one', async () => {
    const worksheet = { columns: [numeric('Pin', [12.0, 12.01, null, 12.0, 12.02, 12.0])] }
    const { script, meta } = chunkyScript(worksheet, { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, increment: null }, REGIONAL)
    const [row] = readChunky((await runScript(pyodide, script)).value, meta)!.rows
    expect(row.individual).toBe(true)
    expect([row.n, row.missing]).toEqual([5, 1])
    each(row.ranges, [null, 0.01, null, null, 0.02, 0.02], 'moving ranges')
    const mrBar = (0.01 + 0.02 + 0.02) / 3
    each(row.center, [null, mrBar, null, null, mrBar, mrBar], 'center line')
    expect(row.lcl.every((value) => value === null)).toBe(true)
  })

  it("reproduces Wheeler's Figure 9: the possible values when σ equals the increment", async () => {
    const code = `import math\nfrom decimal import Decimal\nimport numpy as np\n\n${RANGE_CONSTANTS}\n\n${INCREMENT_OF}\n\n${POSSIBLE_VALUES}\n
result = []
for n in range(2, 11):
    d2, d3 = range_constants(n)
    lcl = d2 - 3 * d3
    result.append({"n": n, "ucl": d2 + 3 * d3, "lcl": lcl if lcl > 0 else None, "values": possible_values(1.0, lcl if lcl > 0 else None, d2 + 3 * d3)})
result.append(increment_of([0.1 + 0.2, 0.6, 1.25]))`
    const value = (await runScript(pyodide, { code, packages: ['numpy'] })).value as unknown[]
    const step = value.pop()
    expect(step).toBe(0.05)
    const rows = value as { n: number; ucl: number; lcl: number | null; values: number }[]
    references.chunky.figure9.forEach((want, k) => {
      expect([rows[k].n, rows[k].values]).toEqual([want.n, want.values])
      near(rows[k].ucl, want.ucl, `UCL, n = ${want.n}`)
      near(rows[k].lcl, want.lcl, `LCL, n = ${want.n}`)
    })
  })

  it("agrees with the Xbar-R chart on Wheeler's rheostat data: signals appear only after rounding", async () => {
    const reference = references.chunky
    const rows = (reference.cases.find((ref) => ref.name === 'rheostat-0.01')!.data as { rows: number[][] }).rows
    const fine = (reference.cases.find((ref) => ref.name === 'rheostat-0.001')!.data as { rows: number[][] }).rows
    for (const [data, want] of [
      [fine, reference.rheostat.fine],
      [rows, reference.rheostat.rounded],
    ] as const) {
      const worksheet = { columns: [0, 1, 2, 3, 4].map((j) => numeric(`X${j + 1}`, data.map((row) => row[j]))) }
      const { script, meta } = controlChartScript(
        worksheet,
        { kind: 'xbar-r', columns: [0, 1, 2, 3, 4], layout: 'rows', subgroup: { kind: 'number', value: 5 }, stage: -1, tests: [1], sigma: 'rbar', historical: { mean: [], sigma: [] } },
        REGIONAL,
      )
      const chart = readControlChart((await runScript(pyodide, script)).value, meta)!
      const [xbar, range] = chart.rows[0].panels
      expect(xbar.tests[0].points).toEqual(want.averagesOutside)
      expect(range.tests[0].points).toEqual(want.rangesOutside)
      near(xbar.center[0], want.mean, 'grand mean')
      near(xbar.ucl[0], want.xbarLimits[1], 'UCL of the averages')
      near(range.ucl[0], want.rUcl, 'UCL of the ranges')
    }
  })
})

describe('cause-and-effect diagram', () => {
  it('lists each branch’s causes without blanks or repeats, in the order they appear', async () => {
    const worksheet = {
      columns: [text('People', ['Training', '', 'New hire', 'Training', null, '  Fatigue ']), text('Machine', [null, null]), numeric('Temp', [20, 25, 20]), text('Notes', ['x'])],
    }
    const settings: CauseEffectSettings = {
      effect: '  Shaft too large ',
      branches: [
        { label: 'Personnel', column: 0 },
        { label: 'Machines', column: 1 },
        { label: '', column: 2 },
        { label: 'Methods', column: -1 },
        { label: '', column: -1 },
      ],
      dropEmpty: false,
    }
    const { script } = causeEffectScript(worksheet, settings, REGIONAL)
    expect(script.packages).toEqual([])
    const result = readCauseEffect((await runScript(pyodide, script)).value)
    expect(result).toEqual({
      kind: 'cause-effect',
      effect: 'Shaft too large',
      branches: [
        { label: 'Personnel', causes: ['Training', 'New hire', 'Fatigue'] },
        { label: 'Machines', causes: [] },
        { label: 'Temp', causes: ['20', '25'] },
        { label: 'Methods', causes: [] },
      ],
    })
    const dropped = causeEffectScript(worksheet, { ...settings, dropEmpty: true }, REGIONAL)
    expect(readCauseEffect((await runScript(pyodide, dropped.script)).value)!.branches.map((branch) => branch.label)).toEqual(['Personnel', 'Temp'])
  })

  it('writes quotes and line breaks in causes so that Python reads them back', async () => {
    const worksheet = { columns: [text('C', ['He said "too hot"', 'a\nb', 'back\\slash', 'ñandú'])] }
    const { script } = causeEffectScript(worksheet, { effect: 'O"Brien', branches: [{ label: 'Méthodes', column: 0 }], dropEmpty: false }, REGIONAL)
    const result = readCauseEffect((await runScript(pyodide, script)).value)!
    expect(result.effect).toBe('O"Brien')
    expect(result.branches[0]).toEqual({ label: 'Méthodes', causes: ['He said "too hot"', 'a\nb', 'back\\slash', 'ñandú'] })
  })
})
