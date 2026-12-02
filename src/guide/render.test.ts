import { describe, expect, it } from 'vitest'
import guideEn from './guide.en.md?raw'
import guideEs from './guide.es.md?raw'
import { renderGuide } from './render'

describe('renderGuide', () => {
  const md = [
    '## Getting started {#start}',
    'See [shortcuts](#shortcuts) or [the code](https://github.com/andres39-spec/Statlab).',
    '### Typing {#typing}',
    'Press <kbd>Enter</kbd>.',
    '## Keyboard shortcuts {#shortcuts}',
    ['| Action | Keys |', '| --- | --- |', '| Save | <kbd>Ctrl</kbd>+<kbd>S</kbd> |'].join('\n'),
  ].join('\n\n')

  it('gives headings their explicit ids, prefixed, and lists the top-level sections', () => {
    const { html, sections } = renderGuide(md)
    expect(sections).toEqual([
      { id: 'guide-start', title: 'Getting started' },
      { id: 'guide-shortcuts', title: 'Keyboard shortcuts' },
    ])
    expect(html).toContain('<h2 id="guide-start" tabindex="-1">Getting started</h2>')
    expect(html).toContain('<h3 id="guide-typing" tabindex="-1">Typing</h3>')
    expect(html).not.toContain('{#')
  })

  it('points internal links at the prefixed ids, and opens external links in a new tab', () => {
    const { html } = renderGuide(md)
    expect(html).toContain('<a href="#guide-shortcuts">shortcuts</a>')
    expect(html).toContain('<a href="https://github.com/andres39-spec/Statlab" target="_blank" rel="noopener noreferrer">the code</a>')
  })

  it('renders tables and keys', () => {
    const { html } = renderGuide(md)
    expect(html).toContain('<table>')
    expect(html).toContain('<kbd>Ctrl</kbd>+<kbd>S</kbd>')
  })
})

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
