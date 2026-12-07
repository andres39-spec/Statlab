// @vitest-environment node
//
// Runs recipe steps with the Node engine, as the command line and the examples do, and checks the
// numbers against NIST's certified values for the Michelson speed-of-light data (StRD, univariate).
import { readFileSync } from 'node:fs'
import { beforeAll, describe, expect, it } from 'vitest'
import { DEFAULT_REGIONAL } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import config from '../engine/pyodide.json'
import { checkStep } from '../recipes/recipe'
import { runSteps } from '../recipes/runSteps'
import { startEngine, type NodeEngine } from './engine'

const prepared = decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname)
let engine: NodeEngine
beforeAll(async () => {
  engine = await startEngine(prepared)
}, 120_000)

const michelso = readFileSync(new URL('../analyses/references/nist/Michelso.dat', import.meta.url), 'utf8')
  .split(/\r?\n/)
  .slice(60, 160)
  .map(Number)

describe('recipe steps in the Node engine', () => {
  it('give the same results as the app, to NIST’s certified digits', async () => {
    const worksheet: Worksheet = { columns: [{ name: 'Speed', type: 'numeric', values: michelso }] }
    const steps = [
      checkStep({ command: 'stat.basic.descriptive', settings: { columns: ['Speed'] } }, worksheet),
      checkStep({ command: 'stat.control-charts.individuals.i-mr', settings: { columns: ['Speed'] } }, worksheet),
    ]
    const entries = (await runSteps(steps, { worksheet, regional: DEFAULT_REGIONAL, runScript: engine.run, now: () => new Date() })).flatMap((entry) => (entry.kind === 'analysis' ? [entry] : []))
    expect(entries.map((entry) => entry.status.state)).toEqual(['done', 'done'])
    const status = entries[0].status
    if (status.state !== 'done' || status.result.kind !== 'descriptive') throw new Error('expected descriptive statistics')
    const { stats } = status.result.rows[0]
    expect(stats.N).toBe(100)
    // Certified: mean 299.852400000000, standard deviation 0.0790105478190518.
    expect(stats.Mean).toBeCloseTo(299.8524, 10)
    expect(stats.StDev).toBeCloseTo(0.0790105478190518, 13)
  }, 120_000)
})
