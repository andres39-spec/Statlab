import type { EngineMessage, EngineRequest, PythonOutcome, PythonScript, RustCall } from './protocol'

/** Not started yet; loading Python (the first analysis waits for this); ready; or could not start. */
export type EngineState = 'off' | 'starting' | 'ready' | 'failed'

/** The part of a Worker the engine uses, so tests can stand in for it. */
export interface WorkerLike {
  postMessage(message: EngineRequest): void
  terminate(): void
  onmessage: ((event: MessageEvent<EngineMessage>) => void) | null
  onerror: ((event: ErrorEvent) => void) | null
}

/**
 * Why a script did not give a result: an engine could not start, or the script (or Rust command)
 * reported an error.
 */
export class EngineError extends Error {
  readonly reason: 'start' | 'python'
  constructor(reason: 'start' | 'python', message: string) {
    super(message)
    this.reason = reason
  }
}

export interface Engine {
  readonly state: EngineState
  /** Load Python ahead of the first analysis. */
  start(): void
  /** Run a script; Python starts first if it has not. */
  run(script: PythonScript): Promise<PythonOutcome>
  /** Run a command in the Rust engine, which loads on first use without starting Python. */
  runRust(call: RustCall): Promise<PythonOutcome>
  /** Be told when the state changes. Returns a function that stops it. */
  subscribe(listener: () => void): () => void
}

type RunRequest = Extract<EngineRequest, { id: number }>

/**
 * The engines, in a worker that `makeWorker` creates when it is first needed. The state is
 * Python's: the Rust engine loads in a moment, so its runs leave it as it is.
 */
export function createEngine(makeWorker: () => WorkerLike): Engine {
  let state: EngineState = 'off'
  let worker: WorkerLike | null = null
  let nextId = 1
  const pending = new Map<number, { request: RunRequest; resolve: (outcome: PythonOutcome) => void; reject: (error: EngineError) => void }>()
  const listeners = new Set<() => void>()

  const setState = (next: EngineState) => {
    if (next === state) return
    state = next
    listeners.forEach((listener) => listener())
  }

  /** Python could not start: every waiting script fails, and the next request tries again in a new worker. */
  const fail = (message: string) => {
    worker?.terminate()
    worker = null
    setState('failed')
    for (const { reject } of pending.values()) reject(new EngineError('start', message))
    pending.clear()
  }

  /** The Rust engine stopped: a new worker takes over what the old one had not answered. */
  const restart = () => {
    worker?.terminate()
    worker = null
    setState('off')
    const waiting = [...pending.values()]
    if (waiting.length === 0) return
    const fresh = ensureWorker()
    for (const { request } of waiting) {
      if (request.type === 'run') setState('starting')
      fresh.postMessage(request)
    }
  }

  const ensureWorker = (): WorkerLike => {
    if (worker) return worker
    const created = makeWorker()
    created.onmessage = ({ data: message }) => {
      switch (message.type) {
        case 'ready':
          setState('ready')
          return
        case 'failed':
          fail(message.message)
          return
        case 'done':
        case 'error': {
          const waiting = pending.get(message.id)
          pending.delete(message.id)
          if (waiting?.request.type === 'run') setState('ready')
          if (message.type === 'done') waiting?.resolve(message.outcome)
          else waiting?.reject(new EngineError(message.start ? 'start' : 'python', message.message))
          if (message.type === 'error' && message.restart) restart()
        }
      }
    }
    created.onerror = (event) => {
      event.preventDefault?.()
      fail(event.message || 'The Python engine stopped.')
    }
    worker = created
    return created
  }

  const send = (request: RunRequest): Promise<PythonOutcome> => {
    const target = ensureWorker()
    return new Promise((resolve, reject) => {
      pending.set(request.id, { request, resolve, reject })
      target.postMessage(request)
    })
  }

  return {
    get state() {
      return state
    },
    start() {
      if (state !== 'off' && state !== 'failed') return
      const target = ensureWorker()
      setState('starting')
      target.postMessage({ type: 'start' })
    },
    run(script) {
      const request: RunRequest = { type: 'run', id: nextId++, script }
      const outcome = send(request)
      if (state === 'off' || state === 'failed') setState('starting')
      return outcome
    },
    runRust(call) {
      return send({ type: 'rust', id: nextId++, call })
    },
    subscribe(listener) {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
  }
}

/** The app's engines. Their worker, and each engine in it, load when first needed. */
export const pythonEngine = createEngine(
  () => new Worker(new URL('./engine.worker.ts', import.meta.url), { type: 'module', name: 'StatLab engine' }) as WorkerLike,
)
