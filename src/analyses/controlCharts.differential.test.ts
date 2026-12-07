// @vitest-environment node
//
// Stat › Control Charts in Rust against their Python (see "Validation plan" in CLAUDE.md): the same
// run, from the same worksheet, through both engines, on the reference datasets, on sequences built
// to set off every test for special causes, and on seeded random worksheets with every chart,
// subgroup layout, stage column, estimate of σ and historical value, agreeing to 12 significant
// digits, or both refusing the data.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences, type Difference } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { CONTROL_CHARTS, familyOf, SIGMA_METHODS, type ControlChartKind, type ControlChartSettings } from './controlChartResult'
import { randomValues } from './descriptive.differential.test'
import references from './references/control-charts.json'
import type { AnalysisId } from './types'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const text = (name: string, values: CellValue[]): Column => ({ name, type: 'text', values })

type Settings = Omit<ControlChartSettings, 'kind'>

/** The command behind each chart. */
const IDS: Record<ControlChartKind, AnalysisId> = {
  'xbar-r': 'stat.control-charts.subgroups.xbar-r',
  'xbar-s': 'stat.control-charts.subgroups.xbar-s',
  xbar: 'stat.control-charts.subgroups.xbar',
  r: 'stat.control-charts.subgroups.r',
  s: 'stat.control-charts.subgroups.s',
  'i-mr': 'stat.control-charts.individuals.i-mr',
  i: 'stat.control-charts.individuals.i',
  mr: 'stat.control-charts.individuals.mr',
  p: 'stat.control-charts.attributes.p',
  np: 'stat.control-charts.attributes.np',
  c: 'stat.control-charts.attributes.c',
  u: 'stat.control-charts.attributes.u',
}

const base = (columns: number[]): Settings => ({
  columns,
  layout: 'column',
  subgroup: { kind: 'number', value: 1 },
  stage: -1,
  tests: [1, 2, 3, 4, 5, 6, 7, 8],
  sigma: 'rbar',
  historical: { mean: [], sigma: [] },
})

/** Both engines on the same run: what they disagree on, or whether both refused it. */
async function compare(kind: ControlChartKind, worksheet: Worksheet, settings: Settings): Promise<Difference[] | 'both refused'> {
  const command = COMMANDS[IDS[kind]] as { build: (w: Worksheet, s: Settings, r: typeof REGIONAL) => ReturnType<(typeof COMMANDS)['stat.control-charts.individuals.i']['build']> }
  const { script, rust } = command.build(worksheet, settings, REGIONAL)
  expect(rust).toBeDefined()
  const python = await runScript(pyodide, script).then(
    (outcome) => ({ value: outcome.value }),
    (error: unknown) => ({ error }),
  )
  let fromRust: { value: unknown } | { error: unknown }
  try {
    fromRust = { value: runRust(rust!).value }
  } catch (error) {
    fromRust = { error }
  }
  if ('error' in python && 'error' in fromRust) return 'both refused'
  if ('error' in python) return [{ path: 'error', python: String(python.error).split('\n').slice(-2).join(' '), rust: 'a result' }]
  if ('error' in fromRust) return [{ path: 'error', python: 'a result', rust: String(fromRust.error) }]
  return differences(python.value, fromRust.value)
}

type Case = (typeof references.cases)[number]

