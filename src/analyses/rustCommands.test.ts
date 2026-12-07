import { describe, expect, it } from 'vitest'
import { analysisRun } from './commands'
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

  it('keeps every other command in Python', () => {
    // The distribution plot stays in Python until the end of R4.
    const id: AnalysisId = 'graph.distribution'
    expect(RUST_COMMANDS.has(id)).toBe(false)
    expect(analysisRun(id, worksheet, { distributions: [{ id: 'normal', values: [0, 1] }], shade: null }, regional).rust).toBeUndefined()
  })
})
