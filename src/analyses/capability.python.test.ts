// @vitest-environment node
//
// Runs the scripts behind Stat › Quality Tools › Capability analysis in Pyodide (NumPy and SciPy,
// as in the browser), against scripts/references/capability.py: Montgomery's piston rings as
// Minitab's help prints their analysis, the NIST/SEMATECH e-Handbook's example, the Learn articles'
// examples and cases for every estimation method, one-sided limits, gaps and intervals.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { capabilityScript, isCapabilityResult, readCapability, type CapabilityResult, type CapabilitySettings, type IndividualMethod, type SubgroupMethod } from './capability'
import { capabilityView } from './capabilityView'
import references from './references/capability.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats')
}, 180_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })

const baseSettings = (): CapabilitySettings => ({
  analysis: 'normal',
  layout: 'column',
  columns: [0],
  subgroup: { kind: 'number', value: 1 },
  lsl: null,
  usl: null,
  target: null,
  subgroupMethod: 'pooled',
  individualMethod: 'average-mr',
  unbiased: true,
  historical: { mean: null, sigma: null },
  tolerance: 6,
  confidence: null,
  zValues: false,
  tests: [1],
})

type Case = (typeof references.cases)[number]

function setup(ref: Case): { worksheet: Worksheet; settings: CapabilitySettings } {
  const data = ref.data as { values?: (number | null)[]; size?: number; ids?: number[]; rows?: number[][] }
  const given = ref.settings as {
    lsl?: number
    usl?: number
    target?: number
    within?: string
    unbiased?: boolean
    mean?: number
    sigma?: number
    K?: number
    level?: number
    sides?: 'two' | 'lower'
  }
  const settings = baseSettings()
  const columns: Column[] = []
  if (data.rows) {
    data.rows[0].forEach((_, j) => columns.push(numeric(`X${j + 1}`, data.rows!.map((row) => row[j]))))
    settings.layout = 'rows'
    settings.columns = columns.map((_, j) => j)
  } else {
    columns.push(numeric('Data', data.values ?? []))
    if (data.ids) {
      columns.push(numeric('ID', data.ids))
      settings.subgroup = { kind: 'column', column: 1 }
    } else settings.subgroup = { kind: 'number', value: data.size ?? 1 }
  }
  settings.lsl = given.lsl ?? null
  settings.usl = given.usl ?? null
  settings.target = given.target ?? null
  const within = given.within ?? 'pooled'
  if (['average-mr', 'median-mr', 'mssd'].includes(within)) settings.individualMethod = within as IndividualMethod
  else settings.subgroupMethod = within as SubgroupMethod
  settings.unbiased = given.unbiased ?? true
  settings.historical = { mean: given.mean ?? null, sigma: given.sigma ?? null }
  settings.tolerance = given.K ?? 6
  settings.confidence = given.level ? { level: given.level, sides: given.sides ?? 'two' } : null
  settings.analysis = 'summary' in ref ? 'summary' : 'normal'
  return { worksheet: { columns }, settings }
}

async function run(worksheet: Worksheet, settings: CapabilitySettings): Promise<CapabilityResult> {
  const { script, meta } = capabilityScript(worksheet, settings, REGIONAL)
  const result = readCapability((await runScript(pyodide, script)).value, meta)
  expect(result).not.toBeNull()
  return result!
}

/** Equal to 1e-10 of the larger of the two (1e-12 near zero), or both missing. */
function near(actual: number | null | undefined, expected: number | null | undefined, what: string) {
  if (expected === null || expected === undefined) {
    expect(actual ?? null, what).toBeNull()
    return
  }
  expect(actual, what).not.toBeNull()
  expect(Math.abs(actual! - expected), `${what}: ${actual} vs ${expected}`).toBeLessThanOrEqual(1e-10 * Math.max(1e-2, Math.abs(expected)))
}

const each = (actual: readonly (number | null)[], expected: readonly (number | null)[] | number, what: string) => {
  const list = typeof expected === 'number' ? actual.map(() => expected) : expected
  expect(actual, what).toHaveLength(list.length)
  actual.forEach((value, i) => near(value, list[i], `${what}, point ${i + 1}`))
}