/** The worksheet and settings that give a reference case (as in controlCharts.python.test.ts). */
function setup(ref: Case): { worksheet: Worksheet; settings: Settings } {
  const data = ref.data as { counts?: (number | null)[]; sizes?: number[]; size?: number; values?: (number | null)[]; ids?: number[]; rows?: number[][]; stage?: string[] }
  const given = ref.settings as { sigma?: 'rbar' | 'sbar' | 'pooled'; mean?: (number | null)[]; sd?: (number | null)[] }
  const columns: Column[] = []
  const settings = base([0])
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

const SUBGROUP_KINDS: ControlChartKind[] = ['xbar-r', 'xbar-s', 'xbar', 'r', 's']

describe('Control charts: Rust against Python', () => {
  it('agrees on the reference datasets, with every chart of each family', async () => {
    for (const ref of references.cases) {
      const { worksheet, settings } = setup(ref)
      const kind = ref.chart as ControlChartKind
      const kinds = familyOf(kind) === 'subgroups' ? SUBGROUP_KINDS : familyOf(kind) === 'individuals' ? (['i-mr', 'i', 'mr'] as const) : [kind]
      for (const chart of kinds) expect(await compare(chart, worksheet, settings), `${ref.name} as ${chart}`).toEqual([])
    }
  }, 120_000)

  it('agrees on sequences that set off every test for special causes, with stages and missing values', async () => {
    const random = createRandom(20261207)
    const patterns = [
      () => Array.from({ length: 30 }, (_, i) => 0.3 + (i % 3) * 0.1), // one side, within 1 σ
      () => Array.from({ length: 30 }, (_, i) => i * 0.2 - 3), // a trend
      () => Array.from({ length: 30 }, (_, i) => (i % 2 ? 1.5 : -1.5)), // alternating, beyond 1 σ
      () => Array.from({ length: 30 }, (_, i) => (i % 4 === 0 ? 0 : 2.5)), // beyond 2 σ, broken
      () => Array.from({ length: 30 }, () => Math.round((random.next() - 0.5) * 8) / 2), // ties and the center line
      () => Array.from({ length: 30 }, () => (random.next() - 0.5) * 7),
    ]
    for (const [k, pattern] of patterns.entries()) {
      for (const stages of [false, true]) {
        const values: CellValue[] = pattern().map((z) => (random.next() < 0.1 ? null : z))
        const columns = [numeric('Z', values)]
        if (stages) columns.push(text('Stage', values.map((_, i) => (i < 11 ? 'A' : i < 23 ? 'B' : 'C'))))
        const settings: Settings = { ...base([0]), stage: stages ? 1 : -1, historical: { mean: [0], sigma: [1] } }
        for (const kind of ['i-mr', 'i', 'mr'] as const) expect(await compare(kind, { columns }, settings), `pattern ${k}, ${kind}`).toEqual([])
        expect(await compare('i-mr', { columns }, { ...settings, historical: { mean: [], sigma: [] } }), `pattern ${k}, estimated`).toEqual([])
      }
    }
  }, 120_000)

  it('agrees on 100 seeded random worksheets, with every chart and setting', async () => {
    let refused = 0
    for (const { k, kind, worksheet, settings } of worksheets(20261208)) {
      const found = await compare(kind, worksheet, settings)
      if (found === 'both refused') refused++
      else expect(found, `case ${k}: ${kind}`).toEqual([])
    }
    // Some proportions above 1, which both refuse (negative counts and historical proportions outside
    // 0 to 1 are tried in the refusals below); most runs give charts.
    expect(refused).toBeLessThan(20)
  }, 120_000)

  it('agrees on subgroups of up to 2,000 values; above, within c4’s own error', async () => {
    const random = createRandom(7)
    for (const size of [2, 25, 100, 400, 2000]) {
      const values = Array.from({ length: size * 3 }, () => 10 + random.next())
      for (const sigma of SIGMA_METHODS) {
        const settings: Settings = { ...base([0]), subgroup: { kind: 'number', value: size }, sigma }
        for (const kind of ['xbar-r', 'xbar-s'] as const) expect(await compare(kind, { columns: [numeric('X', values)] }, settings), `${size}, ${sigma}, ${kind}`).toEqual([])
      }
    }
    // c4 = √(2/(n − 1))·exp(lgamma(n/2) − lgamma((n − 1)/2)): its two log-gammas, about (n/2)·ln(n/2) each,
    // cancel, so a last-bit difference between WebAssembly's ln and Pyodide's moves c4 by up to
    // ε·(n/2)·ln(n/2) (statlab-core's constants.rs), 1e-11 at n = 10⁴; σ from Sbar or the pooled
    // standard deviation, divided by c4, and the S chart's limits carry that; √(1 − c4²) multiplies it
    // by about 2n, but that term is only about 1/√(2n) of each limit. 1e-12·n bounds both with room to spare.
    const size = 6000
    const values = Array.from({ length: size * 2 }, () => 10 + random.next())
    for (const sigma of SIGMA_METHODS) {
      const settings: Settings = { ...base([0]), subgroup: { kind: 'number', value: size }, sigma }
      for (const kind of ['xbar-r', 'xbar-s'] as const) {
        const found = await compare(kind, { columns: [numeric('X', values)] }, settings)
        expect(found).not.toBe('both refused')
        const beyond = (found as Difference[]).filter(({ python, rust }) => !(typeof python === 'number' && typeof rust === 'number' && Math.abs(python - rust) <= 1e-12 * size * Math.abs(python)))
        expect(beyond, `${sigma}, ${kind}`).toEqual([])
      }
    }
  }, 120_000)

  it('refuses where Python raises: more stages than historical values, and a proportion above 1', async () => {
    const stage = text('Stage', ['A', 'A', 'B', 'B', 'C', 'C'])
    expect(await compare('i', { columns: [numeric('X', [1, 2, 3, 4, 5, 6]), stage] }, { ...base([0]), stage: 1, historical: { mean: [1, 2], sigma: [] } })).toBe('both refused')
    expect(await compare('p', { columns: [numeric('X', [3, 3, 1])] }, { ...base([0]), subgroup: { kind: 'number', value: 2 } })).toBe('both refused')
    expect(await compare('c', { columns: [numeric('X', [-1, -2, 1])] }, base([0]))).toBe('both refused')
    expect(await compare('p', { columns: [numeric('X', [1, 0, 1])] }, { ...base([0]), subgroup: { kind: 'number', value: 2 }, historical: { mean: [1.5], sigma: [] } })).toBe('both refused')
    expect(await compare('np', { columns: [numeric('X', [1, 0, 1])] }, { ...base([0]), subgroup: { kind: 'number', value: 2 }, historical: { mean: [-0.1], sigma: [] } })).toBe('both refused')
  }, 120_000)

  it('keeps, as a Python dict does, only the last data of a repeated name, even where the earlier data would be refused', async () => {
    const pairs = { kind: 'number', value: 2 } as const
    expect(await compare('p', { columns: [numeric('D', [3, 3]), numeric('D', [0, 1])] }, { ...base([0, 1]), subgroup: pairs })).toEqual([])
    const stage = text('Stage', ['A', 'A', 'B', 'B', 'C', 'C'])
    const columns = [numeric('X', [1, 2, 3, 4, 5, 6]), numeric('X', [1, 3]), stage]
    expect(await compare('xbar-r', { columns }, { ...base([0, 1]), subgroup: pairs, stage: 2, historical: { mean: [1, 2], sigma: [] } })).toEqual([])
    expect(await compare('i', { columns: [numeric('A', [1, 2]), numeric('B', [3, 4, 9]), numeric('A', [5, 7, 6])] }, base([0, 1, 2]))).toEqual([])
  }, 120_000)
})

/** Random values for a chart's family: counts of defects for attributes, measurements otherwise. */
function chartValues(random: Random, kind: ControlChartKind, size: number): CellValue[] {
  if (familyOf(kind) !== 'attributes') return randomValues(random)
  const n = [0, 1, 5, 20, 25, 60][Math.floor(random.next() * 6)]
  const rate = random.next() * (kind === 'p' || kind === 'np' ? 0.5 : 6)
  return Array.from({ length: n }, () => (random.next() < 0.08 ? null : Math.min(Math.floor(random.next() * 2 * rate * size + (random.next() < 0.02 ? size * 3 : 0)), 1e9)))
}

/** Random worksheets: one or two columns, each chart, with subgroups by size or ID, stages, tests, σ and historical values. */
function* worksheets(seed: number): Generator<{ k: number; kind: ControlChartKind; worksheet: Worksheet; settings: Settings }> {
  const random = createRandom(seed)
  const pick = <T>(items: readonly T[]): T => items[Math.floor(random.next() * items.length)]
  for (let k = 0; k < 100; k++) {
    const kind = CONTROL_CHARTS[k % CONTROL_CHARTS.length]
    const family = familyOf(kind)
    const size = pick([1, 2, 3, 5, 8])
    const count = 1 + Math.floor(random.next() * 2)
    const columns: Column[] = Array.from({ length: count }, (_, j) => numeric(pick(['Diameter', 'Width', '', 'Diameter']) || `C${j + 1}`, chartValues(random, kind, size)))
    const rows = Math.max(0, ...columns.map((column) => column.values.length))
    const settings: Settings = { ...base(columns.map((_, j) => j)) }
    settings.tests = [1, 2, 3, 4, 5, 6, 7, 8].filter(() => random.next() < 0.6)
    settings.sigma = pick(SIGMA_METHODS)
    if (family === 'subgroups') {
      const layout = random.next() < 0.2 && count === 2 ? 'rows' : 'column'
      settings.layout = layout
      if (layout === 'column') {
        if (random.next() < 0.5) settings.subgroup = { kind: 'number', value: pick([2, 3, 4, 5, 7]) }
        else {
          columns.push(numeric('Lot', Array.from({ length: rows }, (_, i) => Math.floor(i / pick([1, 2, 3, 4, 6])) + (random.next() < 0.05 ? 0.5 : 0))))
          settings.subgroup = { kind: 'column', column: columns.length - 1 }
        }
      }
    } else if (family === 'attributes' && kind !== 'c') {
      if (random.next() < 0.5) settings.subgroup = { kind: 'number', value: size }
      else {
        columns.push(numeric('Inspected', Array.from({ length: rows }, () => (random.next() < 0.05 ? null : size + Math.floor(random.next() * 3) * (random.next() < 0.1 ? 0 : 1)))))
        settings.subgroup = { kind: 'column', column: columns.length - 1 }
      }
    }
    const stages = random.next() < 0.4
    if (stages) {
      const cut = 1 + Math.floor(random.next() * Math.max(1, rows - 1))
      columns.push(text('Phase', Array.from({ length: rows }, (_, i) => (i < cut ? 'Before' : i < cut + 7 ? 'After' : 'Later'))))
      settings.stage = columns.length - 1
    }
    if (random.next() < 0.3) {
      const mean = family === 'attributes' ? (kind === 'p' || kind === 'np' ? 0.05 + random.next() * 0.3 : 0.5 + random.next() * 4) : random.next() * 10
      settings.historical = {
        mean: stages && random.next() < 0.5 ? [mean, null, mean * 1.1] : [random.next() < 0.3 ? null : mean],
        sigma: family === 'attributes' ? [] : [random.next() < 0.5 ? null : 0.1 + random.next()],
      }
    }
    yield { k, kind, worksheet: { columns }, settings }
  }
}
