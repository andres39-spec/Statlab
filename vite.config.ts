/// <reference types="vitest/config" />
import { readFileSync } from 'node:fs'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import { cli } from './scripts/vite/cli.ts'
import { examples } from './scripts/vite/examples.ts'
import { learnSite } from './scripts/vite/learn.ts'
import { assetLimits } from './scripts/vite/limits.ts'
import { serviceWorker } from './scripts/vite/serviceWorker.ts'

// Cloudflare Workers Builds sets WORKERS_CI_COMMIT_SHA. Showing the short hash in
// the status bar makes it obvious which commit a deployment or preview is running.
const commit = process.env.WORKERS_CI_COMMIT_SHA?.slice(0, 7) ?? 'dev'

/** The Pyodide version the engine loads (scripts/pyodide/prepare.mjs copies its files into public/). */
const pyodide = JSON.parse(readFileSync(new URL('./src/engine/pyodide.json', import.meta.url), 'utf8')) as { version: string }

// https://vite.dev/config/
export default defineConfig({
  plugins: [
    react(),
    // The Learn articles (content/learn/) as static pages, with the sitemap and 404 page.
    learnSite({ content: 'content/learn', css: 'src/site/learn.css', demos: 'src/site/demoClient.ts' }),
    // Help › Examples: finished projects and their reports, made with the Python engine in Node.
    examples({ content: 'content/learn', packageDir: `public/pyodide/${pyodide.version}`, app: commit }),
    // The command line, bundled for Node and packed for npm at /cli/statlab.tgz.
    cli({ content: 'content/learn', pyodideVersion: pyodide.version }),
    serviceWorker({ entry: 'src/sw/sw.ts', pyodideVersion: pyodide.version }),
    // Fails the build when the site outgrows Cloudflare's free plan (files, size of a file).
    assetLimits(),
  ],
  define: {
    __APP_COMMIT__: JSON.stringify(commit),
  },
  build: {
    // The licenses of the npm packages in the bundle, linked from public/licenses/index.html.
    license: { fileName: 'licenses/third-party.txt' },
  },
  // The Python engine's worker imports Pyodide at run time, which needs an ES module worker.
  worker: {
    format: 'es',
  },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.{ts,tsx}'],
    setupFiles: ['src/test/setup.ts'],
  },
})
