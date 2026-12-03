import { describe, expect, it } from 'vitest'
import { createEngine, EngineError, type WorkerLike } from './engine'
import type { EngineMessage, EngineRequest } from './protocol'

/** A stand-in worker that records requests; `reply` answers as the real one would. */
function fakeWorker() {
  const workers: (WorkerLike & { requests: EngineRequest[]; terminated: boolean; reply: (message: EngineMessage) => void })[] = []
  const make = () => {
    const worker = {
      requests: [] as EngineRequest[],
      terminated: false,
      onmessage: null as WorkerLike['onmessage'],
      onerror: null as WorkerLike['onerror'],
      postMessage(request: EngineRequest) {
        this.requests.push(request)
      },
      terminate() {
        this.terminated = true
      },
      reply(message: EngineMessage) {
        this.onmessage?.({ data: message } as MessageEvent<EngineMessage>)
      },
    }
    workers.push(worker)
    return worker
  }
  return { workers, make }
}

const script = { code: 'result = 1', packages: [] }

describe('the Python engine', () => {
  it('starts its worker only when first needed, and says when Python is ready', () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const states: string[] = []
    engine.subscribe(() => states.push(engine.state))
    expect(engine.state).toBe('off')
    expect(workers).toHaveLength(0)

    engine.start()
    expect(workers).toHaveLength(1)
    expect(workers[0].requests).toEqual([{ type: 'start' }])
    workers[0].reply({ type: 'ready' })
    engine.start() // Already running: nothing more to do.
    expect(workers[0].requests).toHaveLength(1)
    expect(states).toEqual(['starting', 'ready'])
  })

  it('runs scripts and matches each answer to its request', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const first = engine.run(script)
    const second = engine.run({ ...script, code: 'result = 2' })
    const [a, b] = workers[0].requests as Extract<EngineRequest, { type: 'run' }>[]
    workers[0].reply({ type: 'done', id: b.id, outcome: { value: 2, stdout: '' } })
    workers[0].reply({ type: 'error', id: a.id, message: 'NameError: name x is not defined' })
    await expect(second).resolves.toEqual({ value: 2, stdout: '' })
    await expect(first).rejects.toEqual(new EngineError('python', 'NameError: name x is not defined'))
    expect(engine.state).toBe('ready')
  })

  it('fails every waiting script when Python cannot start, and tries again in a new worker', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const waiting = [engine.run(script), engine.run(script)]
    workers[0].reply({ type: 'failed', message: 'Failed to fetch' })
    for (const run of waiting) await expect(run).rejects.toMatchObject({ reason: 'start', message: 'Failed to fetch' })
    expect(engine.state).toBe('failed')
    expect(workers[0].terminated).toBe(true)

    void engine.run(script)
    expect(workers).toHaveLength(2)
    expect(engine.state).toBe('starting')
  })

  it('treats a crashed worker like a failed start', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const run = engine.run(script)
    workers[0].onerror?.({ message: 'out of memory', preventDefault() {} } as ErrorEvent)
    await expect(run).rejects.toMatchObject({ reason: 'start', message: 'out of memory' })
  })
})
