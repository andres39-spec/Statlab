import type { EngineMessage, EngineRequest, PythonOutcome, PythonScript } from './protocol'

/** Not started yet; loading Python (the first analysis waits for this); ready; or could not start. */
export type EngineState = 'off' | 'starting' | 'ready' | 'failed'

/** The part of a Worker the engine uses, so tests can stand in for it. */
export interface WorkerLike {
  postMessage(message: EngineRequest): void
  terminate(): void
  onmessage: ((event: MessageEvent<EngineMessage>) => void) | null
  onerror: ((event: ErrorEvent) => void) | null
}

/** Why a script did not give a result: Python could not start, or the script raised an error. */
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
  /** Be told when the state changes. Returns a function that stops it. */
  subscribe(listener: () => void): () => void
}

/** The Python engine, in a worker that `makeWorker` creates when it is first needed. */
export function createEngine(makeWorker: () => WorkerLike): Engine {
  let state: EngineState = 'off'
  let worker: WorkerLike | null = null
  let nextId = 1
  const pending = new Map<number, { resolve: (outcome: PythonOutcome) => void; reject: (error: EngineError) => void }>()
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
          setState('ready')
          const request = pending.get(message.id)
          pending.delete(message.id)
          if (message.type === 'done') request?.resolve(message.outcome)
          else request?.reject(new EngineError('python', message.message))
        }
      }
    }
    created.onerror = (event) => {
      event.preventDefault?.()
      fail(event.message || 'The Python engine stopped.')
    }
    worker = created
    setState('starting')
    return created
  }

  return {
    get state() {
      return state
    },
    start() {
      if (state === 'off' || state === 'failed') ensureWorker().postMessage({ type: 'start' })
    },
    run(script) {
      const target = ensureWorker()
      const id = nextId++
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject })
        target.postMessage({ type: 'run', id, script })
      })
    },
    subscribe(listener) {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
  }
}

/** The app's Python engine. Its worker, and Python with it, load when first needed. */
export const pythonEngine = createEngine(
  () => new Worker(new URL('./engine.worker.ts', import.meta.url), { type: 'module', name: 'Python engine' }) as WorkerLike,
)
