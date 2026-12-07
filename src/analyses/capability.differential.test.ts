// @vitest-environment node
//
// Stat › Quality Tools › Capability analysis and Capability summary in Rust against their Python
// (see "Validation plan" in CLAUDE.md): the same run, from the same worksheet, through both engines,
// on the reference datasets, on seeded random worksheets with every estimate of σ within, one- and
// two-sided limits, targets, known values, intervals and the summary's charts, and on edge cases,
// agreeing to 12 significant digits, or both refusing the data.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences, type Difference } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { INDIVIDUAL_METHODS, SUBGROUP_METHODS, type CapabilitySettings, type IndividualMethod, type SubgroupMethod } from './capabilityResult'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import references from './references/capability.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats')
}, 180_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })

type Settings = Omit<CapabilitySettings, 'analysis'>
type Analysis = CapabilitySettings['analysis']

const base = (): Settings => ({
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
  tests: [1, 2, 3, 4, 5, 6, 7, 8],
})

/** The command behind each analysis. */
const IDS = { normal: 'stat.quality.capability.normal', summary: 'stat.quality.capability.summary' } as const

/** Both engines on the same run: what they disagree on, or whether both refused it. */
async function compare(analysis: Analysis, worksheet: Worksheet, settings: Settings): Promise<Difference[] | 'both refused'> {
  const command = COMMANDS[IDS[analysis]] as {
    build: (w: Worksheet, s: Settings, r: typeof REGIONAL) => ReturnType<(typeof COMMANDS)['stat.quality.capability.normal']['build']>
  }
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
  return conditioned(differences(python.value, fromRust.value))
}

/**
 * Z.bench is −Φ⁻¹(p) of the total fraction out of spec, p, a sum whose last bit the two engines
 * may round differently; that moves Z.bench by up to ε/φ(Z.bench), 10⁻¹¹ at Z.bench = −4.6, where
 * p is 1 − 2·10⁻⁶. Within 8 such units the two agree as far as p lets them.
 */
function conditioned(found: Difference[]): Difference[] {
  return found.filter(({ path, python: a, rust: b }) => {
    if (!path.endsWith('.bench') || typeof a !== 'number' || typeof b !== 'number') return true
    const density = Math.exp(-(a * a) / 2) / Math.sqrt(2 * Math.PI)
    return Math.abs(a - b) > (8 * Number.EPSILON) / density
  })
}

type Case = (typeof references.cases)[number]

/** The worksheet and settings that give a reference case (as in capability.python.test.ts). */
function setup(ref: Case): { worksheet: Worksheet; settings: Settings } {
  const data = ref.data as { values?: (number | null)[]; size?: number; ids?: number[]; rows?: number[][] }
  const given = ref.settings as { lsl?: number; usl?: number; target?: number; within?: string; unbiased?: boolean; mean?: number; sigma?: number; K?: number; level?: number; sides?: 'two' | 'lower' }
  const settings = base()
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
  if ((INDIVIDUAL_METHODS as readonly string[]).includes(within)) settings.individualMethod = within as IndividualMethod
  else settings.subgroupMethod = within as SubgroupMethod
  settings.unbiased = given.unbiased ?? true
  settings.historical = { mean: given.mean ?? null, sigma: given.sigma ?? null }
  settings.tolerance = given.K ?? 6
  settings.confidence = given.level ? { level: given.level, sides: given.sides ?? 'two' } : null
  return { worksheet: { columns }, settings }
}

