// @vitest-environment node
//
// Runs StatLab's graphical summary in Pyodide (NumPy and SciPy, as in the browser) against
// reference values from scripts/references/normality.py, computed with mpmath from the definitions.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { graphicalSummaryScript, readGraphicalSummary, type SummaryRow } from './graphicalSummary'
import references from './references/normality.json'

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
  await pyodide.loadPackage(['numpy', 'scipy'], { messageCallback: () => {} })
  // The first import of SciPy takes several seconds on a CI runner; do it here, not in the first test.
  await pyodide.runPythonAsync('import numpy\nfrom scipy import stats')
}, 120_000)

async function summarize(columns: (number | null)[][], confidence = 0.95): Promise<SummaryRow[]> {
  const worksheet: Worksheet = { columns: columns.map((values, i) => ({ name: `X${i + 1}`, type: 'numeric', values })) }
  const { script, meta } = graphicalSummaryScript(
    worksheet,
    columns.map((_, i) => i),
    confidence,
  )
  const { value } = await runScript(pyodide, script)
  const result = readGraphicalSummary(value, meta)
  if (!result) throw new Error(`Unexpected result: ${JSON.stringify(value).slice(0, 300)}`)
  return result.rows
}

const relative = (actual: number | null, expected: number) => Math.abs((actual ?? NaN) - expected) / Math.max(1e-300, Math.abs(expected))

type Case = (typeof references.cases)[keyof typeof references.cases]
const cases = Object.entries(references.cases) as [string, Case][]

describe('graphical summary against reference values', () => {
  it.each(cases)('%s', async (_, ref) => {
    const [row] = await summarize([ref.values])
    const s = row.stats
    expect(s.N).toBe(ref.n)
    expect(relative(s.Mean, ref.mean)).toBeLessThan(1e-12)
    expect(relative(s.StDev, ref.stdev)).toBeLessThan(1e-11)
    expect(relative(s.Variance, ref.variance)).toBeLessThan(1e-11)
    expect(relative(s.Skewness, ref.skewness)).toBeLessThan(1e-9)
    expect(relative(s.Kurtosis, ref.kurtosis)).toBeLessThan(1e-9)
    expect([s.Q1, s.Median, s.Q3]).toEqual(ref.quartiles)
    expect(relative(s.A2, ref.ad.a2)).toBeLessThan(1e-9)
    if (ref.ad.p < 0.005) expect(row.p).toEqual({ value: 0.005, bound: '<' })
    else expect(relative(row.p!.value, ref.ad.p)).toBeLessThan(1e-9)
    expect(relative(s['Mean lower'], ref.ciMean[0])).toBeLessThan(1e-11)
    expect(relative(s['Mean upper'], ref.ciMean[1])).toBeLessThan(1e-11)
    expect(relative(s['StDev lower'], ref.ciStdev[0])).toBeLessThan(1e-10)
    expect(relative(s['StDev upper'], ref.ciStdev[1])).toBeLessThan(1e-10)
    if (ref.ciMedian === null) expect([s['Median lower'], s['Median upper']]).toEqual([null, null])
    else {
      expect(relative(s['Median lower'], ref.ciMedian[0])).toBeLessThan(1e-11)
      expect(relative(s['Median upper'], ref.ciMedian[1])).toBeLessThan(1e-11)
    }
    // Every value is in exactly one bar.
    expect(row.bins.counts.reduce((a, b) => a + b, 0)).toBe(ref.n)
  })

  it('interpolates the median interval as Hettmansperger and Sheather do, worked by hand', async () => {
    // n = 20 at 95%: d = 6 (coverage 0.95861), d + 1 = 7 (0.88468), so I = 0.11647 and λ = 0.23523.
    const values = Array.from({ length: 20 }, (_, i) => i + 1)
    const [row] = await summarize([values])
    const coverage = (d: number) => 1 - (2 * [...Array(d).keys()].reduce((sum, j) => sum + choose(20, j), 0)) / 2 ** 20
    const share = (coverage(6) - 0.95) / (coverage(6) - coverage(7))
    const lambda = (14 * share) / (6 + 8 * share)
    expect(row.stats['Median lower']).toBeCloseTo(6 + lambda, 12)
    expect(row.stats['Median upper']).toBeCloseTo(15 - lambda, 12)
    expect(lambda).toBeCloseTo(0.23523, 5)
  })

  it('widens the intervals with the confidence level', async () => {
    const values = references.cases.shaft.values
    const [ninety] = await summarize([values], 0.9)
    const [ninetyNine] = await summarize([values], 0.99)
    expect(ninetyNine.stats['Mean upper']! - ninetyNine.stats['Mean lower']!).toBeGreaterThan(ninety.stats['Mean upper']! - ninety.stats['Mean lower']!)
  })

  it('handles empty, single and constant columns', async () => {
    const [empty, one, same] = await summarize([[null, null], [5], [3, 3, 3, 3]])
    expect(empty.stats.N).toBe(0)
    expect(empty.stats['N*']).toBe(2)
    expect(empty.bins).toEqual({ edges: [], counts: [] })
    expect(one.stats.Mean).toBe(5)
    expect(one.stats.StDev).toBeNull()
    expect(one.bins.counts).toEqual([1])
    expect(same.stats.StDev).toBe(0)
    expect(same.stats.A2).toBeNull()
    expect(same.p).toBeNull()
    expect(same.stats['Whisker low']).toBe(3)
  })
})

describe('histogram bars', () => {
  it('centres bars on round numbers, never narrower than the data’s resolution', async () => {
    // Whole numbers 1 to 6, many of each: one bar per number, not empty bars between them.
    const dice = Array.from({ length: 60 }, (_, i) => (i % 6) + 1)
    const [row] = await summarize([dice])
    expect(row.bins.edges).toEqual([0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5])
    expect(row.bins.counts).toEqual([10, 10, 10, 10, 10, 10])
  })

  it('puts a value on the edge between two bars in the right one, and the top value in the last bar', async () => {
    // 100 values from 0 to 9.9: width 1, bars centred on 0, 1, …, 10; 0.5 sits on an edge.
    const values = [...Array.from({ length: 98 }, (_, i) => Math.round(i * 0.1 * 10) / 10), 0.5, 9.9]
    const [row] = await summarize([values])
    const { edges, counts } = row.bins
    expect(edges[0]).toBe(-0.5)
    expect(edges[1]).toBe(0.5)
    // 0.0–0.4 in the first bar; both 0.5s go right.
    expect(counts[0]).toBe(5)
    expect(counts.reduce((a, b) => a + b, 0)).toBe(100)
    expect(edges.at(-1)).toBeGreaterThanOrEqual(9.9)
  })

  it('marks outliers beyond 1.5 IQR and stops the whiskers at the last values inside', async () => {
    const [row] = await summarize([[10, 11, 12, 12, 13, 13, 13, 14, 14, 15, 30]])
    expect(row.outliers).toEqual([30])
    expect(row.stats['Whisker high']).toBe(15)
    expect(row.stats['Whisker low']).toBe(10)
  })
})

function choose(n: number, k: number): number {
  let result = 1
  for (let i = 1; i <= k; i++) result = (result * (n - k + i)) / i
  return result
}
