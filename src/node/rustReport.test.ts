// @vitest-environment node
import { readdirSync, readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { reportCommands, runReport } from './rustReport'

const source = new URL('../', import.meta.url)
const differentialTests = readdirSync(source, { recursive: true, encoding: 'utf8' })
  .filter((name) => name.endsWith('.differential.test.ts'))
  .map((name) => readFileSync(new URL(name, source), 'utf8'))

describe("the outputs' Rust in Node", () => {
  it.each(reportCommands())('has differential tests against v1 for %s, every command it runs', (id) => {
    expect(differentialTests.some((text) => text.includes(`'${id}'`))).toBe(true)
  })

  it('gives back plain data, and says why a command fails', () => {
    expect(runReport('chart.niceTicks', { lo: 0, hi: 7, count: 5, integer: false })).toEqual({ ticks: [0, 2, 4, 6, 8], step: 2, decimals: 0 })
    expect(() => runReport('chart.nothing', {})).toThrow('Unknown command: chart.nothing')
  })

  it('reads a lone surrogate, half of an emoji cut in two, as the replacement character', () => {
    expect(runReport('report.fileSlug', { texts: ['Shafts \uD83D'] })).toEqual(runReport('report.fileSlug', { texts: ['Shafts \uFFFD'] }))
  })
})