describe('Capability: Rust against Python', () => {
  it('agrees on the reference datasets, as an analysis and as a summary', async () => {
    for (const ref of references.cases) {
      const { worksheet, settings } = setup(ref)
      for (const analysis of ['normal', 'summary'] as const) expect(await compare(analysis, worksheet, settings), `${ref.name}, ${analysis}`).toEqual([])
    }
  }, 120_000)

  it('agrees on 100 seeded random worksheets, with every estimate of σ and setting', async () => {
    const random = createRandom(Number(process.env.SEED ?? 20261209))
    const pick = <T>(items: readonly T[]): T => items[Math.floor(random.next() * items.length)]
    let refused = 0
    for (let k = 0; k < 100; k++) {
      const values = randomValues(random)
      const columns = [numeric(pick(['Diameter', 'Width', '']) || 'C1', values)]
      const settings = base()
      const rows = values.length
      const layout = random.next()
      if (layout < 0.35) settings.subgroup = { kind: 'number', value: pick([1, 1, 2, 3, 5, 8, 10]) }
      else if (layout < 0.7) {
        const width = pick([1, 2, 3, 4, 6, 9, 12])
        columns.push(numeric('Lot', Array.from({ length: rows }, (_, i) => Math.floor(i / width) + (random.next() < 0.05 ? 0.5 : 0))))
        settings.subgroup = { kind: 'column', column: 1 }
      } else {
        const width = pick([2, 3, 4, 5])
        for (let j = 1; j < width; j++) columns.push(numeric(`X${j + 1}`, randomValues(random).slice(0, rows)))
        settings.layout = 'rows'
        settings.columns = columns.map((_, j) => j)
      }
      settings.subgroupMethod = pick(SUBGROUP_METHODS)
      settings.individualMethod = pick(INDIVIDUAL_METHODS)
      settings.unbiased = random.next() < 0.7
      // Limits about the data, one or both sides, now and then crossing or right on it.
      const finite = values.filter((value): value is number => typeof value === 'number')
      const center = finite.length ? finite[Math.floor(random.next() * finite.length)] : 0
      const spread = finite.length ? Math.max(...finite) - Math.min(...finite) || 1 : 1
      const sides = Math.floor(random.next() * 3)
      settings.lsl = sides !== 2 ? center - spread * random.next() * 1.5 : null
      settings.usl = sides !== 1 ? center + spread * random.next() * 1.5 : null
      if (random.next() < 0.3) settings.target = center + spread * (random.next() - 0.5)
      if (random.next() < 0.25) settings.historical = { mean: random.next() < 0.5 ? center : null, sigma: random.next() < 0.7 ? spread * random.next() * 0.5 + 1e-9 : null }
      settings.tolerance = pick([6, 6, 4, 5.15, 8])
      if (random.next() < 0.5) settings.confidence = { level: pick([90, 95, 99, 99.9, 50]) / 100, sides: pick(['two', 'lower'] as const) }
      settings.tests = [1, 2, 3, 4, 5, 6, 7, 8].filter(() => random.next() < 0.6)
      const analysis = random.next() < 0.5 ? 'normal' : 'summary'
      const found = await compare(analysis, { columns }, settings)
      if (found === 'both refused') refused++
      else expect(found, `case ${k}: ${analysis}`).toEqual([])
    }
    // Both give a result, with missing values where there are too few values, for nearly every worksheet.
    expect(refused).toBeLessThan(5)
  }, 120_000)

  it('agrees on the edges: flat data, one value, values on the limits, a gap in every subgroup', async () => {
    const edges: [string, CellValue[], Partial<Settings>][] = [
      ['flat', [5, 5, 5, 5, 5, 5], { lsl: 4, usl: 6 }],
      ['flat subgroups', [5, 5, 5, 5, 5, 5], { lsl: 4, usl: 6, subgroup: { kind: 'number', value: 3 } }],
      ['one value', [5], { lsl: 4, usl: 6 }],
      ['two values', [5, 5.5], { usl: 6, individualMethod: 'mssd' }],
      ['on the limits', [4, 6, 4, 6, 5, 5], { lsl: 4, usl: 6, target: 5 }],
      ['outside', [1, 2, 3, 9, 10, 11], { lsl: 4, usl: 6, confidence: { level: 0.95, sides: 'two' } }],
      ['gaps', [1, null, 2, 3, null, 4, 5, null, 6], { lsl: 0, usl: 7, subgroup: { kind: 'number', value: 3 }, subgroupMethod: 'rbar' }],
      ['singletons in subgroups', [1, null, null, 3, null, null, 5, 6, 7], { lsl: 0, usl: 8, subgroup: { kind: 'number', value: 3 }, subgroupMethod: 'sbar' }],
      ['known σ', [4.9, 5.1, 5.0, 5.2], { lsl: 4, usl: 6, historical: { mean: 5, sigma: 0.1 }, confidence: { level: 0.9, sides: 'lower' } }],
      ['target outside', [4.9, 5.1, 5.0, 5.2], { lsl: 4, usl: 6, target: 7, confidence: { level: 0.95, sides: 'two' } }],
      ['huge', [1e300, 1.5e300, 1.2e300, 1.1e300], { lsl: 0, usl: 2e300 }],
    ]
    for (const [name, values, given] of edges) {
      for (const analysis of ['normal', 'summary'] as const) {
        const found = await compare(analysis, { columns: [numeric('X', values)] }, { ...base(), ...given })
        if (found !== 'both refused') expect(found, `${name}, ${analysis}`).toEqual([])
      }
    }
  }, 120_000)

  it('refuses where Python raises: no limits, or a target with no limits', async () => {
    const columns = [numeric('X', [4, 5, 6, 5.5, 4.5])]
    expect(await compare('normal', { columns }, base())).toBe('both refused')
    expect(await compare('normal', { columns }, { ...base(), target: 5 })).toBe('both refused')
  }, 120_000)

  it('keeps, as a Python dict does, the last of a repeated column name in rows', async () => {
    const columns = [numeric('X', [1, 2, 3, 4]), numeric('X', [2, 3, 4, 5]), numeric('Y', [1.5, 2.5, 3.5, 4.5])]
    expect(await compare('summary', { columns }, { ...base(), layout: 'rows', columns: [0, 1, 2], lsl: 0, usl: 6 })).toEqual([])
  }, 120_000)
})
