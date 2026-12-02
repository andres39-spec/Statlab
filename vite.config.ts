/// <reference types="vitest/config" />
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// Cloudflare Workers Builds sets WORKERS_CI_COMMIT_SHA. Showing the short hash in
// the status bar makes it obvious which commit a deployment or preview is running.
const commit = process.env.WORKERS_CI_COMMIT_SHA?.slice(0, 7) ?? 'dev'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  define: {
    __APP_COMMIT__: JSON.stringify(commit),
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
