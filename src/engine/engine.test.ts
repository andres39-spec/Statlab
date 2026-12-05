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

describe('the engines', () => {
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

  it('fails waiting Rust runs too when the worker crashes, since one may be the cause', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const run = engine.runRust({ command: 'a', input: null })
    workers[0].onerror?.({ message: 'out of memory', preventDefault() {} } as ErrorEvent)
    await expect(run).rejects.toMatchObject({ reason: 'start', message: 'out of memory' })
    expect(workers).toHaveLength(1)
  })

  it('runs Rust commands without starting Python or changing its state', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const run = engine.runRust({ command: 'stat.quality.pareto', input: { defects: [] } })
    expect(workers[0].requests).toEqual([{ type: 'rust', id: 1, call: { command: 'stat.quality.pareto', input: { defects: [] } } }])
    expect(engine.state).toBe('off')
    workers[0].reply({ type: 'done', id: 1, outcome: { value: { groups: [] }, stdout: '' } })
    await expect(run).resolves.toEqual({ value: { groups: [] }, stdout: '' })
    expect(engine.state).toBe('off')
  })

  it('says whether the Rust engine could not load or its command failed', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const first = engine.runRust({ command: 'a', input: null })
    const second = engine.runRust({ command: 'b', input: null })
    workers[0].reply({ type: 'error', id: 1, message: 'Failed to fetch', start: true })
    workers[0].reply({ type: 'error', id: 2, message: 'The Rust engine has no command named b.' })
    await expect(first).rejects.toEqual(new EngineError('start', 'Failed to fetch'))
    await expect(second).rejects.toEqual(new EngineError('python', 'The Rust engine has no command named b.'))
    expect(workers).toHaveLength(1)
  })

  it('replaces the worker after a WebAssembly trap, sending it what is still waiting', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const trapped = engine.runRust({ command: 'a', input: null })
    const next = engine.runRust({ command: 'b', input: null })
    const python = engine.run(script)
    workers[0].reply({ type: 'error', id: 1, message: 'unreachable', restart: true })
    await expect(trapped).rejects.toMatchObject({ reason: 'python', message: 'unreachable' })
    expect(workers[0].terminated).toBe(true)
    expect(workers).toHaveLength(2)
    expect(workers[1].requests.map((request) => request.type)).toEqual(['rust', 'run'])
    expect(engine.state).toBe('starting')
    workers[1].reply({ type: 'done', id: 2, outcome: { value: 2, stdout: '' } })
    workers[1].reply({ type: 'done', id: 3, outcome: { value: 3, stdout: '' } })
    await expect(next).resolves.toMatchObject({ value: 2 })
    await expect(python).resolves.toMatchObject({ value: 3 })
    expect(engine.state).toBe('ready')
  })

  it('keeps waiting Rust runs when Python cannot start, sending them to the new worker', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    const python = engine.run(script)
    const rust = engine.runRust({ command: 'stat.quality.pareto', input: null })
    workers[0].reply({ type: 'failed', message: 'Failed to fetch' })
    await expect(python).rejects.toMatchObject({ reason: 'start', message: 'Failed to fetch' })
    expect(engine.state).toBe('failed')
    expect(workers).toHaveLength(2)
    expect(workers[1].requests).toEqual([{ type: 'rust', id: 2, call: { command: 'stat.quality.pareto', input: null } }])
    workers[1].reply({ type: 'done', id: 2, outcome: { value: 'chart', stdout: '' } })
    await expect(rust).resolves.toMatchObject({ value: 'chart' })
    expect(engine.state).toBe('failed')
  })

  it('ignores what a replaced worker still sends', async () => {
    const { workers, make } = fakeWorker()
    const engine = createEngine(make)
    void engine.runRust({ command: 'a', input: null }).catch(() => {})
    const next = engine.runRust({ command: 'b', input: null })
    workers[0].reply({ type: 'error', id: 1, message: 'unreachable', restart: true })
    workers[0].reply({ type: 'done', id: 2, outcome: { value: 'stale', stdout: '' } })
    workers[1].reply({ type: 'done', id: 2, outcome: { value: 'fresh', stdout: '' } })
    await expect(next).resolves.toMatchObject({ value: 'fresh' })
  })
})
