// @vitest-environment node
//
// Graph › Scatterplot, Matrix plot and Bubble plot in Rust against their Python (see "Validation
// plan" in CLAUDE.md): the same run, from the same worksheet, through both engines, on the reference
// datasets and on seeded random ones, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import references from './references/graph-statistics.json'
import type { BubbleSettings, MatrixSettings, ScatterSettings } from './relationGraphs'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: Column['values']): Column => ({ name, type: 'numeric', values })

async function compare<K extends 'graph.scatterplot' | 'graph.matrix' | 'graph.bubble'>(
  command: K,
  worksheet: Worksheet,
  settings: { 'graph.scatterplot': ScatterSettings; 'graph.matrix': MatrixSettings; 'graph.bubble': BubbleSettings }[K],
) {
  const { script, rust } = COMMANDS[command].build(worksheet, settings as never, REGIONAL)
  expect(rust).toBeDefined()
  return differences((await runScript(pyodide, script)).value, runRust(rust!).value)
}

/** A group column of a few labels, numbers or text, with some rows left without one. */
function groupColumn(random: Random, rows: number): Column {
  const text = random.next() < 0.5
  const labels = text ? ['B', 'a', 'C', 'b10'] : [3, 1, 2.5, -1]
  const values = Array.from({ length: rows }, () => (random.next() < 0.1 ? null : labels[Math.floor(random.next() * labels.length)]))
  return text ? { name: 'Machine', type: 'text', values } : numeric('Shift', values)
}

/** A column that follows another along a line, with noise, a large offset or none. */
function related(random: Random, x: readonly CellValue[]): CellValue[] {
  const [a, b] = [(random.next() - 0.5) * 10 ** Math.floor(random.next() * 7), (random.next() - 0.5) * 4]
  const noise = [0, 1e-9, 0.1, 10][Math.floor(random.next() * 4)]
  return x.map((v) => (typeof v !== 'number' || random.next() < 0.05 ? null : a + b * v + noise * (random.next() - 0.5)))
}

/** Random worksheets: two to four columns, some following the first, half with a group column. */
function* worksheets(seed: number) {
  const random = createRandom(seed)
  for (let k = 0; k < 100; k++) {
    const first = randomValues(random)
    const count = 2 + Math.floor(random.next() * 3)
    const columns = [numeric('X', first)]
    for (let i = 1; i < count; i++) columns.push(numeric(`V${i}`, random.next() < 0.5 ? related(random, first) : randomValues(random)))
    const rows = Math.max(0, ...columns.map((column) => column.values.length))
    const grouped = random.next() < 0.5
    yield { k, random, worksheet: { columns: grouped ? [...columns, groupColumn(random, rows)] : columns }, count, group: grouped ? count : -1 }
  }
}

describe('Scatterplot: Rust against Python', () => {
  it('agrees on NIST’s Norris data and the feed and roughness data', async () => {
    for (const ref of [references.regression.norris, references.regression.feed]) {
      const worksheet: Worksheet = { columns: [numeric('y', ref.y), numeric('x', ref.x)] }
      expect(await compare('graph.scatterplot', worksheet, { ys: [0], x: 1, group: -1, line: 'linear' })).toEqual([])
    }
  })

  it('agrees on 100 seeded random worksheets, with and without groups', async () => {
    for (const { k, random, worksheet, count, group } of worksheets(20261213)) {
      const ys = Array.from({ length: count - 1 }, (_, i) => i + 1)
      const line = (['none', 'linear', 'connect'] as const)[Math.floor(random.next() * 3)]
      expect(await compare('graph.scatterplot', worksheet, { ys, x: 0, group, line }), `case ${k}`).toEqual([])
    }
  }, 120_000)

  it('agrees on empty, single, constant and vertical data', async () => {
    const worksheet: Worksheet = {
      columns: [numeric('A', []), numeric('B', [5]), numeric('C', [3, 3, 3]), numeric('D', [1, 2, 3]), numeric('E', [null, 2, null, 4])],
    }
    for (let x = 0; x < 5; x++) expect(await compare('graph.scatterplot', worksheet, { ys: [0, 1, 2, 3, 4], x, group: -1, line: 'linear' }), `x ${x}`).toEqual([])
  })
})

describe('Matrix plot: Rust against Python', () => {
  it('agrees on the molding records', async () => {
    const { columns } = references.correlation.molding
    const worksheet: Worksheet = { columns: Object.entries(columns).map(([name, values]) => numeric(name, values)) }
    for (const line of [false, true]) expect(await compare('graph.matrix', worksheet, { columns: [0, 1, 2, 3], group: -1, layout: 'full', line })).toEqual([])
  })

  it('agrees on 100 seeded random worksheets, with and without groups and lines', async () => {
    for (const { k, random, worksheet, count, group } of worksheets(20261214)) {
      const settings: MatrixSettings = { columns: Array.from({ length: count }, (_, i) => i), group, layout: 'lower', line: random.next() < 0.5 }
      expect(await compare('graph.matrix', worksheet, settings), `case ${k}`).toEqual([])
    }
  }, 120_000)

  it('agrees on empty, single and constant columns', async () => {
    const worksheet: Worksheet = { columns: [numeric('A', []), numeric('B', [5]), numeric('C', [3, 3, 3]), numeric('D', [1, 2, 3]), numeric('G', [1, 2, 1])] }
    for (const group of [-1, 4]) expect(await compare('graph.matrix', worksheet, { columns: [0, 1, 2, 3], group, layout: 'full', line: true })).toEqual([])
  })
})

describe('Bubble plot: Rust against Python', () => {
  it('agrees on the presses', async () => {
    const { Age, Downtime, Output } = references.correlation.presses.columns
    const worksheet: Worksheet = { columns: [numeric('Age', [...Age, 9, null]), numeric('Downtime', [...Downtime, 7, 3]), numeric('Output', [...Output, -5, 10])] }
    expect(await compare('graph.bubble', worksheet, { y: 1, x: 0, size: 2, group: -1, label: -1 })).toEqual([])
  })

  it('agrees on 100 seeded random worksheets, with and without groups', async () => {
    for (const { k, random, worksheet, count, group } of worksheets(20261215)) {
      // With a group column and no rows, v1's Python stops (np.array([]) is a float array, which
      // `&` refuses); the dialogs only offer columns that hold values, so no one meets it.
      const settings: BubbleSettings = { y: random.next() < 0.5 ? 1 : 0, x: 0, size: count - 1, group, label: random.next() < 0.3 ? 0 : -1 }
      if (group >= 0 && [settings.x, settings.y, settings.size].every((i) => worksheet.columns[i].values.length === 0)) continue
      expect(await compare('graph.bubble', worksheet, settings), `case ${k}`).toEqual([])
    }
  }, 120_000)

  it('agrees on empty and all-negative sizes', async () => {
    const worksheet: Worksheet = { columns: [numeric('A', []), numeric('B', [1, 2]), numeric('S', [-1, -2]), numeric('Z', [0, 0])] }
    expect(await compare('graph.bubble', worksheet, { y: 0, x: 0, size: 0, group: -1, label: -1 })).toEqual([])
    expect(await compare('graph.bubble', worksheet, { y: 1, x: 1, size: 2, group: -1, label: -1 })).toEqual([])
    expect(await compare('graph.bubble', worksheet, { y: 1, x: 1, size: 3, group: -1, label: -1 })).toEqual([])
  })
})
