// @vitest-environment node
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import config from '../engine/pyodide.json'
import { defaultPackageDir, downloadPackages, enginePackages, missingPackages, packageUrl } from './engine'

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

  it('download from Pyodide’s release, keeping a file only when its SHA-256 matches', async () => {
    const [entry] = enginePackages()
    const good = readFileSync(join(prepared, entry.file_name))
    const asked: string[] = []
    const dir = tempDir()
    const serve = (body: Uint8Array) => (async (url: string | URL | Request) => {
      asked.push(String(url))
      return new Response(new Uint8Array(body))
    }) as typeof fetch
    await expect(downloadPackages(dir, [entry], { fetch: serve(new Uint8Array([1, 2, 3])) })).rejects.toThrow(/does not match/)
    expect(readdirSync(dir)).toEqual([])
    const files: string[] = []
    await downloadPackages(dir, [entry], { fetch: serve(good), onFile: (e) => files.push(e.file_name) })
    expect(asked).toEqual([packageUrl(entry), packageUrl(entry)])
    expect(asked[0]).toBe(`https://cdn.jsdelivr.net/pyodide/v${config.version}/full/${entry.file_name}`)
    expect(files).toEqual([entry.file_name])
    expect(missingPackages(dir).map((e) => e.name)).not.toContain(entry.name)
  })

  it('say why a download failed', async () => {
    const fail = (async () => new Response('', { status: 503, statusText: 'Service Unavailable' })) as typeof fetch
    await expect(downloadPackages(tempDir(), enginePackages().slice(0, 1), { fetch: fail })).rejects.toThrow(/503 Service Unavailable/)
  })

  it('are kept in the system’s cache folder unless STATLAB_CACHE says where', () => {
    const v = config.version
    expect(defaultPackageDir({ STATLAB_CACHE: '/data/statlab' }, 'linux', '/home/ana')).toBe(`/data/statlab/pyodide/${v}`)
    expect(defaultPackageDir({}, 'linux', '/home/ana')).toBe(`/home/ana/.cache/statlab/pyodide/${v}`)
    expect(defaultPackageDir({ XDG_CACHE_HOME: '/tmp/c' }, 'linux', '/home/ana')).toBe(`/tmp/c/statlab/pyodide/${v}`)
    expect(defaultPackageDir({}, 'darwin', '/Users/ana')).toBe(`/Users/ana/Library/Caches/StatLab/pyodide/${v}`)
    expect(defaultPackageDir({ LOCALAPPDATA: 'C:\\Users\\ana\\AppData\\Local' }, 'win32', 'C:\\Users\\ana')).toContain(join('StatLab', 'Cache', 'pyodide', v))
  })
})
