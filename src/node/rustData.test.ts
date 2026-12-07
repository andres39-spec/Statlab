// @vitest-environment node
import { readdirSync, readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { dataCommands, runData } from './rustData'

const source = new URL('../', import.meta.url)
const differentialTests = readdirSync(source, { recursive: true, encoding: 'utf8' })
  .filter((name) => name.endsWith('.differential.test.ts'))
  .map((name) => readFileSync(new URL(name, source), 'utf8'))

describe("the worksheet's Rust in Node", () => {
  it.each(dataCommands())('has differential tests against v1 for %s, every command it runs', (id) => {
    expect(differentialTests.some((text) => text.includes(`'${id}'`))).toBe(true)
  })

  it('gives back plain data, and says why a command fails', () => {
    expect(runData('format.label', { index: 1, column: { name: 'Line', type: 'text', values: ['A'] } })).toBe('C2-T')
    expect(() => runData('worksheet.nothing', {})).toThrow('Unknown command: worksheet.nothing')
  })
})
