// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { precachePaths } from './precache'

describe('precachePaths', () => {
  const built = [
    'index.html',
    'assets/index-abc.js',
    'assets/index-abc.css',
    'assets/sora-latin-wght-normal-xyz.woff2',
    'assets/engine.worker-def.js',
    'favicon.ico',
    'favicon.svg',
    'apple-touch-icon.png',
    'icon-192.png',
    'icon-512.png',
    'icon-maskable-512.png',
    'manifest.webmanifest',
    'og-image.jpg',
    '_headers',
    'sw.js',
    'pyodide/314.0.8/pyodide.asm.wasm',
    'learn/spc-explained/index.html',
    'es/aprende/index.html',
    'sitemap.xml',
    'robots.txt',
    '404.html',
  ]

  it('caches the app page, its built files and its icons', () => {
    expect(precachePaths(built)).toEqual([
      '/',
      '/apple-touch-icon.png',
      '/assets/engine.worker-def.js',
      '/assets/index-abc.css',
      '/assets/index-abc.js',
      '/assets/sora-latin-wght-normal-xyz.woff2',
      '/favicon.ico',
      '/favicon.svg',
      '/icon-192.png',
      '/icon-512.png',
      '/icon-maskable-512.png',
      '/manifest.webmanifest',
    ])
  })

  it('leaves out the engine, the articles, the share image and the server files', () => {
    const paths = precachePaths(built)
    for (const left of ['/og-image.jpg', '/_headers', '/sw.js', '/sitemap.xml', '/robots.txt', '/404.html']) expect(paths).not.toContain(left)
    expect(paths.some((path) => path.startsWith('/pyodide/') || path.startsWith('/learn/') || path.startsWith('/es/'))).toBe(false)
  })

  it('accepts Windows path separators', () => {
    expect(precachePaths(['assets\\index-abc.js'])).toEqual(['/assets/index-abc.js'])
  })
})
