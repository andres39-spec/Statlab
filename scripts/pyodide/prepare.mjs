// Puts the Python engine in node_modules/.statlab/pyodide/<version>/: Pyodide's core from the npm
// package, and the Python packages StatLab uses (src/engine/pyodide.json) from Pyodide's own release
// on jsDelivr. The app runs on the Rust engine and does not ship them; the reference and
// differential tests, the examples the build writes and the command line's smoke test use them, laid
// out as the command line's cache (STATLAB_CACHE=node_modules/.statlab).
//
//   node scripts/pyodide/prepare.mjs
//
// npm run dev, build and test run it first. Downloads are checked against the SHA-256 in Pyodide's
// lock file and kept in node_modules/.cache, so later runs work offline and take no time.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

// Node's fetch ignores HTTPS_PROXY unless NODE_USE_ENV_PROXY is set (Node 22.21 and later).
if ((process.env.HTTPS_PROXY || process.env.https_proxy) && !process.env.NODE_USE_ENV_PROXY) {
  const run = spawnSync(process.execPath, ['--disable-warning=UNDICI-EHPA', ...process.argv.slice(1)], {
    stdio: 'inherit',
    env: { ...process.env, NODE_USE_ENV_PROXY: '1' },
  })
  process.exit(run.status ?? 1)
}

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
const config = JSON.parse(readFileSync(join(root, 'src/engine/pyodide.json'), 'utf8'))
const source = join(root, 'node_modules/pyodide')
const installed = JSON.parse(readFileSync(join(source, 'package.json'), 'utf8')).version
if (installed !== config.version) {
  throw new Error(`src/engine/pyodide.json asks for Pyodide ${config.version}, but ${installed} is installed. Keep the two in step.`)
}

const outDir = join(root, 'node_modules/.statlab/pyodide')
const out = join(outDir, config.version)
const cache = join(root, 'node_modules/.cache/statlab-pyodide', config.version)
const CORE = ['pyodide.mjs', 'pyodide.asm.mjs', 'pyodide.asm.wasm', 'python_stdlib.zip', 'pyodide-lock.json']
const lock = JSON.parse(readFileSync(join(source, 'pyodide-lock.json'), 'utf8'))

/** The packages asked for and everything they depend on, from the lock file. */
function withDependencies(names) {
  const found = new Map()
  const visit = (name) => {
    const key = name.toLowerCase()
    if (found.has(key)) return
    const entry = lock.packages[key]
    if (!entry) throw new Error(`Pyodide ${config.version} has no package named ${name}.`)
    found.set(key, entry)
    entry.depends.forEach(visit)
  }
  names.forEach(visit)
  return [...found.values()]
}

const sha256 = (path) => createHash('sha256').update(readFileSync(path)).digest('hex')

async function download(entry) {
  const cached = join(cache, entry.file_name)
  if (existsSync(cached) && sha256(cached) === entry.sha256) return cached
  const url = `https://cdn.jsdelivr.net/pyodide/v${config.version}/full/${entry.file_name}`
  const response = await fetch(url)
  if (!response.ok) throw new Error(`Could not download ${url}: ${response.status} ${response.statusText}`)
  const data = Buffer.from(await response.arrayBuffer())
  const digest = createHash('sha256').update(data).digest('hex')
  if (digest !== entry.sha256) throw new Error(`${entry.file_name} does not match Pyodide's lock file (SHA-256 ${digest}).`)
  mkdirSync(cache, { recursive: true })
  writeFileSync(cached, data)
  console.log(`Downloaded ${entry.file_name} (${(data.length / 1e6).toFixed(1)} MB)`)
  return cached
}

// Other versions left from earlier builds would only take space (and be precached).
if (existsSync(outDir)) {
  for (const name of readdirSync(outDir)) if (name !== config.version) rmSync(join(outDir, name), { recursive: true })
}
mkdirSync(out, { recursive: true })

const wanted = new Set(CORE)
for (const name of CORE) {
  const target = join(out, name)
  if (!existsSync(target) || sha256(target) !== sha256(join(source, name))) copyFileSync(join(source, name), target)
}
for (const entry of withDependencies(config.packages)) {
  wanted.add(entry.file_name)
  const target = join(out, entry.file_name)
  if (existsSync(target) && sha256(target) === entry.sha256) continue
  copyFileSync(await download(entry), target)
}
for (const name of readdirSync(out)) if (!wanted.has(name)) rmSync(join(out, name))
