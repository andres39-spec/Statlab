// @vitest-environment node
//
// Graph › Histogram, Boxplot, Individual value plot and Time series plot in Rust against their
// Python (see "Validation plan" in CLAUDE.md): the same run, from the same worksheet, through both
// engines, on the reference datasets and on seeded random ones, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { Column, Worksheet } from '../data/worksheet'
import { differences, shapeAgree, SYMMETRIC } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import references from './references/normality.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const
const GRAPHS = ['graph.histogram', 'graph.boxplot', 'graph.individual-value', 'graph.time-series'] as const
type Graph = (typeof GRAPHS)[number]

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy')
}, 120_000)

const numeric = (name: string, values: Column['values']): Column => ({ name, type: 'numeric', values })

/** Each graph's settings for these columns, the group or stamp column being the last when `extra`. */
function settings(graph: Graph, columns: number[], extra: number, flag: boolean) {
  if (graph === 'graph.histogram') return { columns, fit: flag }
  if (graph === 'graph.time-series') return { columns, stamp: extra, overlay: flag }
  return { columns, group: extra, showMean: flag }
}

/** Run a graph in both engines and return where they disagree. */
async function compare(graph: Graph, worksheet: Worksheet, columns: number[], extra = -1, flag = true) {
  // Each graph's build takes its own settings, which `settings` makes to match.
  const command = COMMANDS[graph] as unknown as { build: (w: Worksheet, s: unknown, r: typeof REGIONAL) => { script: Parameters<typeof runScript>[1]; rust?: Parameters<typeof runRust>[0] } }
  const { script, rust } = command.build(worksheet, settings(graph, columns, extra, flag), REGIONAL)
  expect(rust, graph).toBeDefined()
  const python = (await runScript(pyodide, script)).value
  return shapeAgree(differences(python, runRust(rust!).value))
}

/** A group column of a few labels, numbers or text, with some rows left without one. */
function groupColumn(random: Random, rows: number): Column {
  const text = random.next() < 0.5
  const labels = text ? ['B', 'a', 'C', 'b10', 'b9'] : [3, 1, 2.5, -1]
  const values = Array.from({ length: rows }, () => (random.next() < 0.1 ? null : labels[Math.floor(random.next() * labels.length)]))
  return text ? { name: 'Machine', type: 'text', values } : numeric('Shift', values)
}

describe('Core graphs: Rust against Python', () => {
  it.each(GRAPHS)('%s agrees on the reference datasets', async (graph) => {
    const columns = Object.entries(references.cases).map(([name, ref]) => numeric(name, ref.values))
    expect(await compare(graph, { columns }, columns.map((_, i) => i))).toEqual([])
  })

  it.each(GRAPHS)('%s agrees on symmetric data, whose skewness is about 0', async (graph) => {
    const columns = SYMMETRIC.map((values, i) => numeric(`S${i}`, values))
    expect(await compare(graph, { columns }, columns.map((_, i) => i))).toEqual([])
  })

  it.each(GRAPHS)('%s agrees on 100 seeded random worksheets, with and without groups', async (graph) => {
    const random = createRandom(20261210)
    for (let k = 0; k < 100; k++) {
      const count = 1 + Math.floor(random.next() * 3)
      const names = ['Length', 'Width', '', 'Length']
      const columns = Array.from({ length: count }, () => numeric(names[Math.floor(random.next() * names.length)], randomValues(random)))
      const rows = Math.max(0, ...columns.map((column) => column.values.length))
      const grouped = random.next() < 0.5
      const worksheet = { columns: grouped ? [...columns, groupColumn(random, rows)] : columns }
      const found = await compare(graph, worksheet, columns.map((_, i) => i), grouped ? count : -1, random.next() < 0.5)
      expect(found, `case ${k}`).toEqual([])
    }
  }, 120_000)

  it.each(GRAPHS)('%s agrees on empty, single, constant and coarsely recorded columns', async (graph) => {
    const columns = [
      numeric('A', []),
      numeric('B', [null, null]),
      numeric('C', [5]),
      numeric('D', [3, 3, 3, 3]),
      numeric('E', [0.03, 0.05, 0.04, 0.03]),
      numeric('F', [-120, 0, 1e6, 7, 7, 7]),
      numeric('G', [25.01, 25.02, 25.0, 24.99, 25.01]),
      numeric('H', [1e-7, 2e-7, 1.5e-7]),
    ]
    expect(await compare(graph, { columns }, columns.map((_, i) => i))).toEqual([])
  })
})
