// @vitest-environment node
//
// The graphical summary in Rust against its Python (see "Validation plan" in CLAUDE.md): the same
// run, from the same worksheet, through both engines, on the reference datasets and on seeded
// random ones, at each confidence level, agreeing to 12 significant digits.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import { createRandom } from '../data/random'
import type { CellValue, Column, Worksheet } from '../data/worksheet'
import { agree, differences, shapeAgree, SYMMETRIC, type Difference } from '../engine/differential'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { runRust } from '../node/rustEngine'
import { COMMANDS } from './commands'
import { randomValues } from './descriptive.differential.test'
import references from './references/normality.json'

const REGIONAL = { decimal: '.', dateOrder: 'mdy' } as const

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  await pyodide.runPythonAsync('import numpy\nfrom scipy import stats')
}, 120_000)

const numeric = (name: string, values: CellValue[]): Column => ({ name, type: 'numeric', values })

/**
 * The Anderson-Darling A² of n values, and its p-value, from 1,000 values up agree to 10 significant
 * digits rather than 12. A² = −n − S/n, where S/n is within A² of −n: at n = 3,000, S/n is −3,000.7
 * for an A² of 0.7, so the differences of a few ulps between SciPy's log_ndtr and Rust's (whose erfc
 * is the libm crate's) in each of the n terms of S come out n/A² times larger in
 * A², and the p-value, exp(1.2937 − 5.709 A*² + …), multiplies them by up to 6 again.
 */
function conditioned(found: Difference[], python: unknown): Difference[] {
  return found.filter(({ path, python: p, rust: r }) => {
    const match = path.match(/^result\.(.*)\.stats\.(A2|P)$/)
    const n = match ? ((python as Record<string, { stats: { N: number } }>)[match[1]]?.stats.N ?? 0) : 0
    return !(n >= 1000 && typeof p === 'number' && typeof r === 'number' && agree(p, r, 10))
  })
}

/** Run the command in both engines and return where they disagree. */
async function compare(worksheet: Worksheet, confidence = 0.95) {
  const { script, rust } = COMMANDS['stat.basic.graphical-summary'].build(worksheet, { columns: worksheet.columns.map((_, i) => i), confidence }, REGIONAL)
  expect(rust).toBeDefined()
  const python = (await runScript(pyodide, script)).value
  return { python, found: shapeAgree(conditioned(differences(python, runRust(rust!).value), python)) }
}

describe('Graphical summary: Rust against Python', () => {
  it('agrees on the reference datasets, at 90, 95 and 99%', async () => {
    const columns = Object.entries(references.cases).map(([name, ref]) => numeric(name, ref.values))
    for (const confidence of [0.9, 0.95, 0.99]) {
      const { found } = await compare({ columns }, confidence)
      expect(found, `${confidence}`).toEqual([])
    }
  })

  it('agrees on 100 seeded random worksheets', async () => {
    const random = createRandom(20261209)
    for (let k = 0; k < 100; k++) {
      const count = 1 + Math.floor(random.next() * 3)
      const names = ['Length', 'Width', '', 'Length']
      const columns = Array.from({ length: count }, () => numeric(names[Math.floor(random.next() * names.length)], randomValues(random)))
      const confidence = [0.8, 0.9, 0.95, 0.99, 0.999][Math.floor(random.next() * 5)]
      const { found } = await compare({ columns }, confidence)
      expect(found, `case ${k}`).toEqual([])
    }
  }, 120_000)

  it('agrees on large normal samples, recorded to 0.001', async () => {
    const random = createRandom(11)
    const normal = () => Math.sqrt(-2 * Math.log(1 - random.next())) * Math.cos(2 * Math.PI * random.next())
    for (const n of [500, 1500, 3000, 10000]) {
      const values = Array.from({ length: n }, () => Math.round((25 + 0.02 * normal()) * 1000) / 1000)
      for (const confidence of [0.9, 0.95, 0.99]) {
        const { found } = await compare({ columns: [numeric('Diameter', values), numeric('Deviation', values.map((v) => Math.round((v - 25) * 1000) / 1000))] }, confidence)
        expect(found, `n ${n}, ${confidence}`).toEqual([])
      }
    }
  }, 120_000)

  it('agrees on symmetric data, whose skewness is about 0', async () => {
    const { found } = await compare({ columns: SYMMETRIC.map((values, i) => numeric(`S${i}`, values)) })
    expect(found).toEqual([])
  })

  it('agrees on empty, single, constant and coarsely recorded columns', async () => {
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
    const { found } = await compare({ columns })
    expect(found).toEqual([])
  })
})
