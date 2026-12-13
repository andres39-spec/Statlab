// The Learn site in Rust (crates/statlab-site) beside v1's TypeScript: every page of content/learn,
// the sitemap, robots.txt, the app's links to the articles and formulas, and every demo drawn at its
// start and at seeded slider positions, with its errors on damaged descriptions. Pages are compared
// as documents (jsdom), with white space between elements set aside, since the Rust renders the
// Markdown with pulldown-cmark rather than marked; everything else is compared exactly.
import { spawnSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import type { Lang } from '../i18n/i18n'
import { createRandom } from './demoModels'
import { buildSite, readFormulaLinks, readToolLinks, readToolSummaries, type ArticleSource } from './build'
import { ChartError, renderChart } from './charts'
import { DemoError, parseDemo, renderDemo } from './demos'

const ROOT = join(import.meta.dirname, '../..')
const CONTENT = join(ROOT, 'content/learn')
const LANGS: Lang[] = ['en', 'es']

function sources(): ArticleSource[] {
  return LANGS.flatMap((lang) =>
    (existsSync(join(CONTENT, lang)) ? readdirSync(join(CONTENT, lang)) : [])
      .filter((name) => name.endsWith('.md'))
      .sort()
      .map((name) => ({ lang, id: name.slice(0, -3), text: readFileSync(join(CONTENT, lang, name), 'utf8') })),
  )
}

interface DemoRequest {
  spec: string
  lang: Lang
  id: string
  values: Record<string, number> | null
}

interface RustAnswer {
  files: [string, string][]
  problems: string[]
  toolLinks: [string, { lang: Lang; path: string; title: string; description: string }[]][]
  formulaLinks: [string, [Lang, string][]][]
  charts: ({ svg: string; title: string } | { error: string })[]
  demos: ({ html: string } | { view: { svg: string; summary: string; stats: { label: string; value: string }[] } } | { error: string })[]
}

function rust(request: object): RustAnswer {
  const run = spawnSync('sh', ['scripts/rust/cargo.sh', 'run', '-q', '-p', 'statlab-site', '--example', 'differential'], {
    cwd: ROOT,
    input: JSON.stringify(request),
    encoding: 'utf8',
    maxBuffer: 1 << 30,
  })
  if (run.status !== 0) throw new Error(`the Rust site failed: ${run.stderr}`)
  return JSON.parse(run.stdout) as RustAnswer
}

// ---- Documents compared as documents -------------------------------------------------------------

const BLOCKS = new Set(
  'html head body main header footer nav section article aside div p ul ol li dl dt dd h1 h2 h3 h4 h5 h6 table caption thead tbody tr td th blockquote pre figure figcaption hr br svg g script meta link title'.split(' '),
)

const isBlock = (node: Node | null) => node === null || (node.nodeType === 1 && BLOCKS.has((node as Element).localName))

/** A document as nested lines: elements with their attributes in order of name, text with its white space collapsed. */
function canonical(html: string): string {
  const out: string[] = []
  const walk = (node: Node, depth: number, pre: boolean) => {
    const pad = ' '.repeat(depth)
    if (node.nodeType === 3) {
      let text = node.nodeValue ?? ''
      if (!pre) {
        text = text.replace(/[ \t\n\r\f]+/g, ' ')
        if (isBlock(node.previousSibling)) text = text.replace(/^ /, '')
        if (isBlock(node.nextSibling)) text = text.replace(/ $/, '')
      }
      if (text) out.push(`${pad}"${text}"`)
      return
    }
    if (node.nodeType !== 1) return
    const element = node as Element
    const name = element.localName
    const attributes = [...element.attributes]
      .map((a) => `${a.name}=${JSON.stringify(a.value)}`)
      .sort()
      .join(' ')
    out.push(`${pad}<${name}${attributes ? ` ${attributes}` : ''}>`)
    if (name === 'script' && element.getAttribute('type') === 'application/ld+json') {
      out.push(`${pad} ${JSON.stringify(JSON.parse(element.textContent ?? ''))}`)
      return
    }
    for (const child of element.childNodes) walk(child, depth + 1, pre || name === 'pre')
  }
  walk(new DOMParser().parseFromString(html, 'text/html').documentElement, 0, false)
  return out.join('\n')
}

/** The first lines where two documents part, for the failure message. */
function firstDifference(a: string, b: string): string {
  const x = a.split('\n')
  const y = b.split('\n')
  const at = x.findIndex((line, i) => line !== y[i])
  return at < 0 ? '(the same)' : `line ${at}:\n- ${x.slice(Math.max(0, at - 3), at + 3).join('\n- ')}\n+ ${y.slice(Math.max(0, at - 3), at + 3).join('\n+ ')}`
}

// ---- The demos ---------------------------------------------------------------------------------

/** Every ```demo block in the articles, with the language of its article. */
function demoBlocks(list: ArticleSource[]): { lang: Lang; spec: string }[] {
  return list.flatMap((source) => [...source.text.matchAll(/```demo\n([\s\S]*?)\n```/g)].map((match) => ({ lang: source.lang, spec: match[1] })))
}

/** Damaged descriptions: a setting changed to another number, a string, null, or one too many. */
function damaged(spec: string, random: () => number): string {
  const raw = JSON.parse(spec) as Record<string, unknown>
  const keys = Object.keys(raw).filter((k) => k !== 'type')
  const key = keys[Math.floor(random() * keys.length)] ?? 'title'
  const pick = random()
  if (pick < 0.15) raw.extra = 1
  else if (pick < 0.3) raw[key] = 'text'
  else if (pick < 0.4) raw[key] = null
  else if (pick < 0.5) raw[key] = -(raw[key] as number)
  else if (pick < 0.75) raw[key] = Math.round((random() * 40 - 20) * 1000) / 1000
  else for (const k of ['n', 'r', 'shift', 'seed', 'sd', 'sigma', 'mean', 'lower', 'upper', 'min', 'max', 'lsl', 'usl', 'target', 'spread', 'drift']) {
    if (random() < 0.3) raw[k] = Math.round((random() * 30 - 10) * 100) / 100
  }
  return JSON.stringify(raw)
}

/** Every ```chart block in the articles. */
function chartBlocks(list: ArticleSource[]): { lang: Lang; spec: string }[] {
  return list.flatMap((source) => [...source.text.matchAll(/```chart\n([\s\S]*?)\n```/g)].map((match) => ({ lang: source.lang, spec: match[1] })))
}

/** A chart's description with its numbers moved, scaled or damaged, and its settings changed. */
function varied(spec: string, random: () => number): string {
  const vary = (value: unknown, depth: number): unknown => {
    if (typeof value === 'number') {
      const pick = random()
      if (pick < 0.5) return value
      if (pick < 0.75) return value * (0.5 + random())
      if (pick < 0.85) return value * 10 ** Math.floor(random() * 12 - 6)
      if (pick < 0.9) return -value
      if (pick < 0.95) return Math.round(value)
      return [null, 'x', 0, 1e300, -1e-300][Math.floor(random() * 5)]
    }
    if (Array.isArray(value)) {
      const list = value.map((v) => vary(v, depth + 1))
      const pick = random()
      if (pick < 0.05) return []
      if (pick < 0.1) return list.slice(0, 1)
      if (pick < 0.15) return [...list, ...list]
      return list
    }
    if (value && typeof value === 'object') {
      const out: Record<string, unknown> = {}
      for (const [k, v] of Object.entries(value)) if (depth > 0 || k !== 'type' || random() < 0.98) out[k] = random() < 0.03 ? undefined : vary(v, depth + 1)
      if (random() < 0.03) out.extra = 1
      return out
    }
    if (typeof value === 'string' && random() < 0.05) return 7
    return value
  }
  return JSON.stringify(vary(JSON.parse(spec), 0))
}

describe('the Learn site in Rust', () => {
  const list = sources()
  const css = '/assets/learn-abc123.css'
  const today = '2026-12-13'
  const demoScript = '/assets/demos-abc123.js'
  const random = createRandom(20261213)

  // The demos at their start, at seeded slider positions, and damaged.
  const requests: DemoRequest[] = []
  for (const [index, { lang, spec }] of demoBlocks(list).entries()) {
    requests.push({ spec, lang, id: `demo-${index}`, values: null })
    const demo = parseDemo(spec)
    for (let k = 0; k < 25; k++) {
      const values = Object.fromEntries(
        demo.sliders(lang).map((s) => {
          const positions = Math.round((s.max - s.min) / s.step)
          const at = k === 0 ? 0 : k === 1 ? positions : Math.floor(random() * (positions + 1))
          return [s.name, Number((s.min + at * s.step).toPrecision(12))]
        }),
      )
      requests.push({ spec, lang, id: `d${k}`, values })
    }
    for (let k = 0; k < 30; k++) requests.push({ spec: damaged(spec, random), lang, id: `x${k}`, values: null })
  }
  for (const type of ['control-shift', 'xbar-subgroup', 'capability', 'normal-area', 'sample-means', 'correlation', 'pie', 7]) {
    for (const lang of LANGS) requests.push({ spec: JSON.stringify({ type, title: 'Demo' }), lang, id: 'plain', values: null })
  }
  for (const spec of ['[]', '"x"', 'null', '{"type":"capability"}', '{"type":"capability","title":"  "}', '{"title":"T","type":"capability","1":2,"z":3}']) {
    requests.push({ spec, lang: 'en', id: 'bad', values: null })
  }

  const charts: { spec: string; lang: Lang; id: string }[] = []
  for (const [index, { lang, spec }] of chartBlocks(list).entries()) {
    charts.push({ spec, lang, id: `chart-${index}` })
    for (let k = 0; k < 6; k++) charts.push({ spec: varied(spec, random), lang, id: `v${k}` })
  }

  const answer = rust({ content: CONTENT, css, today, demoScript, demos: requests, charts })
  const site = buildSite(list, css, today, demoScript)

  it('builds the same files, with the same problems', () => {
    expect(answer.files.map(([name]) => name)).toEqual(site.files.map((f) => f.fileName))
    expect(answer.problems).toEqual(site.problems)
  })

  it('writes the sitemap and robots.txt byte for byte', () => {
    for (const name of ['sitemap.xml', 'robots.txt']) {
      expect(answer.files.find(([n]) => n === name)?.[1]).toBe(site.files.find((f) => f.fileName === name)?.source)
    }
  })

  it('writes every page as v1 does', () => {
    const differences: string[] = []
    for (const [index, file] of site.files.entries()) {
      if (!file.fileName.endsWith('.html')) continue
      const ours = canonical(answer.files[index][1])
      const theirs = canonical(file.source)
      if (ours !== theirs) differences.push(`${file.fileName}: ${firstDifference(theirs, ours)}`)
    }
    expect(differences.slice(0, 5).join('\n\n'), `${differences.length} pages differ`).toBe('')
  }, 600_000)

  it('gives the app the same links to the articles and the formulas', () => {
    const links = readToolLinks(list)
    const summaries = readToolSummaries(list)
    expect(answer.toolLinks.map(([tool]) => tool)).toEqual(Object.keys(links))
    for (const [tool, byLang] of answer.toolLinks) {
      expect(Object.fromEntries(byLang.map(({ lang, path, title }) => [lang, { path, title }]))).toEqual(links[tool])
      expect(Object.fromEntries(byLang.map(({ lang, ...rest }) => [lang, rest]))).toEqual(summaries[tool])
    }
    const formulas = readFormulaLinks(list)
    expect(answer.formulaLinks.map(([tool]) => tool)).toEqual(Object.keys(formulas))
    for (const [tool, byLang] of answer.formulaLinks) expect(Object.fromEntries(byLang)).toEqual(formulas[tool])
  })

  it('draws every chart, and its varied and damaged descriptions, byte for byte', () => {
    expect(charts.length).toBeGreaterThan(3000)
    for (const [index, chart] of charts.entries()) {
      let theirs: RustAnswer['charts'][number]
      try {
        theirs = renderChart(chart.spec, chart.lang, chart.id)
      } catch (error) {
        if (!(error instanceof ChartError)) throw error
        theirs = { error: error.message }
      }
      expect(answer.charts[index], chart.spec).toEqual(theirs)
    }
  })

  it('draws every demo, at every slider position tried, and names what is wrong with a damaged one', () => {
    expect(requests.length).toBeGreaterThan(500)
    for (const [index, request] of requests.entries()) {
      const ours = answer.demos[index]
      let theirs: RustAnswer['demos'][number]
      try {
        const demo = parseDemo(request.spec)
        if (request.values) {
          theirs = { view: demo.view(request.values, request.lang, request.id) }
        } else {
          const values = Object.fromEntries(demo.sliders(request.lang).map((s) => [s.name, s.value]))
          demo.view(values, request.lang, request.id)
          theirs = { html: '' }
        }
      } catch (error) {
        if (!(error instanceof DemoError)) throw error
        theirs = { error: error.message }
      }
      if ('html' in theirs) {
        // The whole figure, as the page writes it.
        const page = buildDemoHtml(request)
        expect('html' in ours ? ours.html : ours, request.spec).toBe(page)
      } else if ('error' in theirs && theirs.error.startsWith('not valid JSON')) {
        expect('error' in ours && ours.error.startsWith('not valid JSON'), request.spec).toBe(true)
      } else {
        expect(ours, `${request.spec} at ${JSON.stringify(request.values)}`).toEqual(theirs)
      }
    }
  })
})

function buildDemoHtml(request: DemoRequest): string {
  return renderDemo(request.spec, request.lang, request.id).html
}
