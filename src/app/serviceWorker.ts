import { registerUpdates } from './rust/statlab_interface'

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

/**
 * Registers /sw.js with `container` and starts looking for new versions; Rust since R8
 * (crates/statlab-web/src/ui/updates.rs), so the interface's WebAssembly must be loaded first. Its
 * methods are wrapped, since callers pass them on detached from the object (React's
 * useSyncExternalStore takes `subscribe` on its own).
 */
export function registerServiceWorker(container: WorkerContainer, options: Options = {}): AppUpdate {
  const updates = registerUpdates(container, options)
  return {
    subscribe: (listener) => updates.subscribe(listener) as () => void,
    get status() {
      return updates.status as UpdateStatus
    },
    check: () => updates.check(),
    apply: () => updates.apply(),
  }
}
