// @vitest-environment node
//
// Stat › Quality Tools › Run chart, Chunky-data check and Cause-and-effect diagram in Rust against
// their Python (see "Validation plan" in CLAUDE.md): the same run, from the same worksheet, through
// both engines, on the reference datasets and on seeded random worksheets with every layout and
// setting, agreeing to 12 significant digits, or both refusing the data.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences, type Difference } from '../engine/differential'
import config from '../engine/pyodide.json'
import type { PythonScript, RustCall } from '../engine/protocol'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import type { CauseEffectSettings } from './causeEffect'
import type { ChunkySettings } from './chunky'
import type { SubgroupSpec } from './controlData'
import { randomValues } from './descriptive.differential.test'
import references from './references/quality-tools.json'
import type { RunChartSettings } from './runChart'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const text = (name: string, values: CellValue[]): Column => ({ name, type: 'text', values })

/** Both engines on the same run: what they disagree on, or whether both refused it. */
async function compare(built: { script: PythonScript; rust?: RustCall }): Promise<Difference[] | 'both refused'> {
  expect(built.rust).toBeDefined()
  const python = await runScript(pyodide, built.script).then(
    (outcome) => ({ value: outcome.value }),
    (error: unknown) => ({ error }),
  )
  let fromRust: { value: unknown } | { error: unknown }
  try {
    fromRust = { value: runRust(built.rust!).value }
  } catch (error) {
    fromRust = { error }
  }
  if ('error' in python && 'error' in fromRust) return 'both refused'
  if ('error' in python) return [{ path: 'error', python: String(python.error).split('\n').slice(-2).join(' '), rust: 'a result' }]
  if ('error' in fromRust) return [{ path: 'error', python: 'a result', rust: String(fromRust.error) }]
  return differences(python.value, fromRust.value)
}

const runChart = (worksheet: Worksheet, settings: RunChartSettings) => compare(COMMANDS['stat.quality.run-chart'].build(worksheet, settings, REGIONAL))
const chunky = (worksheet: Worksheet, settings: ChunkySettings) => compare(COMMANDS['stat.quality.chunky-data'].build(worksheet, settings, REGIONAL))
const causeEffect = (worksheet: Worksheet, settings: CauseEffectSettings) => compare(COMMANDS['stat.quality.cause-effect'].build(worksheet, settings, REGIONAL))

interface SubgroupData {
  values?: (number | null)[]
  size?: number
  ids?: number[]
  rows?: (number | null)[][]
}

/** The worksheet and layout of a reference case's data (as in qualityTools.python.test.ts). */
function setup(data: SubgroupData): { worksheet: Worksheet; layout: 'column' | 'rows'; columns: number[]; subgroup: SubgroupSpec } {
  if (data.rows) {
    const width = data.rows[0].length
    const columns = Array.from({ length: width }, (_, j) => numeric(`X${j + 1}`, data.rows!.map((row) => row[j])))
    return { worksheet: { columns }, layout: 'rows', columns: columns.map((_, j) => j), subgroup: { kind: 'number', value: 1 } }
  }
  const columns = [numeric('Data', data.values ?? [])]
  if (data.ids) columns.push(numeric('ID', data.ids))
  const subgroup: SubgroupSpec = data.ids ? { kind: 'column', column: 1 } : { kind: 'number', value: data.size ?? 1 }
  return { worksheet: { columns }, layout: 'column', columns: [0], subgroup }
}

