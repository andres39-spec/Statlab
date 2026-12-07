// The engine's worker, so long analyses never freeze the page: the Rust engine compiled to
// WebAssembly (crates/statlab-web, built into ./rust/ by `cargo xtask wasm`), loaded when a request
// first needs it.
import type { EngineMessage, EngineRequest } from './protocol'
import { rustOutcome } from './rustRun'

const scope = self as unknown as {
  postMessage: (message: EngineMessage) => void
  onmessage: ((event: MessageEvent<EngineRequest>) => void) | null
}
const post = (message: EngineMessage) => scope.postMessage(message)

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

/** Requests run one at a time, in order. */
let queue = Promise.resolve()

scope.onmessage = ({ data: request }) => {
  queue = queue.then(async () => {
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
}
