import { describe, expect, it } from 'vitest'
import { analysisRun, COMMANDS } from './commands'
import { RUST_COMMANDS } from './rustCommands'
import type { AnalysisId } from './types'

const worksheet = { columns: [{ name: 'Defect', type: 'text' as const, values: ['A', 'B', 'A'] }] }
const regional = { decimal: '.', dateOrder: 'mdy' } as const

describe('the switch between the engines', () => {
  it('sends a command that moved to Rust to the Rust engine, with its Python kept for Show code', () => {
    const run = analysisRun('stat.quality.pareto', worksheet, { defects: 0, frequencies: -1, by: -1, combine: null }, regional)
    expect(run.rust).toEqual({ command: 'stat.quality.pareto', input: { defects: ['A', 'B', 'A'], frequencies: null, groups: null, combine: null } })
    expect(run.script.code).toContain('defects = [\n    "A", "B", "A",\n]')
  })

  it('runs every Stat and Graph command in Rust (M1: the app no longer needs Python)', () => {
    for (const id of Object.keys(COMMANDS) as AnalysisId[]) expect(RUST_COMMANDS.has(id), id).toBe(true)
    const run = analysisRun('graph.distribution', worksheet, { distributions: [{ id: 'normal', values: [0, 1] }], shade: null }, regional)
    expect(run.rust).toEqual({ command: 'graph.distribution', input: { distributions: [{ name: 'normal', parameters: [0, 1] }], shade: null } })
  })
})