/** Random worksheets: one or two columns of varied values, by single values, subgroups of a size, an ID column or rows. */
function* worksheets(seed: number, values: (random: Random) => CellValue[]) {
  const random = createRandom(seed)
  for (let k = 0; k < 100; k++) {
    const count = 1 + Math.floor(random.next() * 2)
    const columns = Array.from({ length: count }, (_, j) => numeric(['Bore', 'Gap', ''][Math.floor(random.next() * 3)] || `C${j + 1}`, values(random)))
    const rows = Math.max(0, ...columns.map((column) => column.values.length))
    const chosen = columns.map((_, j) => j)
    const pick = random.next()
    let layout: 'column' | 'rows' = 'column'
    let subgroup: SubgroupSpec = { kind: 'number', value: 1 }
    if (pick < 0.15 && count === 2) layout = 'rows'
    else if (pick < 0.5) subgroup = { kind: 'number', value: 2 + Math.floor(random.next() * 5) }
    else if (pick < 0.7) {
      columns.push(numeric('Lot', Array.from({ length: rows }, (_, i) => Math.floor(i / (1 + Math.floor(random.next() * 4))))))
      subgroup = { kind: 'column', column: columns.length - 1 }
    }
    yield { k, random, worksheet: { columns }, layout, columns: chosen, subgroup }
  }
}

/** Values recorded to a step, as real measurements are, with missing ones; sometimes the descriptive tests' wide values. */
function recorded(random: Random): CellValue[] {
  if (random.next() < 0.3) return randomValues(random)
  const step = [0.001, 0.01, 0.05, 0.5, 1, 10][Math.floor(random.next() * 6)]
  const center = [0, 12, 250, -3, 1e6][Math.floor(random.next() * 5)]
  const n = [0, 1, 2, 5, 12, 30, 80][Math.floor(random.next() * 7)]
  const spread = 1 + Math.floor(random.next() * 8)
  return Array.from({ length: n }, () => (random.next() < 0.08 ? null : Math.round((center + (Math.floor(random.next() * spread) - spread / 2) * step) * 1e6) / 1e6))
}

describe('Run chart: Rust against Python', () => {
  it('agrees on the reference datasets, with both plots', async () => {
    for (const ref of references.runChart) {
      const { worksheet, layout, columns, subgroup } = setup(ref.data as SubgroupData)
      for (const plot of ['mean', 'median'] as const) expect(await runChart(worksheet, { layout, columns, subgroup, plot }), `${ref.name}, ${plot}`).toEqual([])
    }
  }, 120_000)

  it('agrees on 100 seeded random worksheets, with every layout', async () => {
    for (const { k, random, worksheet, layout, columns, subgroup } of worksheets(20261209, recorded)) {
      const plot = random.next() < 0.5 ? 'mean' : 'median'
      expect(await runChart(worksheet, { layout, columns, subgroup, plot }), `case ${k}`).toEqual([])
    }
  }, 120_000)

  it('agrees on long series, where the runs’ variance needs Python’s exact whole numbers', async () => {
    const random = createRandom(11)
    const values = Array.from({ length: 70_000 }, () => Math.round(random.next() * 1000) / 10)
    expect(await runChart({ columns: [numeric('X', values)] }, { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, plot: 'mean' })).toEqual([])
  }, 60_000)
})

describe('Chunky-data check: Rust against Python', () => {
  it('agrees on the reference datasets, with the increment found and given', async () => {
    for (const ref of references.chunky.cases) {
      const { worksheet, layout, columns, subgroup } = setup(ref.data as SubgroupData)
      for (const increment of [ref.settings.increment, null, 0.001, 0.2]) expect(await chunky(worksheet, { layout, columns, subgroup, increment }), `${ref.name}, ${increment}`).toEqual([])
    }
  }, 120_000)

  it('agrees on 100 seeded random worksheets, with every layout and increment', async () => {
    let refused = 0
    for (const { k, random, worksheet, layout, columns, subgroup } of worksheets(20261210, recorded)) {
      const increment = random.next() < 0.7 ? null : [0.01, 0.5, 1e-12, 3][Math.floor(random.next() * 4)]
      const found = await chunky(worksheet, { layout, columns, subgroup, increment })
      if (found === 'both refused') refused++
      else expect(found, `case ${k}`).toEqual([])
    }
    // Some limits too large to count their values in, which both refuse; most runs give checks.
    expect(refused).toBeLessThan(10)
  }, 120_000)

  it('finds the same increment in values far apart, negative zeros, and the finest and largest doubles', async () => {
    for (const values of [
      [1e30, 1e-12, 5],
      [-0, 0, 0.5, -0.5],
      [5e-324, 1e-323, 0],
      [1.7976931348623157e308, 1e308, 1e-300],
      [0.1 + 0.2, 0.6, 1.25, 1 / 3],
      [123456789012.5, 123456789012.25, 7e-8],
      [-1e-5, 2.5e-6, 1e-6],
      [-1e308, 1e308],
      [-9e307, 9e307, 9e307],
      [-1e308, 1e308, 0],
    ]) {
      const settings: ChunkySettings = { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, increment: null }
      const found = await chunky({ columns: [numeric('X', values)] }, settings)
      expect(found === 'both refused' ? [] : found, String(values)).toEqual([])
    }
  }, 120_000)
})

