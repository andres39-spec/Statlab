// @vitest-environment node
//
// The normality test in Rust against its Python (see "Validation plan" in CLAUDE.md): the same
// run, from the same worksheet, through both engines, on the reference datasets and on seeded
// random ones, by each of the three tests, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom } from '../data/random'
import type { CellValue, Worksheet } from '../data/worksheet'
import { differences } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import { NORMALITY_TESTS, type NormalityTest } from './normality'
import references from './references/normality.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
}, 120_000)

const sheet = (values: CellValue[]): Worksheet => ({ columns: [{ name: 'X', type: 'numeric', values }] })

/** Run the command in both engines and return where they disagree. */
async function compare(values: CellValue[], test: NormalityTest) {
  const { script, rust } = COMMANDS['stat.basic.normality'].build(sheet(values), { column: 0, test }, REGIONAL)
  expect(rust).toBeDefined()
  const python = (await runScript(pyodide, script)).value
  return { python, found: differences(python, runRust(rust!).value) }
}

describe('Normality test: Rust against Python', () => {
  it.each(Object.entries(references.cases))('agrees on the reference dataset %s', async (_, ref) => {
    for (const test of NORMALITY_TESTS) {
      const { found } = await compare(ref.values, test)
      expect(found, test).toEqual([])
    }
  })

  it('agrees on 100 seeded random columns, by each test', async () => {
    const random = createRandom(20261208)
    for (let k = 0; k < 100; k++) {
      const values = randomValues(random)
      for (const test of NORMALITY_TESTS) {
        const { found } = await compare(values, test)
        expect(found, `case ${k}, ${test}`).toEqual([])
      }
    }
  }, 120_000)

  it('agrees on samples from a normal, near every p-value bound', async () => {
    // Normal samples give p-values across the interpolated range, not only the bounds.
    const random = createRandom(7)
    const normal = () => Math.sqrt(-2 * Math.log(1 - random.next())) * Math.cos(2 * Math.PI * random.next())
    for (const n of [3, 4, 6, 10, 25, 49, 50, 51, 200, 1000]) {
      for (let k = 0; k < 5; k++) {
        const values = Array.from({ length: n }, () => 10 + 0.1 * normal())
        for (const test of NORMALITY_TESTS) {
          const { found } = await compare(values, test)
          expect(found, `n ${n}, ${test}`).toEqual([])
        }
      }
    }
  }, 120_000)

  it('agrees on no values, too few, ties and values all the same', async () => {
    const columns: CellValue[][] = [[], [null], [1, 2], [4, 4, 4, 4], [1, 1, 2, 2, 2, 3], [0, 0, 0, 1e-300], [-1e6, 1, 2, 3, 1e6]]
    for (const values of columns) {
      for (const test of NORMALITY_TESTS) {
        const { found } = await compare(values, test)
        expect(found, `${JSON.stringify(values)}, ${test}`).toEqual([])
      }
    }
  })
})
