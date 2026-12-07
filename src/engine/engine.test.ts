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

const call = (command: string) => ({ command, input: null })

describe('the engine', () => {
  it('starts its worker only when first needed, and matches each answer to its request', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    expect(workers).toHaveLength(0)
    const first = engine.runRust({ command: 'stat.quality.pareto', input: { defects: [] } })
    const second = engine.runRust(call('b'))
    expect(workers).toHaveLength(1)
    expect(workers[0].requests[0]).toEqual({ type: 'rust', id: 1, call: { command: 'stat.quality.pareto', input: { defects: [] } } })
    workers[0].reply({ type: 'done', id: 2, outcome: { value: 2, stdout: '' } })
    workers[0].reply({ type: 'done', id: 1, outcome: { value: { groups: [] }, stdout: '' } })
    await expect(second).resolves.toEqual({ value: 2, stdout: '' })
    await expect(first).resolves.toEqual({ value: { groups: [] }, stdout: '' })
  })

  it('says whether the engine could not load or its command failed', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const first = engine.runRust(call('a'))
    const second = engine.runRust(call('b'))
    workers[0].reply({ type: 'error', id: 1, message: 'Failed to fetch', start: true })
    workers[0].reply({ type: 'error', id: 2, message: 'The Rust engine has no command named b.' })
    await expect(first).rejects.toEqual(new EngineError('start', 'Failed to fetch'))
    await expect(second).rejects.toEqual(new EngineError('python', 'The Rust engine has no command named b.'))
    expect(workers).toHaveLength(1)
  })

  it('fails every waiting run when the worker crashes, since one may be the cause, and starts a new worker next time', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const waiting = [engine.runRust(call('a')), engine.runRust(call('b'))]
    workers[0].onerror?.({ message: 'out of memory', preventDefault() {} } as ErrorEvent)
    for (const run of waiting) await expect(run).rejects.toMatchObject({ reason: 'start', message: 'out of memory' })
    expect(workers[0].terminated).toBe(true)
    expect(workers).toHaveLength(1)
    void engine.runRust(call('c'))
    expect(workers).toHaveLength(2)
  })

  it('replaces the worker after a WebAssembly trap, sending it what is still waiting', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const trapped = engine.runRust(call('a'))
    const next = engine.runRust(call('b'))
    workers[0].reply({ type: 'error', id: 1, message: 'unreachable', restart: true })
    await expect(trapped).rejects.toMatchObject({ reason: 'python', message: 'unreachable' })
    expect(workers[0].terminated).toBe(true)
    expect(workers).toHaveLength(2)
    expect(workers[1].requests).toEqual([{ type: 'rust', id: 2, call: call('b') }])
    workers[1].reply({ type: 'done', id: 2, outcome: { value: 2, stdout: '' } })
    await expect(next).resolves.toMatchObject({ value: 2 })
  })

  it('ignores what a replaced worker still sends', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    void engine.runRust(call('a')).catch(() => {})
    const next = engine.runRust(call('b'))
    workers[0].reply({ type: 'error', id: 1, message: 'unreachable', restart: true })
    workers[0].reply({ type: 'done', id: 2, outcome: { value: 'stale', stdout: '' } })
    workers[1].reply({ type: 'done', id: 2, outcome: { value: 'fresh', stdout: '' } })
    await expect(next).resolves.toMatchObject({ value: 'fresh' })
  })
})
