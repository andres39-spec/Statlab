// StatLab's service worker: keeps the app working without internet after the first visit.
//
// - Install: caches this build's page, scripts, styles, fonts and icons (src/sw/precache.ts).
// - Fetch: answers the app from that cache, the engine's WebAssembly included. Everything else goes
//   to the network.
// - Activate: deletes the caches of older builds, and the Python engine's from before M1.
//
// A new build waits until the page asks it to take over (src/app/serviceWorker.ts): when the user
// chooses Reload, or at once when the app opens on an older build and no other app window is open.
// scripts/vite/serviceWorker.ts builds this file into dist/sw.js and fills in __SW_CONFIG__.
import { appCacheName, mayTakeOver, staleCaches, strategyFor, type RouteContext, type Strategy } from './routes'

declare const self: ServiceWorkerGlobalScope
declare const __SW_CONFIG__: { version: string; paths: string[] }

const config = __SW_CONFIG__
const APP_CACHE = appCacheName(config.version)
const context: RouteContext = {
  origin: self.location.origin,
  precached: new Set(config.paths),
}

self.addEventListener('install', (event) => {
  event.waitUntil(precache())
})

async function precache() {
  const cache = await caches.open(APP_CACHE)
  await Promise.all(
    config.paths.map(async (path) => {
      // Files under /assets/ have a content hash in their names, so the HTTP cache's copy is right;
      // the page and icons are checked with the server first.
      const response = await fetch(new Request(path, { cache: path.startsWith('/assets/') ? 'default' : 'no-cache' }))
      if (!response.ok) throw new Error(`Could not cache ${path}: HTTP ${response.status}`)
      await cache.put(path, response)
    }),
  )
}

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const stale = staleCaches(await caches.keys(), [APP_CACHE])
      await Promise.all(stale.map((name) => caches.delete(name)))
      // Take charge of the open pages right away.
      await self.clients.claim()
    })(),
  )
})

self.addEventListener('message', (event) => {
  const type = (event.data as { type?: string } | null)?.type
  // The user chose Reload.
  if (type === 'skip-waiting') void self.skipWaiting()
  // An app page has just opened on the older build while this one waited (a phone resumes apps
  // rather than reopening them): take over now, unless another app window is open.
  else if (type === 'take-over-if-alone') event.waitUntil(takeOverIfAlone())
})

async function takeOverIfAlone() {
  const windows = await self.clients.matchAll({ type: 'window', includeUncontrolled: true })
  if (mayTakeOver(windows.map((client) => client.url), self.location.origin)) await self.skipWaiting()
}

self.addEventListener('fetch', (event) => {
  const strategy = strategyFor(event.request, context)
  if (strategy !== 'network') event.respondWith(respond(event, strategy))
})

async function respond(event: FetchEvent, strategy: Exclude<Strategy, 'network'>): Promise<Response> {
  const { request } = event
  const cache = await caches.open(APP_CACHE)
  const cached = await cache.match(strategy === 'app' ? '/' : new URL(request.url).pathname)
  return cached ?? fetch(request)
}
