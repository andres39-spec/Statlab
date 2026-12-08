// @vitest-environment node
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { registerServiceWorker, type PageVisibility, type WorkerContainer } from './serviceWorker'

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
  register = vi.fn((_url: string, _options?: RegistrationOptions) => Promise.resolve(this.registration))
  constructor(controlled: boolean) {
    super()
    this.controller = controlled ? {} : null
  }
  takeOver() {
    this.controller = {}
    this.dispatchEvent(new Event('controllerchange'))
  }
}

class FakePage extends EventTarget {
  visibilityState: DocumentVisibilityState = 'visible'
  show(state: DocumentVisibilityState) {
    this.visibilityState = state
    this.dispatchEvent(new Event('visibilitychange'))
  }
}

const MINUTE = 60 * 1000
/** Lets pending promises finish, and the second StatLab waits for a new version to announce itself. */
const settle = () => vi.advanceTimersByTimeAsync(1000)

function start(container: FakeContainer, page = new FakePage()) {
  const reload = vi.fn()
  const update = registerServiceWorker(container as unknown as WorkerContainer, { reload, page: page as unknown as PageVisibility })
  return { update, reload, page }
}

describe('registerServiceWorker', () => {
  beforeEach(() => vi.useFakeTimers({ toFake: ['setInterval', 'setTimeout', 'Date'] }))
  afterEach(() => vi.useRealTimers())

  it('registers /sw.js, always fetched from the server when checking for a new version', async () => {
    const container = new FakeContainer(false)
    const { update } = start(container)
    expect(update.status).toBe('off')
    await settle()
    expect(container.register).toHaveBeenCalledWith('/sw.js', { updateViaCache: 'none' })
    expect(update.status).toBe('idle')
  })

  it('does not offer an update, check again or reload on the first visit, when the worker installs and takes over', async () => {
    const container = new FakeContainer(false)
    const { update, reload } = start(container)
    await settle()
    const worker = new FakeWorker()
    container.registration.install(worker)
    worker.become('installed')
    container.takeOver()
    expect(update.status).toBe('idle')
    expect(reload).not.toHaveBeenCalled()
    expect(container.registration.update).not.toHaveBeenCalled()
  })

  it('offers a new version once it has downloaded, and switches to it on request', async () => {
    const container = new FakeContainer(true)
    const { update, reload } = start(container)
    const listener = vi.fn()
    update.subscribe(listener)
    await settle()

    const worker = new FakeWorker()
    container.registration.install(worker)
    expect(update.status).toBe('downloading')
    worker.become('installed')
    expect(update.status).toBe('ready')
    expect(listener).toHaveBeenCalled()

    update.apply()
    expect(worker.messages).toEqual([{ type: 'skip-waiting' }])
    container.takeOver()
    expect(reload).toHaveBeenCalledTimes(1)
  })

  it('says so when the new version fails to download', async () => {
    const container = new FakeContainer(true)
    const { update } = start(container)
    await settle()
    const worker = new FakeWorker()
    container.registration.install(worker)
    worker.become('redundant')
    expect(update.status).toBe('failed')
  })

  it('keeps offering a downloaded version while a newer one downloads, and offers the newer one', async () => {
    const container = new FakeContainer(true)
    const { update } = start(container)
    await settle()
    const first = new FakeWorker()
    container.registration.install(first)
    first.become('installed')
    const second = new FakeWorker()
    container.registration.install(second)
    expect(update.status).toBe('ready')
    first.become('redundant')
    expect(update.status).toBe('ready')
    second.become('installed')
    update.apply()
    expect(first.messages).toEqual([])
    expect(second.messages).toEqual([{ type: 'skip-waiting' }])
  })

  it('asks a version that was already waiting when the page opened to take over, and offers it meanwhile', async () => {
    const container = new FakeContainer(true)
    const waiting = new FakeWorker()
    container.registration.waiting = waiting
    const { update } = start(container)
    await settle()
    expect(update.status).toBe('ready')
    expect(waiting.messages).toEqual([{ type: 'take-over-if-alone' }])
  })

  it('checks for a new version as it opens, and again when it comes back into view, at most once a minute', async () => {
    const container = new FakeContainer(true)
    const { page } = start(container)
    await settle()
    const checks = container.registration.update
    expect(checks).toHaveBeenCalledTimes(1)

    page.show('hidden')
    page.show('visible')
    expect(checks).toHaveBeenCalledTimes(1)

    vi.advanceTimersByTime(MINUTE)
    page.show('hidden')
    expect(checks).toHaveBeenCalledTimes(1)
    page.show('visible')
    expect(checks).toHaveBeenCalledTimes(2)
  })

  it('checks every hour while it stays open, quietly when offline', async () => {
    const container = new FakeContainer(true)
    container.registration.update.mockImplementation(() => Promise.reject(new Error('offline')))
    const { update } = start(container)
    await settle()
    vi.advanceTimersByTime(60 * MINUTE)
    await settle()
    expect(container.registration.update).toHaveBeenCalledTimes(2)
    expect(update.status).toBe('idle')
  })

  it('checks on request and says when StatLab is up to date, once a new version had time to announce itself', async () => {
    const container = new FakeContainer(true)
    const { update } = start(container)
    await settle()
    update.check()
    expect(update.status).toBe('checking')
    expect(container.registration.update).toHaveBeenCalledTimes(2)
    await vi.advanceTimersByTimeAsync(999)
    expect(update.status).toBe('checking')
    await vi.advanceTimersByTimeAsync(1)
    expect(update.status).toBe('latest')
  })

  it('reports a new version announced just after the server answered the check', async () => {
    const container = new FakeContainer(true)
    const { update } = start(container)
    await settle()
    update.check()
    await vi.advanceTimersByTimeAsync(100)
    container.registration.install(new FakeWorker())
    await settle()
    expect(update.status).toBe('downloading')
  })

  it('checks on request and downloads a new version it finds', async () => {
    const container = new FakeContainer(true)
    const { update } = start(container)
    await settle()
    const worker = new FakeWorker()
    container.registration.update.mockImplementation(() => {
      container.registration.install(worker)
      return Promise.resolve()
    })
    update.check()
    await settle()
    expect(update.status).toBe('downloading')
    update.check()
    expect(container.registration.update).toHaveBeenCalledTimes(2)
    worker.become('installed')
    expect(update.status).toBe('ready')
  })

  it('says when a requested check cannot reach the server, and clears that once a later check works', async () => {
    const container = new FakeContainer(true)
    const { update, page } = start(container)
    await settle()
    container.registration.update.mockImplementationOnce(() => Promise.reject(new Error('offline')))
    update.check()
    await settle()
    expect(update.status).toBe('failed')

    vi.advanceTimersByTime(MINUTE)
    page.show('visible')
    await settle()
    expect(update.status).toBe('latest')
  })

  it('works with its methods taken off the object, as React takes subscribe', async () => {
    const container = new FakeContainer(true)
    const { update } = start(container)
    const { subscribe, check } = update
    const listener = vi.fn()
    const stop = subscribe(listener)
    await settle()
    expect(listener).toHaveBeenCalled()
    check()
    expect(update.status).toBe('checking')
    stop()
  })

  it('keeps the app working when registration fails, with nothing to check', async () => {
    const container = new FakeContainer(false)
    container.register.mockImplementation(() => Promise.reject(new Error('blocked')))
    const { update } = start(container)
    await settle()
    update.check()
    expect(update.status).toBe('off')
  })
})
