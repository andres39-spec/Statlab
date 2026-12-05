// @vitest-environment node
import { readdirSync, readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { RUST_COMMANDS } from '../analyses/rustCommands'
import { runRust, rustCommands } from './rustEngine'

const source = new URL('../', import.meta.url)
const differentialTests = readdirSync(source, { recursive: true, encoding: 'utf8' })
  .filter((name) => name.endsWith('.differential.test.ts'))
  .map((name) => readFileSync(new URL(name, source), 'utf8'))

describe('the Rust engine in Node', () => {
  it.each([...RUST_COMMANDS])('runs %s, which has differential tests against Python', (id) => {
    expect(rustCommands()).toContain(id)
    expect(differentialTests.some((source) => source.includes(`'${id}'`))).toBe(true)
  })

  it.each(rustCommands())('has differential tests for %s, every command it runs, switched or not', (id) => {
    expect(differentialTests.some((source) => source.includes(`'${id}'`))).toBe(true)
  })

  it('gives back plain data, and says why a command fails', () => {
    expect(runRust({ command: 'stat.quality.pareto', input: { defects: [], frequencies: null, groups: null, combine: null } })).toEqual({
      value: { groups: [{ name: null, total: 0, missing: 0, bars: [] }], missing_by: 0 },
      stdout: '',
    })
    expect(() => runRust({ command: 'stat.nothing', input: null })).toThrow('The Rust engine has no command named stat.nothing.')
  })
})