describe('Run chart and Chunky-data check: the refusals and dicts of Python', () => {
  it('refuses subgroup means whose sum overflows, as math.fsum raises', async () => {
    const settings: RunChartSettings = { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 2 }, plot: 'mean' }
    expect(await runChart({ columns: [numeric('X', [1e308, 1e308, 1, 2])] }, settings)).toBe('both refused')
    expect(await runChart({ columns: [numeric('X', [1e308, 1e308, 1, 2])] }, { ...settings, plot: 'median' })).toEqual([])
  }, 120_000)

  it('keeps only the last data of a repeated name, even where the earlier data would be refused', async () => {
    const settings: ChunkySettings = { layout: 'column', columns: [0, 1], subgroup: { kind: 'number', value: 1 }, increment: 1e-12 }
    expect(await chunky({ columns: [numeric('X', [0, 1e300, 0]), numeric('X', [1, 2, 3])] }, settings)).toEqual([])
    const run: RunChartSettings = { layout: 'column', columns: [0, 1, 2], subgroup: { kind: 'number', value: 1 }, plot: 'mean' }
    expect(await runChart({ columns: [numeric('A', [1, 2, 3]), numeric('B', [4, 6, 5]), numeric('A', [9, 7, 8, 1])] }, run)).toEqual([])
  }, 120_000)
})

describe('Cause-and-effect diagram: Rust against Python', () => {
  it('agrees on causes with blanks, repeats, white space, quotes and line breaks, numbers and dates', async () => {
    const random = createRandom(5)
    const words = ['Training', ' Training', 'New hire', '', '  ', 'He said "too hot"', 'a\nb', 'back\\slash', 'ñandú', ' Fatigue　', '\u001cSep\u001f', 'Wear']
    for (let k = 0; k < 40; k++) {
      const columns: Column[] = [
        text('People', Array.from({ length: Math.floor(random.next() * 30) }, () => (random.next() < 0.1 ? null : words[Math.floor(random.next() * words.length)]))),
        numeric('Temp', Array.from({ length: Math.floor(random.next() * 10) }, () => (random.next() < 0.2 ? null : Math.round(random.next() * 40) / 2))),
        { name: 'When', type: 'date', values: [Date.UTC(2026, 11, 7), null, Date.UTC(2026, 11, 7), Date.UTC(2025, 0, 1)] },
        text('Many', Array.from({ length: 260 }, (_, i) => `Cause ${i % 230}`)),
      ]
      const settings: CauseEffectSettings = {
        effect: random.next() < 0.2 ? '' : '  Shaft too large ',
        branches: [
          { label: 'Personnel', column: 0 },
          { label: '', column: 1 },
          { label: ' Dates ', column: 2 },
          { label: 'Methods', column: -1 },
          { label: '', column: -1 },
          { label: 'Many', column: 3 },
        ].filter(() => random.next() < 0.8),
        dropEmpty: random.next() < 0.5,
      }
      expect(await causeEffect({ columns }, settings), `case ${k}`).toEqual([])
    }
  }, 120_000)
})
