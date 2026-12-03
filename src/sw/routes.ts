// How the service worker (sw.ts) answers each request. Plain functions, shared by the worker and its tests.

const PREFIX = 'statlab-'

/** The cache of one build of the app: the page, its scripts, styles, fonts and icons. */
export const appCacheName = (version: string) => `${PREFIX}app-${version}`

/** The cache of the Python engine's files. They only change with the Pyodide version. */
export const engineCacheName = (pyodideVersion: string) => `${PREFIX}engine-${pyodideVersion}`

/** StatLab caches that are not in `keep`, to delete once a new build takes over. */
export const staleCaches = (names: readonly string[], keep: readonly string[]) =>
  names.filter((name) => name.startsWith(PREFIX) && !keep.includes(name))

/**
 * - `app`: a visit to the app; answer with the cached page.
 * - `precache`: a file of this build; answer from the cache.
 * - `engine`: a Python engine file; answer from the cache, fetching and keeping it the first time.
 * - `network`: leave it to the browser.
 */
export type Strategy = 'app' | 'precache' | 'engine' | 'network'

export interface RouteContext {
  origin: string
  /** Paths of the files cached at install, with the page as "/". */
  precached: ReadonlySet<string>
  pyodideVersion: string
}

export function strategyFor(request: { url: string; mode: string; method: string }, context: RouteContext): Strategy {
  if (request.method !== 'GET') return 'network'
  const url = new URL(request.url)
  if (url.origin !== context.origin) return 'network'
  const path = url.pathname
  if (request.mode === 'navigate') return path === '/' || path === '/index.html' ? 'app' : 'network'
  if (path.startsWith(`/pyodide/${context.pyodideVersion}/`)) return 'engine'
  return context.precached.has(path) ? 'precache' : 'network'
}
