// @vitest-environment node
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { registerServiceWorker, type WorkerContainer } from './serviceWorker'

class FakeWorker extends EventTarget {
  state = 'installing'
  messages: unknown[] = []
  postMessage(message: unknown) {
    this.messages.push(message)
  }
  become(state: string) {
    this.state = state
    this.dispatchEvent(new Event('statechange'))
  }
}

class FakeRegistration extends EventTarget {
  installing: FakeWorker | null = null
  waiting: FakeWorker | null = null
  update = vi.fn(() => Promise.resolve())
  install(worker: FakeWorker) {
    this.installing = worker
    this.dispatchEvent(new Event('updatefound'))
  }
}

class FakeContainer extends EventTarget {
  controller: object | null
  registration = new FakeRegistration()
  register = vi.fn(() => Promise.resolve(this.registration))
  constructor(controlled: boolean) {
    super()
    this.controller = controlled ? {} : null
  }
  takeOver() {
    this.controller = {}
    this.dispatchEvent(new Event('controllerchange'))
  }
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0))
const asContainer = (fake: FakeContainer) => fake as unknown as WorkerContainer

describe('registerServiceWorker', () => {
  beforeEach(() => vi.useFakeTimers({ toFake: ['setInterval'] }))
  afterEach(() => vi.useRealTimers())

  it('registers /sw.js', async () => {
    const container = new FakeContainer(false)
    registerServiceWorker(asContainer(container), { reload: vi.fn() })
    await settle()
    expect(container.register).toHaveBeenCalledWith('/sw.js')
  })

  it('does not offer an update or reload on the first visit, when the worker installs and takes over', async () => {
    const container = new FakeContainer(false)
    const reload = vi.fn()
    const update = registerServiceWorker(asContainer(container), { reload })
    await settle()
    const worker = new FakeWorker()
    container.registration.install(worker)
    worker.become('installed')
    container.takeOver()
    expect(update.available).toBe(false)
    expect(reload).not.toHaveBeenCalled()
  })

  it('offers a new version once it has installed, and switches to it on request', async () => {
    const container = new FakeContainer(true)
    const reload = vi.fn()
    const update = registerServiceWorker(asContainer(container), { reload })
    const listener = vi.fn()
    update.subscribe(listener)
    await settle()

    const worker = new FakeWorker()
    container.registration.install(worker)
    expect(update.available).toBe(false)
    worker.become('installed')
    expect(update.available).toBe(true)
    expect(listener).toHaveBeenCalled()

    update.apply()
    expect(worker.messages).toEqual([{ type: 'skip-waiting' }])
    container.takeOver()
    expect(reload).toHaveBeenCalledTimes(1)
  })

  it('offers a version that was already waiting when the page opened', async () => {
    const container = new FakeContainer(true)
    container.registration.waiting = new FakeWorker()
    const update = registerServiceWorker(asContainer(container), { reload: vi.fn() })
    await settle()
    expect(update.available).toBe(true)
  })

  it('checks for a new version every hour, quietly when offline', async () => {
    const container = new FakeContainer(true)
    container.registration.update.mockImplementation(() => Promise.reject(new Error('offline')))
    registerServiceWorker(asContainer(container), { reload: vi.fn() })
    await settle()
    vi.advanceTimersByTime(60 * 60 * 1000)
    expect(container.registration.update).toHaveBeenCalledTimes(1)
  })

  it('keeps the app working when registration fails', async () => {
    const container = new FakeContainer(false)
    container.register.mockImplementation(() => Promise.reject(new Error('blocked')))
    const update = registerServiceWorker(asContainer(container), { reload: vi.fn() })
    await settle()
    expect(update.available).toBe(false)
  })
})
