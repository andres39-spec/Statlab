import type { EngineMessage, EngineRequest, PythonOutcome, RustCall } from './protocol'

/** The part of a Worker the engine uses, so tests can stand in for it. */
export interface WorkerLike {
  postMessage(message: EngineRequest): void
  terminate(): void
  onmessage: ((event: MessageEvent<EngineMessage>) => void) | null
  onerror: ((event: ErrorEvent) => void) | null
}

/**
 * Why a run did not give a result: the engine could not start, or the command reported an error.
 * `python` is the name projects have stored for the second since v1, whose engine was Python.
 */
export class EngineError extends Error {
  readonly reason: 'start' | 'python'
  constructor(reason: 'start' | 'python', message: string) {
    super(message)
    this.reason = reason
  }
}

export interface Engine {
  /** Run a command in the Rust engine, which loads on first use. */
  runRust(call: RustCall): Promise<PythonOutcome>
}

/** The Rust engine, in a worker that `makeWorker` creates when it is first needed. */
export function createEngine(makeWorker: () => WorkerLike): Engine {
  let worker: WorkerLike | null = null
  let nextId = 1
  const pending = new Map<number, { request: EngineRequest; resolve: (outcome: PythonOutcome) => void; reject: (error: EngineError) => void }>()

  /** The worker crashed: every waiting run fails, since one of them may be the cause, and the next one starts a new worker. */
  const fail = (message: string) => {
    worker?.terminate()
    worker = null
    for (const { reject } of pending.values()) reject(new EngineError('start', message))
    pending.clear()
  }

  /** The Rust engine stopped: a new worker takes over what the old one had not answered. */
  const restart = () => {
    worker?.terminate()
    worker = null
    if (pending.size === 0) return
    const fresh = ensureWorker()
    for (const { request } of pending.values()) fresh.postMessage(request)
  }

  const ensureWorker = (): WorkerLike => {
    if (worker) return worker
    const created = makeWorker()
    created.onmessage = ({ data: message }) => {
      // A replaced worker may still have answers on their way: its runs went to the new one.
      if (worker !== created) return
      const waiting = pending.get(message.id)
      pending.delete(message.id)
      if (message.type === 'done') waiting?.resolve(message.outcome)
      else {
        waiting?.reject(new EngineError(message.start ? 'start' : 'python', message.message))
        if (message.restart) restart()
      }
    }
    created.onerror = (event) => {
      event.preventDefault?.()
      if (worker !== created) return
      fail(event.message || 'The engine stopped.')
    }
    worker = created
    return created
  }

  return {
    runRust(call) {
      const request: EngineRequest = { type: 'rust', id: nextId++, call }
      const target = ensureWorker()
      return new Promise((resolve, reject) => {
        pending.set(request.id, { request, resolve, reject })
        target.postMessage(request)
      })
    },
  }
}

/** The app's engine. Its worker, and the engine in it, load when first needed. */
export const appEngine = createEngine(
  () => new Worker(new URL('./engine.worker.ts', import.meta.url), { type: 'module', name: 'StatLab engine' }) as WorkerLike,
)
