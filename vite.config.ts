/// <reference types="vitest/config" />
// The tests' configuration (Vitest) until R11e. The site is built by `cargo xtask build`
// (xtask/src/build.rs) and served by `cargo xtask serve`.
import { defineConfig } from 'vite'
import { learnModules } from './scripts/vite/learn.ts'

export default defineConfig({
  // virtual:learn-links, virtual:learn-formulas and virtual:learn-summaries, which v1's code imports.
  plugins: [learnModules({ content: 'content/learn' })],
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.{ts,tsx}'],
    setupFiles: ['src/test/setup.ts'],
  },
})
