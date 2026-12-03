// Registers the service worker that keeps StatLab working offline (src/sw/sw.ts), and tells the
// app when a new version has been downloaded.
//
// A new version waits until this page reloads into it: switching while the page runs would leave
// the page asking for files that only the old version had. The app offers a button for that.

/** A new version of the app, ready to take over. */
export interface AppUpdate {
  subscribe(listener: () => void): () => void
  /** True once a new version is downloaded and waiting. */
  readonly available: boolean
  /** Switches to the new version; every open StatLab page then reloads. */
  apply(): void
}

/** The part of `navigator.serviceWorker` this uses. */
export type WorkerContainer = Pick<ServiceWorkerContainer, 'controller' | 'register' | 'addEventListener'>

interface Options {
  /** Reloads the page. Default: `location.reload()`. */
  reload?: () => void
  /** How often to look for a new version while the page stays open, in ms. Default: an hour. */
  checkEvery?: number
}

/** Nothing to offer: the app runs without a service worker (development, or no support). */
export const NO_UPDATE: AppUpdate = { subscribe: () => () => {}, available: false, apply: () => {} }

export function registerServiceWorker(container: WorkerContainer, options: Options = {}): AppUpdate {
  const { reload = () => window.location.reload(), checkEvery = 60 * 60 * 1000 } = options
  const listeners = new Set<() => void>()
  let waiting: ServiceWorker | null = null
  const offer = (worker: ServiceWorker) => {
    waiting = worker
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

  container
    .register('/sw.js')
    .then((registration) => {
      if (registration.waiting && container.controller) offer(registration.waiting)
      registration.addEventListener('updatefound', () => {
        const worker = registration.installing
        worker?.addEventListener('statechange', () => {
          // Without a controller this is the first install, not an update.
          if (worker.state === 'installed' && container.controller) offer(worker)
        })
      })
      setInterval(() => registration.update().catch(() => {}), checkEvery)
    })
    // Without the worker StatLab still runs; it only needs the internet to open.
    .catch(() => {})

  return {
    subscribe(listener) {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
    get available() {
      return waiting !== null
    },
    apply() {
      waiting?.postMessage({ type: 'skip-waiting' })
    },
  }
}
