// @vitest-environment node
//
// Graph › Dotplot and Graph › Interval plot in Rust against their Python (see "Validation plan" in
// CLAUDE.md): the same run, from the same worksheet, through both engines, on the reference
// datasets and on seeded random ones with every interval setting, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { Column, Worksheet } from '../data/worksheet'
import { differences } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import references from './references/graph-statistics.json'
import type { IntervalSettings } from './spreadGraphs'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy, scipy.stats')
}, 120_000)

const numeric = (name: string, values: Column['values']): Column => ({ name, type: 'numeric', values })

async function dotplot(worksheet: Worksheet, columns: number[], group = -1) {
  const { script, rust } = COMMANDS['graph.dotplot'].build(worksheet, { columns, group }, REGIONAL)
  expect(rust).toBeDefined()
  return differences((await runScript(pyodide, script)).value, runRust(rust!).value)
}

async function interval(worksheet: Worksheet, columns: number[], group: number, settings: IntervalSettings) {
  const { script, rust } = COMMANDS['graph.interval'].build(worksheet, { columns, group, ...settings }, REGIONAL)
  expect(rust).toBeDefined()
  return differences((await runScript(pyodide, script)).value, runRust(rust!).value)
}

/** A group column of a few labels, numbers or text, with some rows left without one. */
function groupColumn(random: Random, rows: number): Column {
  const text = random.next() < 0.5
  const labels = text ? ['B', 'a', 'C', 'b10', 'b9'] : [3, 1, 2.5, -1]
  const values = Array.from({ length: rows }, () => (random.next() < 0.1 ? null : labels[Math.floor(random.next() * labels.length)]))
  return text ? { name: 'Machine', type: 'text', values } : numeric('Shift', values)
}

/** Random worksheets: one to three columns of varied values, half of them with a group column. */
function* worksheets(seed: number) {
  const random = createRandom(seed)
  for (let k = 0; k < 100; k++) {
    const count = 1 + Math.floor(random.next() * 3)
    const names = ['Length', 'Width', '', 'Length']
    const columns = Array.from({ length: count }, () => numeric(names[Math.floor(random.next() * names.length)], randomValues(random)))
    const rows = Math.max(0, ...columns.map((column) => column.values.length))
    const grouped = random.next() < 0.5
    yield { k, random, worksheet: { columns: grouped ? [...columns, groupColumn(random, rows)] : columns }, chosen: columns.map((_, i) => i), group: grouped ? count : -1 }
  }
}

const EDGES = [
  numeric('A', []),
  numeric('B', [null, null]),
  numeric('C', [5]),
  numeric('D', [3, 3, 3, 3]),
  numeric('E', [0.03, 0.05, 0.04, 0.03]),
  numeric('F', [-120, 0, 1e6, 7, 7, 7]),
  numeric('G', [25.01, 25.02, 25.0, 24.99, 25.01]),
  numeric('H', [1e-7, 2e-7, 1.5e-7]),
]

describe('Dotplot: Rust against Python', () => {
  it('agrees on the reference datasets', async () => {
    for (const ref of [references.dotplot.cycle, references.dotplot.wide]) expect(await dotplot({ columns: [numeric('X', ref.values)] }, [0])).toEqual([])
  })

  it('agrees on 100 seeded random worksheets, with and without groups', async () => {
    for (const { k, worksheet, chosen, group } of worksheets(20261211)) expect(await dotplot(worksheet, chosen, group), `case ${k}`).toEqual([])
  }, 120_000)

  it('agrees on empty, single, constant and coarsely recorded columns', async () => {
    for (const [i] of EDGES.entries()) expect(await dotplot({ columns: EDGES }, [i]), EDGES[i].name).toEqual([])
    expect(await dotplot({ columns: EDGES }, EDGES.map((_, i) => i))).toEqual([])
  })

  // Values more than 2^31 widths from 0, which v1's Python once stacked as int32 (Pyodide's default
  // int): every one of them landed in a single stack.
  it('agrees on values far from 0: millisecond timestamps and 1e15', async () => {
    const columns = [numeric('Stamp', [1700000000123, 1700000000456, 1700000000789, 1700000001500, 1700000002999]), numeric('Big', [1e15 + 1, 1e15 + 2, 1e15 + 3, 1e15 + 5])]
    for (const i of [0, 1]) expect(await dotplot({ columns }, [i]), columns[i].name).toEqual([])
  })
})

describe('Interval plot: Rust against Python', () => {
  it('agrees on the reference groups, pooled or not, at 90, 95 and 99%', async () => {
    const { etch, hardness } = references.interval
    for (const groups of [etch.groups, hardness.groups] as Record<string, number[]>[]) {
      const labels = Object.entries(groups).flatMap(([label, values]) => values.map(() => label))
      const worksheet: Worksheet = { columns: [numeric('Y', Object.values(groups).flat()), { name: 'G', type: 'text', values: labels }] }
      for (const level of [90, 95, 99]) {
        for (const pooled of [false, true]) expect(await interval(worksheet, [0], 1, { bars: 'ci', level, pooled, showData: true })).toEqual([])
      }
      expect(await interval(worksheet, [0], 1, { bars: 'se', level: 95, pooled: false, showData: false })).toEqual([])
    }
  })

  it('agrees on 100 seeded random worksheets, with every setting', async () => {
    for (const { k, random, worksheet, chosen, group } of worksheets(20261212)) {
      const settings: IntervalSettings = {
        bars: random.next() < 0.75 ? 'ci' : 'se',
        level: [80, 90, 95, 99, 99.9, 99.99][Math.floor(random.next() * 6)],
        pooled: random.next() < 0.5,
        showData: random.next() < 0.5,
      }
      expect(await interval(worksheet, chosen, group, settings), `case ${k}`).toEqual([])
    }
  }, 120_000)

  it('agrees on empty, single, constant and coarsely recorded columns', async () => {
    const worksheet: Worksheet = { columns: [...EDGES, numeric('G', [1, 1, 2, 2, 2, 1])] }
    for (const pooled of [false, true]) expect(await interval(worksheet, EDGES.map((_, i) => i), EDGES.length, { bars: 'ci', level: 95, pooled, showData: true })).toEqual([])
    expect(await interval(worksheet, EDGES.map((_, i) => i), -1, { bars: 'se', level: 95, pooled: false, showData: true })).toEqual([])
  })
})
