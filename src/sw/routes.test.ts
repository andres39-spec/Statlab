// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { appCacheName, engineCacheName, mayTakeOver, staleCaches, strategyFor } from './routes'

const ORIGIN = 'https://statlab.cc'
const PRECACHED = new Set(['/', '/assets/index-abc.js', '/favicon.svg'])
const route = (path: string, mode = 'cors', method = 'GET', origin = ORIGIN) =>
  strategyFor({ url: origin + path, mode, method }, { origin: ORIGIN, precached: PRECACHED, pyodideVersion: '314.0.8' })

describe('strategyFor', () => {
  it('serves the cached app for a visit to the home page, with or without a query', () => {
    expect(route('/', 'navigate')).toBe('app')
    expect(route('/?utm_source=chat', 'navigate')).toBe('app')
    expect(route('/index.html', 'navigate')).toBe('app')
  })

  it('leaves other pages, such as the articles, to the network', () => {
    expect(route('/learn/spc-explained/', 'navigate')).toBe('network')
    expect(route('/es/aprende/', 'navigate')).toBe('network')
  })

  it('serves precached files from the cache', () => {
    expect(route('/assets/index-abc.js')).toBe('precache')
    expect(route('/favicon.svg', 'no-cors')).toBe('precache')
  })

  it('keeps the current engine files once fetched, and ignores older engines', () => {
    expect(route('/pyodide/314.0.8/pyodide.asm.wasm')).toBe('engine')
    expect(route('/pyodide/0.29.0/pyodide.asm.wasm')).toBe('network')
  })

  it('does not touch other requests', () => {
    expect(route('/assets/index-abc.js', 'cors', 'POST')).toBe('network')
    expect(route('/assets/index-abc.js', 'cors', 'GET', 'https://example.com')).toBe('network')
    expect(route('/sw.js')).toBe('network')
    expect(route('/og-image.jpg')).toBe('network')
  })
})

describe('caches', () => {
  it('names one cache per app build and one per engine version', () => {
    expect(appCacheName('1a2b')).toBe('statlab-app-1a2b')
    expect(engineCacheName('314.0.8')).toBe('statlab-engine-314.0.8')
  })

  it('finds the caches an update leaves behind, and only StatLab ones', () => {
    const keep = [appCacheName('new'), engineCacheName('314.0.8')]
    expect(staleCaches(['statlab-app-old', 'statlab-app-new', 'statlab-engine-0.29.0', 'statlab-engine-314.0.8', 'other'], keep)).toEqual([
      'statlab-app-old',
      'statlab-engine-0.29.0',
    ])
  })
})

describe('mayTakeOver', () => {
  it('lets a waiting build take over from the app page that just opened when it is the only one', () => {
    expect(mayTakeOver([`${ORIGIN}/`], ORIGIN)).toBe(true)
    expect(mayTakeOver([`${ORIGIN}/?utm_source=home-screen`, `${ORIGIN}/learn/spc-explained/`, `${ORIGIN}/examples/en/shaft-diameters.html`], ORIGIN)).toBe(true)
  })

  it('waits while another app window is open, where reloading could interrupt work', () => {
    expect(mayTakeOver([`${ORIGIN}/`, `${ORIGIN}/index.html`], ORIGIN)).toBe(false)
    expect(mayTakeOver([`${ORIGIN}/`, `${ORIGIN}/`], ORIGIN)).toBe(false)
  })
})
