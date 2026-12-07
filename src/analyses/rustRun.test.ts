import { describe, expect, it } from 'vitest'
import { analysisRun } from './commands'

const worksheet = { columns: [{ name: 'Defect', type: 'text' as const, values: ['A', 'B', 'A'] }] }
const regional = { decimal: '.', dateOrder: 'mdy' } as const

describe('the runs of the analyses', () => {
  it('gives the Rust engine its input, with the Python kept for Show code', () => {
    const run = analysisRun('stat.quality.pareto', worksheet, { defects: 0, frequencies: -1, by: -1, combine: null }, regional)
    expect(run.rust).toEqual({ command: 'stat.quality.pareto', input: { defects: ['A', 'B', 'A'], frequencies: null, groups: null, combine: null } })
    expect(run.script.code).toContain('defects = [\n    "A", "B", "A",\n]')
  })

  it('gives a command without columns its Rust input', () => {
    const run = analysisRun('graph.distribution', worksheet, { distributions: [{ id: 'normal', values: [0, 1] }], shade: null }, regional)
    expect(run.rust).toEqual({ command: 'graph.distribution', input: { distributions: [{ name: 'normal', parameters: [0, 1] }], shade: null } })
  })
})
