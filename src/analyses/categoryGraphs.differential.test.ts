// @vitest-environment node
//
// Graph › Bar chart and Graph › Pie chart in Rust against their Python (see "Validation plan" in
// CLAUDE.md): the same run, from the same worksheet, through both engines, on the reference
// datasets and on seeded random ones with every setting, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import type { BarChartSettings, PieChartSettings } from './categoryGraphs'
import { BAR_LAYOUTS, BAR_PERCENTS, BAR_STATS, CATEGORY_ORDERS } from './categoryGraphsResult'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import references from './references/category-graphs.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })

async function bar(worksheet: Worksheet, settings: BarChartSettings) {
  const { script, rust } = COMMANDS['graph.bar'].build(worksheet, settings, REGIONAL)
  expect(rust).toBeDefined()
  return differences((await runScript(pyodide, script)).value, runRust(rust!).value)
}

async function pie(worksheet: Worksheet, settings: PieChartSettings) {
  const { script, rust } = COMMANDS['graph.pie'].build(worksheet, settings, REGIONAL)
  expect(rust).toBeDefined()
  return differences((await runScript(pyodide, script)).value, runRust(rust!).value)
}

const pick = <T,>(random: Random, items: readonly T[]): T => items[Math.floor(random.next() * items.length)]

/** A category column of a few labels, numbers or text, with some rows left without one. */
function categoryColumn(random: Random, name: string, rows: number): Column {
  const text = random.next() < 0.6
  const labels = text ? pick(random, [['B', 'a', 'C', 'b10', 'b9'], ['Day', 'Night'], ['L1', 'L2', 'L3', 'L4', 'L5', 'L6', 'L7', 'L8', 'L9', 'L10', 'L11']]) : [3, 1, 2.5, -1]
  const values = Array.from({ length: rows + Math.floor(random.next() * 3) - 1 }, () => (random.next() < 0.1 ? null : pick(random, labels as CellValue[])))
  return text ? { name, type: 'text', values } : numeric(name, values)
}

/** Values of a table: counts and amounts, some negative or missing, or anything at all. */
function tableValues(random: Random, rows: number): CellValue[] {
  if (random.next() < 0.3) return randomValues(random)
  const scale = pick(random, [1, 10, 1000, 0.01])
  return Array.from({ length: rows }, () => (random.next() < 0.08 ? null : Math.round((random.next() - 0.1) * 100) * scale))
}

/** A random worksheet: three value columns, then three category columns. */
function worksheet(random: Random) {
  const rows = pick(random, [0, 1, 2, 5, 12, 40, 200])
  const values = [0, 1, 2].map((i) => numeric(['Cost', 'Hours', 'Scrap'][i], tableValues(random, rows)))
  const categories = [0, 1, 2].map((i) => categoryColumn(random, ['Line', 'Shift', 'Area'][i], rows))
  return { columns: [...values, ...categories] }
}

describe('Bar chart: Rust against Python', () => {
  it('agrees on every reference case', async () => {
    type Case = { input: { bars: BarChartSettings['bars']; stat?: BarChartSettings['stat']; ys?: [string, (number | null)[]][]; categories?: { name: string; labels: unknown }[]; layout?: BarChartSettings['layout']; percent?: BarChartSettings['percent']; order?: BarChartSettings['order'] } }
    for (const { input } of references.bar as unknown as Case[]) {
      const expand = (labels: unknown) =>
        (Array.isArray(labels) ? labels : (labels as { runs: [string | null, number][] }).runs.flatMap(([label, n]) => Array<string | null>(n).fill(label))) as (string | null)[]
      const ys = input.ys ?? []
      const categories = input.categories ?? []
      const sheet: Worksheet = {
        columns: [...ys.map(([name, values]) => numeric(name, values)), ...categories.map((c): Column => ({ name: c.name, type: 'text', values: expand(c.labels) }))],
      }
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
      expect(await bar(sheet, settings)).toEqual([])
    }
  })

  it('agrees on 300 seeded random worksheets, with every kind of bar and setting', async () => {
    const random = createRandom(20261216)
    for (let k = 0; k < 300; k++) {
      const sheet = worksheet(random)
      const bars = pick(random, ['counts', 'function', 'table'] as const)
      const ys = bars === 'counts' ? [] : [0, 1, 2].slice(0, 1 + Math.floor(random.next() * 3))
      const most = bars === 'counts' ? 2 : ys.length > 1 ? 1 : 2
      const least = bars === 'counts' ? 1 : 0
      const categories = [3, 4, 5].slice(0, least + Math.floor(random.next() * (most - least + 1)))
      const settings: BarChartSettings = {
        bars,
        ys,
        stat: pick(random, BAR_STATS),
        categories,
        layout: pick(random, BAR_LAYOUTS),
        percent: pick(random, BAR_PERCENTS),
        order: pick(random, CATEGORY_ORDERS),
        labels: false,
      }
      expect(await bar(sheet, settings), `case ${k}: ${JSON.stringify(settings)}`).toEqual([])
    }
  }, 300_000)

  it('agrees on medians and standard deviations of large, tiny and offset values', async () => {
    const sheet: Worksheet = {
      columns: [
        numeric('Y', [1e300, 3e300, 2e300, 1e-300, 3e-300, 2e-300, 1e8 + 0.01, 1e8 + 0.02, 1e8 + 0.04, 5, 5, 5]),
        { name: 'G', type: 'text', values: ['a', 'a', 'a', 'b', 'b', 'b', 'c', 'c', 'c', 'd', 'd', 'd'] },
      ],
    }
    for (const stat of BAR_STATS) {
      if (stat === 'sum' || stat === 'mean') continue // 1e300 + 3e300 + 2e300 overflows in both, where Python raises
      expect(await bar(sheet, { bars: 'function', ys: [0], stat, categories: [1], layout: 'cluster', percent: 'none', order: 'decreasing', labels: false }), stat).toEqual([])
    }
  })
})

describe('Pie chart: Rust against Python', () => {
  it('agrees on 300 seeded random worksheets, with every setting', async () => {
    const random = createRandom(20261217)
    for (let k = 0; k < 300; k++) {
      const sheet = worksheet(random)
      const pies = pick(random, ['counts', 'table'] as const)
      const count = 1 + Math.floor(random.next() * 3)
      const settings: PieChartSettings = {
        pies,
        columns: pies === 'counts' ? [3, 4, 5].slice(0, count) : [0, 1, 2].slice(0, count),
        categories: pies === 'table' ? pick(random, [3, 4, 5]) : -1,
        by: random.next() < 0.4 ? 5 : -1,
        order: pick(random, CATEGORY_ORDERS),
        combine: pick(random, [null, null, 1, 5, 20, 50]),
        labels: 'percent',
      }
      expect(await pie(sheet, settings), `case ${k}: ${JSON.stringify(settings)}`).toEqual([])
    }
  }, 300_000)

  it('agrees on many small categories, which go into Other', async () => {
    const labels = Array.from({ length: 40 }, (_, i) => `C${i}`)
    const sheet: Worksheet = {
      columns: [numeric('V', labels.map((_, i) => (i % 7) + 1)), { name: 'L', type: 'text', values: labels }],
    }
    for (const combine of [null, 2, 10]) {
      for (const order of CATEGORY_ORDERS) expect(await pie(sheet, { pies: 'table', columns: [0], categories: 1, by: -1, order, combine, labels: 'count' }), `${combine} ${order}`).toEqual([])
    }
  })
})