describe('capability analysis against the references', () => {
  for (const ref of references.cases) {
    it(ref.name, async () => {
      const { worksheet, settings } = setup(ref)
      const result = await run(worksheet, settings)
      const want = ref.result
      expect(result.n).toBe(want.N)
      expect(result.missing).toBe(want['N*'])
      expect(result.individuals).toBe(want.individuals)
      expect(result.method).toBe(want.method)
      near(result.mean, want.mean, 'mean')
      near(result.sigma.within, want.sigma.within, 'σ within')
      near(result.sigma.overall, want.sigma.overall, 'σ overall')
      if (settings.historical.sigma === null) near(result.dof.within, want.dof.within, 'ν within')
      near(result.dof.overall, want.dof.overall, 'ν overall')
      for (const [name, value] of Object.entries(want.indices)) near(result.indices[name as keyof CapabilityResult['indices']], value, name)
      for (const key of ['observed', 'within', 'overall'] as const) {
        for (const part of ['below', 'above', 'total'] as const) near(result.ppm[key][part], (want.ppm[key] as Record<string, number | null>)[part], `PPM ${key} ${part}`)
      }
      for (const key of ['within', 'overall'] as const) {
        for (const part of ['bench', 'lsl', 'usl'] as const) near(result.z[key][part], (want.z[key] as Record<string, number | null>)[part], `Z ${key} ${part}`)
      }
      if ('intervals' in want) {
        const intervals = want.intervals as unknown as Record<string, [number, number | null] | null>
        expect(result.intervals).not.toBeNull()
        for (const [name, pair] of Object.entries(intervals)) {
          const got = result.intervals![name as keyof NonNullable<CapabilityResult['intervals']>]
          if (pair === null) expect(got, name).toBeNull()
          else {
            near(got?.[0], pair[0], `${name} lower`)
            near(got?.[1], pair[1], `${name} upper`)
          }
        }
      } else expect(result.intervals).toBeNull()
      // The histogram holds every value.
      expect(result.bins.counts.reduce((a, b) => a + b, 0)).toBe(want.N)

      if ('summary' in ref && ref.summary) {
        const summary = result.summary!
        const charts = ref.summary.charts as Record<string, unknown> & { kind: string }
        expect(summary.chart).toBe(charts.kind)
        const [top, bottom] = summary.row.panels
        const refTop = charts[top.statistic] as { values: (number | null)[]; center: number; ucl: (number | null)[] | number; lcl: (number | null)[] | number }
        const refBottom = charts[bottom.statistic] as { values: (number | null)[]; center: (number | null)[] | number; ucl: (number | null)[] | number; lcl: (number | null)[] | number }
        each(top.values, refTop.values, `${top.statistic} values`)
        each(top.center.filter((_, i) => top.values[i] !== null), refTop.center, `${top.statistic} center`)
        each(top.ucl, refTop.ucl, `${top.statistic} UCL`)
        each(top.lcl, refTop.lcl, `${top.statistic} LCL`)
        each(bottom.values, refBottom.values, `${bottom.statistic} values`)
        const where = (list: (number | null)[]) => list.map((value, i) => (bottom.values[i] === null ? null : value))
        each(where(bottom.center), typeof refBottom.center === 'number' ? where(bottom.center.map(() => refBottom.center as number)) : refBottom.center, `${bottom.statistic} center`)
        each(where(bottom.ucl), typeof refBottom.ucl === 'number' ? where(bottom.ucl.map(() => refBottom.ucl as number)) : refBottom.ucl, `${bottom.statistic} UCL`)
        each(where(bottom.lcl), typeof refBottom.lcl === 'number' ? where(bottom.lcl.map(() => refBottom.lcl as number)) : refBottom.lcl, `${bottom.statistic} LCL`)
        expect(Math.abs(summary.normality.a2! - ref.summary.normality.A2)).toBeLessThan(1e-9)
        expect(Math.abs(summary.normality.p!.value - ref.summary.normality.P)).toBeLessThan(1e-9)
        expect(summary.sorted).toHaveLength(want.N)
        expect(summary.last.start).toBe(ref.summary.last.start)
        expect(summary.last.subgroups).toEqual(ref.summary.last.subgroups)
      }
    }, 60_000)
  }
})

