// @vitest-environment node
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import config from '../engine/pyodide.json'
import { enginePackages, missingPackages } from './engine'

const prepared = decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname)
const temp: string[] = []
afterEach(() => temp.splice(0).forEach((dir) => rmSync(dir, { recursive: true, force: true })))
const tempDir = () => {
  const dir = mkdtempSync(join(tmpdir(), 'statlab-engine-'))
  temp.push(dir)
  return dir
}

describe('the engine packages', () => {
  it('are the configured ones and what they depend on', () => {
    const names = enginePackages().map((entry) => entry.name)
    for (const name of config.packages) expect(names).toContain(name)
  })

  it('are all there in the folder the build prepares, and all missing from an empty one', () => {
    expect(missingPackages(prepared)).toEqual([])
    expect(missingPackages(tempDir()).map((entry) => entry.name).sort()).toEqual(enginePackages().map((entry) => entry.name).sort())
  })
})
