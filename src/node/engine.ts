// The Python engine in Node, for the command line and the examples built with the site: the same
// Pyodide and packages the browser runs (src/engine/pyodide.json), and the same runScript. Pyodide's
// core comes with its npm package; NumPy and SciPy are downloaded once from Pyodide's own release
// on jsDelivr, checked against the SHA-256 in Pyodide's lock file, and kept in a folder of their own.
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { loadPyodide } from 'pyodide'
import config from '../engine/pyodide.json'
import type { PythonOutcome, PythonScript } from '../engine/protocol'
import { runScript } from '../engine/run'

export const PYODIDE_VERSION = config.version

export interface EnginePackage {
  name: string
  file_name: string
  sha256: string
  depends: string[]
}

interface LockFile {
  packages: Record<string, EnginePackage>
}

const require = createRequire(import.meta.url)

/** Pyodide's lock file, from its npm package. */
function lockFile(): LockFile {
  const installed = (require('pyodide/package.json') as { version: string }).version
  if (installed !== config.version) throw new Error(`StatLab needs Pyodide ${config.version}, but ${installed} is installed.`)
  return JSON.parse(readFileSync(require.resolve('pyodide/pyodide-lock.json'), 'utf8')) as LockFile
}

/** The packages StatLab's analyses load, with everything they depend on. */
export function enginePackages(): EnginePackage[] {
  const lock = lockFile()
  const found = new Map<string, EnginePackage>()
  const visit = (name: string) => {
    const key = name.toLowerCase()
    if (found.has(key)) return
    const entry = lock.packages[key]
    if (!entry) throw new Error(`Pyodide ${config.version} has no package named ${name}.`)
    found.set(key, entry)
    entry.depends.forEach(visit)
  }
  config.packages.forEach(visit)
  return [...found.values()]
}

const sha256 = (data: Uint8Array) => createHash('sha256').update(data).digest('hex')

/** The packages not yet in `dir`, or there but damaged. */
export function missingPackages(dir: string): EnginePackage[] {
  return enginePackages().filter((entry) => {
    const path = join(dir, entry.file_name)
    return !existsSync(path) || sha256(readFileSync(path)) !== entry.sha256
  })
}

export const packageUrl = (entry: EnginePackage) => `https://cdn.jsdelivr.net/pyodide/v${config.version}/full/${entry.file_name}`

/** Download packages into `dir`, refusing any whose SHA-256 differs from Pyodide's lock file. */
export async function downloadPackages(
  dir: string,
  entries: readonly EnginePackage[],
  options: { fetch?: typeof fetch; onFile?: (entry: EnginePackage, bytes: number) => void } = {},
): Promise<void> {
  const get = options.fetch ?? fetch
  mkdirSync(dir, { recursive: true })
  for (const entry of entries) {
    const url = packageUrl(entry)
    const response = await get(url)
    if (!response.ok) throw new Error(`Could not download ${url}: ${response.status} ${response.statusText}`)
    const data = new Uint8Array(await response.arrayBuffer())
    if (sha256(data) !== entry.sha256) throw new Error(`${entry.file_name} does not match Pyodide's lock file, so it was not kept.`)
    // Write beside it, then rename, so an interrupted download never leaves half a file.
    const path = join(dir, entry.file_name)
    writeFileSync(`${path}.part`, data)
    renameSync(`${path}.part`, path)
    options.onFile?.(entry, data.length)
  }
}

/** Where the command line keeps the engine's packages: STATLAB_CACHE, or the system's cache folder. */
export function defaultPackageDir(env: NodeJS.ProcessEnv = process.env, platform: NodeJS.Platform = process.platform, home = homedir()): string {
  const base = env.STATLAB_CACHE
    ? env.STATLAB_CACHE
    : platform === 'win32'
      ? join(env.LOCALAPPDATA || join(home, 'AppData', 'Local'), 'StatLab', 'Cache')
      : platform === 'darwin'
        ? join(home, 'Library', 'Caches', 'StatLab')
        : join(env.XDG_CACHE_HOME || join(home, '.cache'), 'statlab')
  return join(base, 'pyodide', config.version)
}

export interface NodeEngine {
  run: (script: PythonScript) => Promise<PythonOutcome>
}

/** Start Python, with its packages loaded from `packageDir` (which must hold them: see missingPackages). */
export async function startEngine(packageDir: string): Promise<NodeEngine> {
  const pyodide = await loadPyodide({ packageCacheDir: packageDir, stdout: () => {}, stderr: () => {} })
  let queue: Promise<unknown> = Promise.resolve()
  return {
    // One script at a time, in order, as in the browser's worker.
    run: (script) => {
      const next = queue.then(() => runScript(pyodide, script))
      queue = next.catch(() => {})
      return next
    },
  }
}
