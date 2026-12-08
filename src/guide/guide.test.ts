// The guide's Markdown in both languages; Rust renders it (crates/statlab-site/src/guide.rs).
import { describe, expect, it } from 'vitest'
import guideEn from './guide.en.md?raw'
import guideEs from './guide.es.md?raw'

/** Heading ids, in order, with their level. */
const outline = (markdown: string) =>
  [...markdown.matchAll(/^(#{2,3}) .*?\{#([a-z0-9-]+)\}\s*$/gm)].map((m) => `${m[1].length}:${m[2]}`)

describe('the guide', () => {
  it('has the same sections, in the same order, in English and Spanish', () => {
    expect(outline(guideEs)).toEqual(outline(guideEn))
    expect(outline(guideEn).length).toBeGreaterThan(10)
  })

  it('gives every section heading an explicit id, so links work in both languages', () => {
    for (const guide of [guideEn, guideEs]) {
      const headings = guide.match(/^#{2,3} .*$/gm) ?? []
      for (const heading of headings) expect(heading).toMatch(/\{#[a-z0-9-]+\}\s*$/)
    }
  })

  it('has the sections the Help menu opens', () => {
    for (const id of ['shortcuts', 'about']) expect(outline(guideEn)).toContain(`2:${id}`)
  })

  it('only links to sections that exist', () => {
    for (const guide of [guideEn, guideEs]) {
      const ids = new Set(outline(guide).map((entry) => entry.split(':')[1]))
      for (const [, target] of guide.matchAll(/\]\(#([a-z0-9-]+)\)/g)) expect(ids, `#${target}`).toContain(target)
    }
  })
})
