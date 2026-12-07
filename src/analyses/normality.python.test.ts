// @vitest-environment node
//
// Runs StatLab's normality tests in Pyodide, the Python the browser runs, against reference values
// from scripts/references/normality.py (mpmath, checked against SciPy and statsmodels) and against
// simulated critical values, so a p-value of 0.05 means a 5% chance under normality.
import { loadPyodide, type PyodideAPI } from 'pyodide'
import { beforeAll, describe, expect, it } from 'vitest'
import type { Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { runScript } from '../engine/run'
import { normalityScript, readNormality, type NormalityResult, type NormalityTest } from './normality'
import references from './references/normality.json'

let pyodide: PyodideAPI
beforeAll(async () => {
  pyodide = await loadPyodide({ indexURL: decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname) })
}, 120_000)

const sheet = (values: (number | null)[]): Worksheet => ({ columns: [{ name: 'X', type: 'numeric', values }] })

async function test(values: (number | null)[], kind: NormalityTest): Promise<NormalityResult> {
  const { script, meta } = normalityScript(sheet(values), 0, kind)
  const { value } = await runScript(pyodide, script)
  const result = readNormality(value, meta)
  if (!result) throw new Error(`Unexpected result: ${JSON.stringify(value).slice(0, 300)}`)
  return result
}

/** Run the script's own p-value functions on given statistics, without data. */
async function pValues(call: string): Promise<[number, string | null][]> {
  const { script } = normalityScript(sheet([1, 2, 3]), 0, 'ad')
  const { value } = await runScript(pyodide, { ...script, code: `${script.code}\nresult = ${call}\n` })
  return value as [number, string | null][]
}

const relative = (actual: number, expected: number) => Math.abs(actual - expected) / Math.max(1e-300, Math.abs(expected))

type Case = (typeof references.cases)[keyof typeof references.cases]
const cases = Object.entries(references.cases) as [string, Case][]

describe('normality tests against reference values', () => {
  it.each(cases)('%s: Anderson-Darling A² and its p-value', async (_, ref) => {
    const result = await test(ref.values, 'ad')
    expect(result.n).toBe(ref.n)
    expect(relative(result.mean!, ref.mean)).toBeLessThan(1e-12)
    expect(relative(result.stdev!, ref.stdev)).toBeLessThan(1e-11)
    expect(relative(result.statistic!, ref.ad.a2)).toBeLessThan(1e-9)
    if (ref.ad.p < 0.005) expect(result.p).toEqual({ value: 0.005, bound: '<' })
    else expect(relative(result.p!.value, ref.ad.p)).toBeLessThan(1e-9)
  })

  it.each(cases)('%s: Ryan-Joiner R', async (_, ref) => {
    const result = await test(ref.values, 'rj')
    expect(relative(result.statistic!, ref.rj.r)).toBeLessThan(1e-10)
  })

  it.each(cases)('%s: Kolmogorov-Smirnov D', async (_, ref) => {
    const result = await test(ref.values, 'ks')
    expect(relative(result.statistic!, ref.ks.d)).toBeLessThan(1e-10)
  })

  it('plots each value at its median rank, in order', async () => {
    const result = await test([3, 1, null, 2], 'ad')
    expect(result.sorted).toEqual([1, 2, 3])
    expect(result.missing).toBe(1)
    result.percent.forEach((p, i) => expect(p).toBeCloseTo((100 * (i + 1 - 0.3)) / 3.4, 12))
  })

  it('gives no statistic for fewer than three values or values all the same', async () => {
    for (const kind of ['ad', 'rj', 'ks'] as const) {
      expect((await test([1, 2], kind)).statistic).toBeNull()
      const same = await test([4, 4, 4, 4], kind)
      expect(same.statistic).toBeNull()
      expect(same.p).toBeNull()
      expect(same.stdev).toBe(0)
    }
  })
})

/**
 * At a critical value simulated for level α (200,000 normal samples; 40,000 for n = 500), a test's
 * p-value should be close to α. The approximations are good to a few percent of α; beyond their
 * range the script reports a bound on the right side instead.
 */
describe('p-values match simulated critical values', () => {
  const sims = Object.entries(references.simulated).map(([n, sim]) => ({ n: Number(n), ...sim }))
  const levels = [0.1, 0.05, 0.01]
  const near = ([p, bound]: [number, string | null], alpha: number, tolerance: number) => {
    if (bound) expect(p).toBeCloseTo(alpha, 10)
    else expect(Math.abs(p - alpha) / alpha).toBeLessThan(tolerance)
  }

  it('Anderson-Darling', async () => {
    for (const sim of sims) {
      const ps = await pValues(`[anderson_darling_p(a, ${sim.n}) for a in ${JSON.stringify(sim.a2)}]`)
      ps.forEach((p, i) => near(p, levels[i], 0.12))
    }
  })

  it('Anderson-Darling stays below 0.005 for every large A², where the fitted curve would turn up again', async () => {
    // exp(1.2937 − 5.709a + 0.0186a²) is smallest at a ≈ 153 and passes 1 past a ≈ 307.
    const ps = await pValues('[anderson_darling_p(a, 5000) for a in [1.5, 10, 153, 344.1, 391.2, 921, 1e6, float("inf")]]')
    for (const p of ps) expect(p).toEqual([0.005, '<'])
  })

  it('Ryan-Joiner', async () => {
    for (const sim of sims) {
      const ps = await pValues(`[ryan_joiner_p(r, ${sim.n}) for r in ${JSON.stringify(sim.r)}]`)
      ps.forEach((p, i) => near(p, levels[i], 0.1))
    }
  })

  it('Kolmogorov-Smirnov, with Stephens’ table', async () => {
    for (const sim of sims) {
      const ps = await pValues(`[kolmogorov_smirnov_p(d, ${sim.n}) for d in ${JSON.stringify(sim.d)}]`)
      ps.forEach((p, i) => near(p, levels[i], 0.15))
      // The table's 2.5% point is 0.955 (Stephens); the simulation agrees, not with 0.995.
      expect(Math.abs(sim.dStar[3] - 0.955)).toBeLessThan(0.02)
    }
  })
})
