// The Python engine in Node, for the tests and the examples built with the site: the same Pyodide
// and packages v1 ran (src/engine/pyodide.json), and the same runScript. Pyodide's core comes with
// its npm package; NumPy and SciPy are in the folder `npm run engine` prepares, checked against the
// SHA-256 in Pyodide's lock file. Since R7 the command line is Rust and downloads nothing.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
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
