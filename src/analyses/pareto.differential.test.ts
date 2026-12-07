// @vitest-environment node
//
// The Pareto chart in Rust against its Python (see "Validation plan" in CLAUDE.md): the same run,
// from the same worksheet, through both engines, on the reference datasets and on seeded random
// ones, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import type { ParetoSettings } from './pareto'
import references from './references/quality-tools.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })
const text = (name: string, values: CellValue[]): Column => ({ name, type: 'text', values })

/** Run the command in both engines and return where they disagree. */
async function compare(worksheet: Worksheet, settings: ParetoSettings) {
  const { script, rust } = COMMANDS['stat.quality.pareto'].build(worksheet, settings, REGIONAL)
  expect(rust).toBeDefined()
  const python = (await runScript(pyodide, script)).value
  return { python, found: differences(python, runRust(rust!).value) }
}

describe('Pareto chart: Rust against Python', () => {
  it.each(references.pareto.map((ref) => [ref.name, ref] as const))('agrees on the reference case %s', async (_, ref) => {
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
    const { found } = await compare({ columns }, settings)
    expect(found).toEqual([])
  })

  /** A worksheet of random defects, frequencies and shifts, with blanks, zeros, negatives and missing values. */
  function randomCase(random: Random): { worksheet: Worksheet; settings: ParetoSettings } {
    const pick = <T,>(items: readonly T[]) => items[Math.floor(random.next() * items.length)]
    const rows = Math.floor(random.next() * 400)
    const labels = ['Scratch', 'Dent', 'Burr', 'Warp', 'Stain', 'Crack', 'Porosity', 'Gap', 'Paint run', ' Label ', '']
    const count = () => {
      const u = random.next()
      if (u < 0.05) return null
      if (u < 0.1) return -random.next() * 10
      if (u < 0.15) return 0
      if (u < 0.5) return Math.floor(random.next() * 50)
      return random.next() * 10 ** (Math.floor(random.next() * 12) - 4)
    }
    const columns: Column[] = [text('Defect', Array.from({ length: rows }, () => (random.next() < 0.05 ? null : pick(labels))))]
    const settings: ParetoSettings = { defects: 0, frequencies: -1, by: -1, combine: random.next() < 0.2 ? null : pick([0.001, 50, 80, 95, 99.999, random.next() * 100]) }
    if (random.next() < 0.6) {
      columns.push(numeric('Count', Array.from({ length: rows }, count)))
      settings.frequencies = 1
    }
    if (random.next() < 0.4) {
      columns.push(text('Shift', Array.from({ length: rows }, () => (random.next() < 0.05 ? null : pick(['A', 'B', 'C'])))))
      settings.by = columns.length - 1
    }
    return { worksheet: { columns }, settings }
  }

  it('agrees on 100 seeded random worksheets', async () => {
    const random = createRandom(20261205)
    for (let k = 0; k < 100; k++) {
      const { worksheet, settings } = randomCase(random)
      const { found } = await compare(worksheet, settings)
      expect(found, `case ${k}`).toEqual([])
    }
  }, 60_000)

  it('agrees on a tie that only exact numbers keep', async () => {
    // B's count equals A's two counts added, so both engines must read each number exactly.
    const worksheet = { columns: [text('Defect', ['B', 'A', 'A']), numeric('N', [7.2807536163217605, 2.91, 4.37075361632176])] }
    const { python, found } = await compare(worksheet, { defects: 0, frequencies: 1, by: -1, combine: null })
    expect(found).toEqual([])
    expect((python as { groups: { bars: { label: string }[] }[] }).groups[0].bars[0].label).toBe('B')
  })

  it('agrees exactly at the threshold for combining', async () => {
    for (const combine of [49, 50, 75]) {
      const worksheet = { columns: [text('Defect', ['A', 'B', 'C', 'D']), numeric('N', [5, 5, 5, 5])] }
      expect((await compare(worksheet, { defects: 0, frequencies: 1, by: -1, combine })).found, `${combine}`).toEqual([])
    }
  })

  it('agrees on labels cut in the middle of a character', async () => {
    // LEFT("😀 Dent", 1) keeps half of a surrogate pair, which is not valid text.
    const worksheet = { columns: [text('Defect', ['\ud83d', '😀 Dent', '\ud83d', 'x\udc00'])] }
    const { python, found } = await compare(worksheet, { defects: 0, frequencies: -1, by: -1, combine: null })
    expect(found).toEqual([])
    expect((python as { groups: { bars: { label: string }[] }[] }).groups[0].bars.map((bar) => bar.label)).toEqual(['\ufffd', '😀 Dent', 'x\ufffd'])
  })

  it('agrees on an empty column and when every count is zero', async () => {
    for (const worksheet of [{ columns: [text('Defect', [])] }, { columns: [text('Defect', ['A', 'B']), numeric('N', [0, 0])] }]) {
      const settings: ParetoSettings = { defects: 0, frequencies: worksheet.columns.length - 1 || -1, by: -1, combine: 95 }
      expect((await compare(worksheet, settings)).found).toEqual([])
    }
  })
})
