// Registers the service worker that keeps StatLab working offline (src/sw/sw.ts), looks for new
// versions, and tells the app how that stands.
//
// A new version waits until this page reloads into it: switching while the page runs would leave
// the page asking for files that only the old version had. The app offers a button for that.
//
// Browsers look for a new version when a page opens, but an app on a phone's Home Screen is often
// resumed rather than opened, and its timers stop in the background. So StatLab also looks when it
// opens and whenever it comes back into view, and the status bar has a button to look right away.

/**
 * - `off`: no service worker, so nothing to check (development, or a browser that blocks it).
 * - `idle`: nothing to report.
 * - `checking`: a check the user asked for is under way.
 * - `downloading`: a new version was found and is downloading.
 * - `latest`: the last check found no newer version.
 * - `failed`: a check the user asked for, or a download, could not reach the server.
 * - `ready`: a new version is downloaded and waiting.
 */
export type UpdateStatus = 'off' | 'idle' | 'checking' | 'downloading' | 'latest' | 'failed' | 'ready'

/** StatLab's updates, as the status bar shows them. */
export interface AppUpdate {
  subscribe(listener: () => void): () => void
  readonly status: UpdateStatus
  /** Looks for a new version now. Does nothing while a check or download is under way. */
  check(): void
  /** Switches to the downloaded version; every open StatLab page then reloads. */
  apply(): void
}

/** The part of `navigator.serviceWorker` this uses. */
export type WorkerContainer = Pick<ServiceWorkerContainer, 'controller' | 'register' | 'addEventListener'>

/** The part of `document` this uses, to check again when the page comes back into view. */
export type PageVisibility = Pick<Document, 'visibilityState' | 'addEventListener'>

interface Options {
  /** Reloads the page. Default: `location.reload()`. */
  reload?: () => void
  /** How often to look for a new version while the page stays open, in ms. Default: an hour. */
  checkEvery?: number
  /** The shortest time between two checks the user did not ask for, in ms. Default: a minute. */
  quietGap?: number
  /**
   * How long to wait, after the server answers a check, for the browser to announce a new version
   * before saying there is none, in ms: the two arrive separately. Default: a second.
   */
  announceWithin?: number
  /** Default: `document`. */
  page?: PageVisibility
}

/** Nothing to offer: the app runs without a service worker (development, or no support). */
export const NO_UPDATE: AppUpdate = { subscribe: () => () => {}, status: 'off', check: () => {}, apply: () => {} }

export function registerServiceWorker(container: WorkerContainer, options: Options = {}): AppUpdate {
  const {
    reload = () => window.location.reload(),
    checkEvery = 60 * 60 * 1000,
    quietGap = 60 * 1000,
    announceWithin = 1000,
    page = document,
  } = options
  const listeners = new Set<() => void>()
  let status: UpdateStatus = 'off'
  let registration: ServiceWorkerRegistration | null = null
  let waiting: ServiceWorker | null = null
  let lastCheck = Number.NEGATIVE_INFINITY

  const show = (next: UpdateStatus) => {
    if (next === status) return
    status = next
    for (const listener of listeners) listener()
  }

  // On the first visit the worker takes control of the page without a reload. After that, a
  // change of controller means a new version took over (from this page or another tab).
  let controlled = container.controller !== null
  let reloading = false
  container.addEventListener('controllerchange', () => {
    if (controlled && !reloading) {
      reloading = true
      reload()
    }
    controlled = true
  })

  const look = (asked: boolean) => {
    if (!registration) return
    lastCheck = Date.now()
    if (asked) show('checking')
    registration.update().then(
      // A new version announces itself with `updatefound`, which may come just after this.
      () =>
        setTimeout(() => {
          if (status === 'checking' || status === 'failed') show('latest')
        }, announceWithin),
      () => {
        if (status === 'checking') show('failed')
      },
    )
  }
  const lookQuietly = () => {
    if (Date.now() - lastCheck >= quietGap) look(false)
  }

  page.addEventListener('visibilitychange', () => {
    if (page.visibilityState === 'visible') lookQuietly()
  })

  container
    .register('/sw.js', { updateViaCache: 'none' })
    .then((found) => {
      registration = found
      found.addEventListener('updatefound', () => {
        const worker = found.installing
        // Without a controller this is the first install, not an update.
        if (!worker || !container.controller) return
        // A downloaded version stays on offer while a newer one downloads.
        if (status !== 'ready') show('downloading')
        worker.addEventListener('statechange', () => {
          if (worker.state === 'installed') {
            waiting = worker
            show('ready')
          } else if (worker.state === 'redundant' && waiting === null && status === 'downloading') show('failed')
        })
      })
      if (found.waiting && container.controller) {
        // This page opened on an older version while a newer one waited, as happens when a phone
        // keeps the app alive in the background. The newer one takes over at once, reloading this
        // page, unless another StatLab window is open (src/sw/sw.ts); Reload is on offer meanwhile.
        waiting = found.waiting
        show('ready')
        found.waiting.postMessage({ type: 'take-over-if-alone' })
      } else show('idle')
      if (container.controller) look(false)
      setInterval(lookQuietly, checkEvery)
    })
    // Without the worker StatLab still runs; it only needs the internet to open.
    .catch(() => {})

  return {
    subscribe(listener) {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
    get status() {
      return status
    },
    check() {
      if (status === 'idle' || status === 'latest' || status === 'failed') look(true)
    },
    apply() {
      waiting?.postMessage({ type: 'skip-waiting' })
    },
  }
}
