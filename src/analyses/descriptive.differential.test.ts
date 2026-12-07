// @vitest-environment node
//
// Descriptive statistics in Rust against its Python (see "Validation plan" in CLAUDE.md): the same
// run, from the same worksheet, through both engines, on NIST's reference datasets and on seeded
// random ones, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { differences } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS, type ColumnsSettings } from './commands'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })

/** Run the command in both engines and return where they disagree. */
async function compare(worksheet: Worksheet, settings: ColumnsSettings) {
  const { script, rust } = COMMANDS['stat.basic.descriptive'].build(worksheet, settings, REGIONAL)
  expect(rust).toBeDefined()
  const python = (await runScript(pyodide, script)).value
  return { python, found: differences(python, runRust(rust!).value) }
}

/**
 * A column of random values: of one magnitude or spread over many, with ties, missing values
 * (some at the end, counted as N*), a large offset that the second pass of the mean must correct,
 * or none at all.
 */
export function randomValues(random: Random): CellValue[] {
  const n = [0, 1, 2, 3, 4, 5, 7, 8, 9, 16, 50, 129, 300][Math.floor(random.next() * 13)]
  const kind = Math.floor(random.next() * 5)
  const offset = random.next() < 0.2 ? 10 ** Math.floor(random.next() * 9) : 0
  const value = () => {
    if (random.next() < 0.08) return null
    if (kind === 0) return Math.floor(random.next() * 6) // ties
    if (kind === 1) return (random.next() - 0.5) * 10 ** (Math.floor(random.next() * 24) - 12) // spread wide
    if (kind === 2) return offset + Math.round(random.next() * 1000) / 100 // recorded to 0.01
    if (kind === 3) return -random.next() * 1e6
    return offset + random.next()
  }
  return Array.from({ length: n }, value)
}

describe('Descriptive statistics: Rust against Python', () => {
  it('agrees on NIST’s univariate datasets', async () => {
    const files = import.meta.glob<string>('./references/nist/*.dat', { query: '?raw', import: 'default', eager: true })
    const columns = Object.entries(files).map(([file, text]) => {
      const lines = text.split(/\r?\n/)
      const [, first, last] = lines.join('\n').match(/Data\s+: lines\s+(\d+) to\s+(\d+)/)!
      return numeric(file.replace(/^.*\//, '').replace('.dat', ''), lines.slice(Number(first) - 1, Number(last)).map(Number))
    })
    expect(columns.length).toBe(9)
    const { found } = await compare({ columns }, { columns: columns.map((_, i) => i) })
    expect(found).toEqual([])
  })

  it('agrees on 100 seeded random worksheets', async () => {
    const random = createRandom(20261207)
    for (let k = 0; k < 100; k++) {
      const count = 1 + Math.floor(random.next() * 4)
      // Unnamed columns and repeated names too, which the Python dict keeps once.
      const names = ['Length', 'Width', '', 'Length', 'Diámetro']
      const columns = Array.from({ length: count }, () => numeric(names[Math.floor(random.next() * names.length)], randomValues(random)))
      const { found } = await compare({ columns }, { columns: columns.map((_, i) => i) })
      expect(found, `case ${k}`).toEqual([])
    }
  }, 60_000)

  it('agrees on empty columns, one value, and values that are all the same', async () => {
    const columns = [numeric('A', []), numeric('B', [null, null]), numeric('C', [3.25]), numeric('D', [0.1, 0.1, 0.1, 0.1]), numeric('E', [-0, 0, 1e-320, -1e308, 1e308])]
    const { found } = await compare({ columns }, { columns: [0, 1, 2, 3, 4] })
    expect(found).toEqual([])
  })
})
