// The engines' worker, so long analyses never freeze the page: Python (Pyodide) for the commands
// not yet in Rust, and the Rust engine compiled to WebAssembly (crates/statlab-web, built into
// ./rust/ by `cargo xtask wasm`) for those that are. Each loads only when a request first needs it.
// Pyodide and its packages are served by StatLab itself, from /pyodide/<version>/
// (see scripts/pyodide/prepare.mjs), so no code is fetched from another site.
import type { PyodideAPI } from 'pyodide'
import config from './pyodide.json'
import type { EngineMessage, EngineRequest } from './protocol'
import { pythonErrorMessage, runScript } from './run'
import { rustOutcome } from './rustRun'

const scope = self as unknown as {
  postMessage: (message: EngineMessage) => void
  onmessage: ((event: MessageEvent<EngineRequest>) => void) | null
}
const post = (message: EngineMessage) => scope.postMessage(message)

const indexURL = new URL(`/pyodide/${config.version}/`, self.location.origin).href
let pyodide: Promise<PyodideAPI> | null = null

function start(): Promise<PyodideAPI> {
  pyodide ??= (async () => {
    const module = (await import(/* @vite-ignore */ `${indexURL}pyodide.mjs`)) as typeof import('pyodide')
    return module.loadPyodide({ indexURL })
  })()
  return pyodide
}

type RustEngine = typeof import('./rust/statlab_engine')
let rust: Promise<RustEngine> | null = null

/** The Rust engine, loaded on first use: its glue, then its WebAssembly. */
function startRust(): Promise<RustEngine> {
  rust ??= (async () => {
    const [engine, { default: wasmUrl }] = await Promise.all([import('./rust/statlab_engine'), import('./rust/statlab_engine_bg.wasm?url')])
    await engine.default({ module_or_path: wasmUrl })
    return engine
  })().catch((error: unknown) => {
    rust = null // Try again next time.
    throw error
  })
  return rust
}

const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error))

/** Rust requests, in order, apart from Python's: a Rust run never waits for Pyodide to load. */
let rustQueue = Promise.resolve()
/** Python requests run one at a time, in order. */
let queue = Promise.resolve()

scope.onmessage = ({ data: request }) => {
  if (request.type === 'rust') {
    rustQueue = rustQueue.then(async () => {
      let engine: RustEngine
      try {
        engine = await startRust()
      } catch (error) {
        post({ type: 'error', id: request.id, message: messageOf(error), start: true })
        return
      }
      try {
        post({ type: 'done', id: request.id, outcome: rustOutcome(engine.run, request.call) })
      } catch (error) {
        // A trap leaves the WebAssembly's memory in an unknown state: this worker must go.
        const restart = error instanceof WebAssembly.RuntimeError
        post({ type: 'error', id: request.id, message: messageOf(error), ...(restart ? { restart: true as const } : {}) })
      }
    })
    return
  }
  queue = queue.then(async () => {
    let engine: PyodideAPI
    try {
      engine = await start()
    } catch (error) {
      post({ type: 'failed', message: messageOf(error) })
      return
    }
    if (request.type === 'start') {
      post({ type: 'ready' })
      return
    }
    try {
      post({ type: 'done', id: request.id, outcome: await runScript(engine, request.script) })
    } catch (error) {
      post({ type: 'error', id: request.id, message: pythonErrorMessage(error) })
    }
  })
}