describe('capability analysis at the edges', () => {
  it('runs without SciPy unless intervals are asked for, and prints a summary', async () => {
    const worksheet: Worksheet = { columns: [numeric('Width', [10, 10.2, 9.9, 10.1, 10, 9.8, 10.1, 10.3])] }
    const settings = { ...baseSettings(), lsl: 9, usl: 11 }
    const { script } = capabilityScript(worksheet, settings, REGIONAL)
    expect(script.packages).toEqual(['numpy'])
    expect(script.code).not.toContain('scipy')
    const outcome = await runScript(pyodide, script)
    expect(outcome.stdout).toContain('Width: N 8')
    expect(outcome.stdout).toContain('Cpk')
    expect(capabilityScript(worksheet, { ...settings, confidence: { level: 0.95, sides: 'two' } }, REGIONAL).script.packages).toEqual(['numpy', 'scipy'])
  })

  it('gives missing indices for data without spread or with one value, without failing', async () => {
    const flat = await run({ columns: [numeric('Flat', [5, 5, 5, 5, 5, 5])] }, { ...baseSettings(), lsl: 4, usl: 6, target: 5, confidence: { level: 0.95, sides: 'two' }, analysis: 'summary' })
    expect(flat.sigma.overall).toBe(0)
    expect(flat.indices.Cpk).toBeNull()
    expect(flat.indices.Cpm).toBeNull()
    expect(flat.ppm.within.total).toBeNull()
    expect(flat.ppm.observed.total).toBe(0)
    expect(flat.summary?.normality.p).toBeNull()
    const one = await run({ columns: [numeric('One', [5, null])] }, { ...baseSettings(), usl: 6 })
    expect(one.n).toBe(1)
    expect(one.missing).toBe(1)
    expect(one.sigma.within).toBeNull()
    expect(one.indices.Ppk).toBeNull()
  })

  it('gives Z values: Z.Bench from the total expected proportion out of specification', async () => {
    const values = [10.1, 9.8, 10.3, 10, 9.7, 10.2, 10.4, 9.9, 10, 10.1, 9.6, 10.2]
    const result = await run({ columns: [numeric('X', values)] }, { ...baseSettings(), lsl: 9, usl: 11, zValues: true })
    const p = (result.ppm.overall.total ?? NaN) / 1e6
    const { z } = result
    expect(z.overall.lsl! * result.sigma.overall!).toBeCloseTo(result.mean! - 9, 12)
    expect(z.overall.usl! * result.sigma.overall!).toBeCloseTo(11 - result.mean!, 12)
    // Φ(−Z.Bench) = p.
    expect(0.5 * erfc(z.overall.bench! / Math.SQRT2)).toBeCloseTo(p, 14)
  })

  it('runs the tests for special causes on the summary charts, with subgroup IDs under the points', async () => {
    // 15 batches of 4 with ranges of 0.2 (σ within about 0.1); batch 3 sits 0.8 higher.
    const values = Array.from({ length: 15 }, (_, k) => [10, 10.1, 9.9, 10].map((v) => Math.round((v + (k === 2 ? 0.8 : 0)) * 10) / 10)).flat()
    const ids = values.map((_, i) => `B${Math.floor(i / 4) + 1}`)
    const result = await run(
      { columns: [numeric('Bore', values), { name: 'Batch', type: 'text', values: ids }] },
      { ...baseSettings(), analysis: 'summary', subgroup: { kind: 'column', column: 1 }, lsl: 9, usl: 13, tests: [1, 2] },
    )
    const summary = result.summary!
    expect(summary.chart).toBe('xbar-r')
    expect(summary.row.labels).toEqual(Array.from({ length: 15 }, (_, k) => `B${k + 1}`))
    expect(summary.row.panels[0].tests).toEqual([
      { test: 1, points: [2] },
      // The high batch lifts the mean, so batches 4 to 15 all sit below it: 9 in a row from batch 12.
      { test: 2, points: [11, 12, 13, 14] },
    ])
    expect(summary.last).toEqual({ start: 0, subgroups: Array.from({ length: 15 }, (_, k) => values.slice(4 * k, 4 * k + 4)) })
  })
})

describe('capability summary views of real results', () => {
  const byName = (name: string) => references.cases.find((ref) => ref.name === name)!

  it('stacks the control charts, the latest subgroups, the histogram, the probability plot and the capability plot', async () => {
    const { worksheet, settings } = setup(byName('valve-pins'))
    const result = await run(worksheet, settings)
    expect(isCapabilityResult(JSON.parse(JSON.stringify(result)))).toBe(true)
    const view = capabilityView(result, REGIONAL, 'en')
    expect(view.graphs).toHaveLength(1)
    const [graph] = view.graphs
    expect(graph.title).toBe('Capability summary of Data')
    expect(graph.parts).toHaveLength(6)
    expect(graph.parts.every((part) => part.width === 680)).toBe(true)
    expect(graph.drawing.height).toBe(graph.parts.reduce((sum, part) => sum + part.height, 0))
    expect(graph.drawing.label).toContain('the last 6 subgroups')
    expect(graph.drawing.label).toContain('AD 0.400, P-value 0.342')
    // The capability plot names its within and overall spans (v1 left “{lsl} to {usl}” unfilled).
    expect(graph.parts.at(-1)?.label).toMatch(/^[^{}]*$/)
    expect(graph.parts.at(-1)?.label).toMatch(/\d to \d/)
    expect(view.explain[0]).toMatch(/^Read the control charts first.* No point of the Xbar chart of Data fails test 1/)
    expect(view.tables.at(-1)?.table.rows).toEqual([['0.400', '0.342']])
    expect(view.explain.join(' ')).toContain('The Anderson-Darling p-value is 0.342: no evidence against a normal distribution')
    expect(capabilityView(result, { decimal: ',', dateOrder: 'dmy' }, 'es').graphs[0].title).toBe('Resumen de capacidad de Data')
  }, 60_000)

  it('joins single values on the latest-observations plot', async () => {
    const { worksheet, settings } = setup(byName('fill-volume'))
    const result = await run(worksheet, settings)
    const [graph] = capabilityView(result, REGIONAL, 'en').graphs
    const last = graph.parts[2]
    expect(last.shapes.some((shape) => 'part' in shape && shape.part === 'series')).toBe(true)
    expect(last.shapes.filter((shape) => 'part' in shape && shape.part === 'point')).toHaveLength(25)
  }, 60_000)
})

/** The complementary error function, for checking Z.Bench: the Taylor series below 3, a continued fraction above. */
function erfc(x: number): number {
  if (x < 3) {
    let sum = x
    let term = x
    for (let n = 1; n < 200; n++) {
      term *= (-x * x) / n
      sum += term / (2 * n + 1)
    }
    return 1 - (2 / Math.sqrt(Math.PI)) * sum
  }
  let f = 0
  for (let n = 60; n >= 1; n--) f = (n / 2) / (x + f)
  return Math.exp(-x * x) / Math.sqrt(Math.PI) / (x + f)
}
