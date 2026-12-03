// @vitest-environment node
// Checks the real Learn articles in content/learn/: they build, they cover every tool in the
// menus in both languages, and they keep to the format in content/learn/README.md.
import { describe, expect, it } from 'vitest'
import { allLeaves } from '../app/menus'
import { isLang } from '../i18n/i18n'
import { buildSite, type ArticleSource } from './build'
import { FORMULA_SECTIONS, formulaLinks } from './formulaSections'

const files = import.meta.glob('../../content/learn/*/*.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>

const sources: ArticleSource[] = Object.entries(files).flatMap(([path, text]) => {
  const match = /content\/learn\/([a-z]+)\/([^/]+)\.md$/.exec(path)
  return match && isLang(match[1]) ? [{ lang: match[1], id: match[2], text }] : []
})

const site = buildSite(sources, '/assets/learn.css', '2026-12-02')
const articles = site.library.articles

/** Trademarks that stay out of StatLab's words (CLAUDE.md, "Naming and legal"). */
const TRADEMARKS = [
  /minitab/i, /\bred[ -]?x\b/i, /\bgreen[ -]?y\b/i, /shainin/i, /isoplot/i, /sixpack/i, /rolling top 5/i, /gemba ?kaizen/i, /blitz qfd/i, /global 8d/i,
  /\bCART\b/, /treenet/i, /\bMARS\b/, /Random Forests/, /®|™/,
]

describe('Learn articles', () => {
  it('build without problems', () => {
    expect(site.problems).toEqual([])
  })

  it('cover every tool in the menus, in English and Spanish', () => {
    const tools = [...allLeaves()].map(([id]) => id).filter((id) => !id.startsWith('help.'))
    for (const lang of ['en', 'es'] as const) {
      const covered = new Set(articles.filter((a) => a.lang === lang).flatMap((a) => a.tools))
      expect(tools.filter((id) => !covered.has(id)), `tools without a ${lang} article`).toEqual([])
    }
  })

  it('include the topic guides that lead into the tools', () => {
    for (const id of ['what-is-spc', 'control-charts-explained', 'how-spc-improves-manufacturing']) {
      expect(site.library.get(id, 'en'), id).toBeDefined()
      expect(site.library.get(id, 'es'), id).toBeDefined()
    }
  })

  it('have titles and descriptions that fit search results', () => {
    const long = articles.filter((a) => a.title.length > 70).map((a) => `${a.lang}/${a.id} (${a.title.length})`)
    expect(long, 'titles over 70 characters').toEqual([])
    const off = articles
      .filter((a) => a.description.length < 70 || a.description.length > 200)
      .map((a) => `${a.lang}/${a.id} (${a.description.length})`)
    expect(off, 'descriptions outside 70 to 200 characters').toEqual([])
  })

  it('answer common questions in tool articles', () => {
    const missing = articles.filter((a) => a.tools.length > 0 && !/^## (Frequently asked questions|Preguntas frecuentes)\s*$/m.test(a.body))
    expect(missing.map((a) => `${a.lang}/${a.id}`)).toEqual([])
  })

  it('write kaizen only as a lowercase description, never as a name', () => {
    const found = articles.filter((a) => /\bKaizen\b/.test(`${a.title}\n${a.description}\n${a.body}`)).map((a) => `${a.lang}/${a.id}`)
    expect(found).toEqual([])
  })

  it('keep trademarks out', () => {
    const found = articles.flatMap((a) =>
      TRADEMARKS.filter((pattern) => pattern.test(`${a.title}\n${a.description}\n${a.body}`)).map((pattern) => `${a.lang}/${a.id}: ${pattern}`),
    )
    expect(found).toEqual([])
  })
})

describe('links from the app to the formulas page', () => {
  it('send each tool to its section, in both languages', () => {
    const { links, problems } = formulaLinks(articles)
    expect(problems).toEqual([])
    expect(links['stat.control-charts.subgroups.xbar-r']).toEqual({ en: '/learn/formulas/#charts-for-subgroups', es: '/es/aprende/formulas/#graficas-de-subgrupos' })
    expect(links['stat.quality.capability.summary']).toEqual({ en: '/learn/formulas/#process-capability', es: '/es/aprende/formulas/#capacidad-de-proceso' })
    expect(links['stat.quality.chunky-data']).toEqual({ en: '/learn/formulas/#chunky-data-check', es: '/es/aprende/formulas/#revision-de-resolucion-de-los-datos' })
    // Tools without formulas of their own get no link.
    expect(links['data.sort']).toBeUndefined()
  })

  it('name only working tools, each once', () => {
    const working = new Set([...allLeaves()].filter(([, leaf]) => !leaf.phase).map(([id]) => id))
    const tools = FORMULA_SECTIONS.flatMap((section) => section.tools)
    expect(tools.filter((id) => !working.has(id))).toEqual([])
    expect(new Set(tools).size).toBe(tools.length)
  })

  it('report a section the formulas page does not have', () => {
    const renamed = articles.map((a) => (a.id === 'formulas' && a.lang === 'es' ? { ...a, body: a.body.replace('### Gráficas de subgrupos', '### Subgrupos') } : a))
    const { links, problems } = formulaLinks(renamed)
    expect(problems).toEqual(['es/formulas: no heading "Gráficas de subgrupos", the section for stat.control-charts.subgroups.xbar-r and 4 more'])
    expect(links['stat.control-charts.subgroups.xbar-r']).toEqual({ en: '/learn/formulas/#charts-for-subgroups' })
  })
})
