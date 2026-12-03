// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { checkArticles, createLibrary, parseArticle, toolLinks, type Article } from './articles'
import { buildSite, type ArticleSource } from './build'
import { CHART_TYPES, ChartError, drawChart, renderChart } from './charts'
import { anchorFor, renderArticle } from './markdown'

const front = (fields: Record<string, string>) =>
  `---\n${Object.entries({
    title: 'Xbar-R chart: how to make and read one',
    description: 'What an Xbar-R chart shows and how to read it.',
    slug: 'xbar-r-chart',
    category: 'control-charts',
    tools: 'stat.control-charts.subgroups.xbar-r',
    related: '',
    updated: '2026-12-02',
    ...fields,
  })
    .map(([k, v]) => `${k}: ${v}`)
    .join('\n')}\n---\n`

describe('parseArticle', () => {
  it('reads the front matter, keeping colons in the title, and the body', () => {
    const article = parseArticle('xbar-r-chart', 'en', `${front({ related: 'a, b ,c' })}\nBody text.\n`)
    expect(article).toMatchObject({
      title: 'Xbar-R chart: how to make and read one',
      slug: 'xbar-r-chart',
      category: 'control-charts',
      tools: ['stat.control-charts.subgroups.xbar-r'],
      related: ['a', 'b', 'c'],
      body: 'Body text.',
    })
  })

  it('accepts Windows line endings', () => {
    expect(parseArticle('x', 'en', front({}).replace(/\n/g, '\r\n') + 'Body').body).toBe('Body')
  })

  it('names the file and the problem', () => {
    expect(() => parseArticle('x', 'es', 'No front matter')).toThrow('content/learn/es/x.md: missing front matter')
    expect(() => parseArticle('x', 'en', front({ category: 'cooking' }))).toThrow('unknown category "cooking"')
    expect(() => parseArticle('x', 'en', front({ slug: 'Not A Slug' }))).toThrow('slug "Not A Slug"')
    expect(() => parseArticle('x', 'en', front({ updated: 'today' }))).toThrow('"updated" must be YYYY-MM-DD')
    expect(() => parseArticle('x', 'en', front({ title: '' }))).toThrow('"title" is empty')
  })
})

describe('checkArticles', () => {
  const article = (id: string, lang: 'en' | 'es', extra: Partial<Article> = {}): Article => ({
    ...parseArticle(id, lang, front({ slug: id, tools: '' })),
    ...extra,
  })

  it('accepts a complete set', () => {
    expect(checkArticles([article('a', 'en'), article('a', 'es', { slug: 'a-es' })])).toEqual([])
  })

  it('finds missing translations, clashing slugs, unknown tools and broken related ids', () => {
    const problems = checkArticles([
      article('a', 'en', { related: ['nope', 'a'] }),
      article('a', 'es'),
      article('b', 'en', { slug: 'a', tools: ['stat.nothing'] }),
    ])
    expect(problems).toEqual([
      'b: missing the es version',
      'en/b: slug "a" is also used by a',
      'en/a: related article "nope" does not exist',
      'en/a: lists itself as related',
      'en/b: unknown tool "stat.nothing"',
    ])
  })

  it('orders a language by category, topic guides first, then by title', () => {
    const library = createLibrary([
      article('z', 'en', { category: 'capability', title: 'Z' }),
      article('t', 'en', { category: 'spc', title: 'Tool', tools: ['stat.basic.descriptive'] }),
      article('g', 'en', { category: 'spc', title: 'Guide' }),
      article('a', 'en', { category: 'spc', title: 'Another tool', tools: ['stat.basic.descriptive'] }),
    ])
    expect(library.inLang('en').map((a) => a.id)).toEqual(['g', 'a', 't', 'z'])
  })
})

describe('toolLinks', () => {
  it('links each tool, in each language, to the article that covers it most closely', () => {
    const tool = 'stat.control-charts.subgroups.xbar-r'
    const other = 'stat.control-charts.subgroups.xbar-s'
    const read = (id: string, lang: 'en' | 'es', tools: string, title: string) =>
      parseArticle(id, lang, front({ slug: id, tools, title }))
    const links = toolLinks([
      read('subgroup-charts', 'en', `${tool}, ${other}`, 'Subgroup charts'),
      read('xbar-r-chart', 'en', tool, 'Xbar-R chart'),
      read('xbar-r-chart', 'es', tool, 'Gráfica Xbar-R'),
    ])
    expect(links[tool]).toEqual({
      en: { path: '/learn/xbar-r-chart/', title: 'Xbar-R chart' },
      es: { path: '/es/aprende/xbar-r-chart/', title: 'Gráfica Xbar-R' },
    })
    expect(links[other]).toEqual({ en: { path: '/learn/subgroup-charts/', title: 'Subgroup charts' } })
  })
})

describe('renderArticle', () => {
  const resolve = (id: string) => (id === 'what-is-spc' ? '/learn/what-is-spc/' : undefined)

  it('resolves learn: and app: links in the article language', () => {
    const { html, links } = renderArticle('See [SPC](learn:what-is-spc#why) and [open StatLab](app:).', { lang: 'en', resolve })
    expect(html).toContain('<a href="/learn/what-is-spc/#why">SPC</a>')
    expect(html).toContain('<a href="/">open StatLab</a>')
    expect(links).toEqual(['what-is-spc'])
  })

  it('reports broken links and charts together', () => {
    const markdown = ['[x](learn:missing)', '[y](other.html)', '```chart', '{"type": "pie"}', '```', 'Text after.'].join('\n')
    const { html, problems } = renderArticle(markdown, { lang: 'en', resolve })
    expect(problems).toEqual([
      'link to unknown article "missing"',
      'link "other.html" must be learn:<id>, app:, https:// or #anchor',
      `chart 1: "type" must be one of ${CHART_TYPES.join(', ')}`,
    ])
    expect(html).toContain('Text after.')
  })

  it('renders formulas, charts and scrollable tables, and anchors headings', () => {
    const markdown = [
      '## Cómo funciona',
      '```formula',
      'UCL = x̄ + A₂R̄ < 3',
      '```',
      '```chart',
      '{"type": "run", "title": "Run chart", "y": [1, 2, 3]}',
      '```',
      '| a | b |',
      '| - | - |',
      '| 1 | 2 |',
    ].join('\n')
    const { html } = renderArticle(markdown, { lang: 'es', resolve })
    expect(html).toContain('<h2 id="como-funciona">Cómo funciona</h2>')
    expect(html).toContain('<div class="formula"><code>UCL = x̄ + A₂R̄ &lt; 3</code></div>')
    expect(html).toContain('<figure class="chart"><svg')
    expect(html).toContain('<figcaption>Run chart</figcaption>')
    expect(html).toContain('<div class="table-wrap"><table>')
  })

  it('renders demos, numbered on the page, and reports bad ones', () => {
    const block = (spec: object) => ['```demo', JSON.stringify(spec), '```'].join('\n')
    const markdown = [
      block({ type: 'normal-area', title: 'Area' }),
      block({ type: 'spinner', title: 'T' }),
      block({ type: 'control-shift', title: 'T', shift: 5 }),
      block({ type: 'correlation', title: 'r', r: 0.8 }),
    ].join('\n\n')
    const { html, problems, demos } = renderArticle(markdown, { lang: 'en', resolve })
    expect(demos).toBe(2)
    expect(html).toContain('<figure class="demo demo--normal-area" id="demo-1"')
    expect(html).toContain('<figure class="demo demo--correlation" id="demo-4"')
    expect(problems).toEqual(['demo 2: "type" must be one of control-shift, xbar-subgroup, capability, normal-area, sample-means, correlation', 'demo 3: "shift" must be a number from -3 to 3 in steps of 0.1'])
  })

  it('collects the frequently asked questions as plain text', () => {
    const markdown = [
      'Intro.',
      '## Frequently asked questions',
      '### Why n − 1?',
      'Because the mean is **estimated**.',
      '',
      'Second paragraph.',
      '### What is SE Mean?',
      'The standard error.',
      '## Later section',
      'Not an answer.',
    ].join('\n')
    expect(renderArticle(markdown, { lang: 'en', resolve }).faq).toEqual([
      { question: 'Why n − 1?', answer: 'Because the mean is estimated. Second paragraph.' },
      { question: 'What is SE Mean?', answer: 'The standard error.' },
    ])
  })

  it('makes readable anchors', () => {
    expect(anchorFor('Errores comunes')).toBe('errores-comunes')
    expect(anchorFor('X̄ and R: <em>why</em>?')).toBe('x-and-r-why')
  })
})

describe('renderChart', () => {
  const svg = (spec: object, lang: 'en' | 'es' = 'en') => renderChart(JSON.stringify(spec), lang, 'c1').svg
  const count = (text: string, pattern: RegExp) => (text.match(pattern) ?? []).length

  it('draws a control chart, with points beyond the limits in red', () => {
    const out = svg({ type: 'control', title: 'I chart', y: [10, 11, 15, 10, 4], center: 10, ucl: 14, lcl: 6 })
    expect(out).toContain('<title id="c1">I chart</title>')
    expect(out).toContain('role="img"')
    expect(count(out, /class="c-out"/g)).toBe(2)
    expect(count(out, /class="c-point"/g)).toBe(3)
    expect(out).toContain('UCL=14')
    expect(svg({ type: 'control', title: 'I', y: [1, 2], center: 1.5, ucl: 3, lcl: 0 }, 'es')).toContain('LCS=3')
  })

  it('accepts limits that vary from point to point', () => {
    const out = svg({ type: 'control', title: 'P chart', y: [0.1, 0.3, 0.12], center: 0.12, ucl: [0.2, 0.25, 0.22], lcl: [0.04, null, 0.02] })
    expect(count(out, /class="c-out"/g)).toBe(1)
  })

  it('draws every type', () => {
    const specs = [
      { type: 'run', title: 'T', y: [3, 1, 2, 5] },
      { type: 'histogram', title: 'T', values: [1, 2, 2, 3, 3, 3, 4, 4, 5], lsl: 0.5, usl: 5.5, target: 3 },
      { type: 'pareto', title: 'T', categories: ['Scratch', 'Dent', 'Other'], counts: [20, 8, 2] },
      { type: 'bar', title: 'T', categories: ['A', 'B'], values: [3, -1] },
      { type: 'scatter', title: 'T', x: [1, 2, 3], y: [2, 4, 7], fit: true },
      { type: 'lines', title: 'T', x: ['Low', 'High'], series: [{ name: 'A', y: [1, 2] }, { name: 'B', y: [2, 1] }] },
      { type: 'boxplot', title: 'T', groups: [{ name: 'A', values: [1, 2, 3, 4, 5, 6, 60] }, { name: 'B', values: [2, 3, 4] }] },
      { type: 'curve', title: 'T', mean: 5, sd: 2, from: 3, xMin: 0, xMax: 12 },
    ]
    for (const spec of specs) {
      const out = svg(spec)
      expect(out).toMatch(/^<svg [^>]*viewBox="0 0 640 \d+"/)
      expect(out).not.toContain('NaN')
    }
    expect(svg(specs[4])).toContain('class="c-fit"')
    expect(count(svg(specs[6]), /class="c-out"/g)).toBe(1)
  })

  it('draws exactly the bins an article asks for, equal from the minimum to the maximum', () => {
    // Counts 3, 1, 2, 2 in four bins of width 1 from 0 to 4 (the maximum falls in the last bin).
    const out = svg({ type: 'histogram', title: 'T', values: [0, 0.2, 0.9, 1.5, 2.1, 2.9, 3.5, 4], bins: 4 })
    expect(count(out, /class="c-bar"/g)).toBe(4)
    const heights = [...out.matchAll(/class="c-bar" [^>]*height="([\d.]+)"/g)].map((m) => Number(m[1]))
    expect(heights[0] / heights[1]).toBeCloseTo(3, 1)
    expect(heights[2]).toBeCloseTo(heights[3], 5)
    expect(heights[2] / heights[1]).toBeCloseTo(2, 1)
  })

  it('makes room for long category names', () => {
    const out = svg({ type: 'pareto', title: 'T', categories: ['Misaligned label on carton', 'Short shot', 'Flash'], counts: [9, 5, 1] })
    expect(out).toMatch(/viewBox="0 0 640 (3[1-9]\d|4\d\d)"/)
    expect(out).toContain('rotate(-35')
  })

  it('explains what is wrong with a description', () => {
    const fails = (spec: object, message: string) => expect(() => svg(spec)).toThrow(message)
    expect(() => renderChart('{oops', 'en', 'c')).toThrow(ChartError)
    fails({ type: 'run', y: [1, 2] }, '"title" is required')
    fails({ type: 'control', title: 'T', y: [1, 2] }, '"center" is required')
    fails({ type: 'control', title: 'T', y: [1, 'x'], center: 1 }, '"y" must be a list of at least 2 numbers')
    fails({ type: 'pareto', title: 'T', categories: ['a'], counts: [1, 2] }, 'same length')
    fails({ type: 'scatter', title: 'T', x: [1, 2], y: [1, 2, 3] }, 'same length')
  })

  it('escapes text', () => {
    expect(svg({ type: 'bar', title: 'A < B & "C"', categories: ['<x>'], values: [1] })).toContain('A &lt; B &amp; &quot;C&quot;')
  })

  it('labels flagged points on a control chart and splits it into phases', () => {
    const out = svg({
      type: 'control',
      title: 'I chart',
      y: [10, 11, 9, 12, 13],
      center: 10,
      ucl: 14,
      lcl: 6,
      flags: [null, null, null, '2', '2,3'],
      divider: 3,
      phases: ['Baseline', 'New'],
    })
    expect(count(out, /class="c-out"/g)).toBe(2)
    expect(count(out, /class="c-point"/g)).toBe(3)
    expect(out).toContain('>2,3</text>')
    expect(out).toContain('class="c-divider"')
    expect(out).toContain('>Baseline</text>')
    expect(out).toContain('>New</text>')
  })

  it('keeps a control chart axis wide enough for yMin and yMax', () => {
    const ticks = (spec: object) => [...svg(spec).matchAll(/class="c-tick" x="\d+" y="[\d.]+" text-anchor="end"[^>]*>([^<]+)</g)].map((m) => Number(m[1]))
    const base = { type: 'control', title: 'I', y: [10, 11, 9], center: 10, ucl: 12, lcl: 8 }
    expect(Math.min(...ticks(base))).toBeGreaterThan(5)
    const wide = ticks({ ...base, yMin: 0, yMax: 20 })
    expect(Math.min(...wide)).toBeLessThanOrEqual(0)
    expect(Math.max(...wide)).toBeGreaterThanOrEqual(20)
  })

  it('draws a histogram with a normal curve, markers and a least x range', () => {
    const values = [9.6, 9.8, 9.9, 10, 10, 10.1, 10.2, 10.4]
    const out = svg({ type: 'histogram', title: 'T', values, normal: { mean: 10, sd: 0.25 }, markers: [{ value: 10, label: 'μ' }], xMin: 9, xMax: 11 })
    expect(out).toContain('class="c-curve"')
    expect(out).toContain('class="c-marker"')
    expect(out).toContain('>μ</text>')
    expect(out).toContain('>9.0</text>')
    expect(svg({ type: 'histogram', title: 'T', values, normal: true })).toContain('class="c-curve"')
  })

  it('shades the area under a normal curve and labels its probability', () => {
    const out = svg({ type: 'curve', title: 'T', mean: 0, sd: 1, from: -1, to: 1 })
    expect(out).toContain('class="c-area"')
    expect(out).toContain('>68.27%</text>')
    expect(count(out, /class="c-bound"/g)).toBe(2)
    expect(out).toContain('Density')
    expect(svg({ type: 'curve', title: 'T', mean: 0, sd: 1, from: 1.96 })).toContain('>2.50%</text>')
    expect(svg({ type: 'curve', title: 'T', mean: 0, sd: 1, to: -6 })).toContain('>&lt;0.01%</text>')
    expect(svg({ type: 'curve', title: 'T', mean: 10, sd: 2 }, 'es')).toContain('Densidad')
  })

  it('draws from an object, and can point to a description', () => {
    const { svg: out } = drawChart({ type: 'run', title: 'T', y: [1, 2] }, 'en', 'c9', { describedBy: 'summary-1' })
    expect(out).toContain('aria-labelledby="c9" aria-describedby="summary-1"')
  })

  it('explains what is wrong with the newer fields', () => {
    const fails = (spec: object, message: string) => expect(() => svg(spec)).toThrow(message)
    const control = { type: 'control', title: 'T', y: [1, 2, 3], center: 2 }
    fails({ ...control, flags: ['1'] }, '"flags" must be a list of 3 labels or nulls')
    fails({ ...control, divider: 3 }, '"divider" must be a whole number from 1 to 2')
    fails({ ...control, phases: ['A', 'B'] }, '"phases" needs a "divider"')
    fails({ ...control, yMin: 5, yMax: 1 }, '"yMin" must be less than "yMax"')
    fails({ type: 'histogram', title: 'T', values: [1, 2], normal: { mean: 1 } }, '"normal" needs a "mean" and a positive "sd"')
    fails({ type: 'curve', title: 'T', mean: 0, sd: 0 }, '"sd" must be a number more than zero')
    fails({ type: 'curve', title: 'T', sd: 1 }, '"mean" is required')
    fails({ type: 'curve', title: 'T', mean: 0, sd: 1, from: 2, to: 1 }, '"from" must not be more than "to"')
  })
})

describe('buildSite', () => {
  const sources: ArticleSource[] = [
    { lang: 'en', id: 'what-is-spc', text: `${front({ title: 'SPC explained', slug: 'what-is-spc', category: 'spc', tools: '', related: 'xbar-r-chart' })}Intro.\n\n## Frequently asked questions\n\n### Is it hard?\n\nNo.` },
    { lang: 'es', id: 'what-is-spc', text: `${front({ title: 'CEP explicado', slug: 'que-es-cep', category: 'spc', tools: '', related: 'xbar-r-chart' })}Intro. [Gráfica](learn:xbar-r-chart)` },
    { lang: 'en', id: 'xbar-r-chart', text: `${front({})}See [SPC](learn:what-is-spc).` },
    { lang: 'es', id: 'xbar-r-chart', text: `${front({ slug: 'grafica-xbarra-r', title: 'Gráfica Xbarra-R' })}Mira [CEP](learn:what-is-spc).` },
  ]
  const site = buildSite(sources, '/assets/learn.css', '2026-12-02')
  const file = (name: string) => site.files.find((f) => f.fileName === name)?.source ?? ''

  it('writes a page per article and language, the hubs, 404, sitemap and robots.txt', () => {
    expect(site.problems).toEqual([])
    expect(site.files.map((f) => f.fileName).sort()).toEqual([
      '404.html',
      'es/aprende/grafica-xbarra-r/index.html',
      'es/aprende/index.html',
      'es/aprende/que-es-cep/index.html',
      'learn/index.html',
      'learn/what-is-spc/index.html',
      'learn/xbar-r-chart/index.html',
      'robots.txt',
      'sitemap.xml',
    ])
  })

  it('ends every page with the licenses and a disclaimer, in its language', () => {
    expect(file('learn/xbar-r-chart/index.html')).toContain('<a href="/licenses/">Open-source licenses</a>')
    expect(file('learn/xbar-r-chart/index.html')).toContain('not professional advice')
    expect(file('es/aprende/index.html')).toContain('<a href="/licenses/">Licencias de código abierto</a>')
    expect(file('es/aprende/index.html')).toContain('sin garantía')
  })

  it('links each page to its translation and to articles in its own language', () => {
    const es = file('es/aprende/grafica-xbarra-r/index.html')
    expect(es).toContain('<html lang="es">')
    expect(es).toContain('<link rel="canonical" href="https://statlab.cc/es/aprende/grafica-xbarra-r/">')
    expect(es).toContain('hreflang="en" href="https://statlab.cc/learn/xbar-r-chart/"')
    expect(es).toContain('hreflang="x-default" href="https://statlab.cc/learn/xbar-r-chart/"')
    expect(es).toContain('<a href="/es/aprende/que-es-cep/">CEP</a>')
    expect(es).toContain('href="/learn/xbar-r-chart/" hreflang="en" lang="en">English</a>')
  })

  it('shows where each tool is in the menus and whether it works yet', () => {
    const en = file('learn/xbar-r-chart/index.html')
    expect(en).toContain('Stat › Control Charts › Variables charts for subgroups › Xbar-R chart')
    expect(en).toContain('Available now')
    expect(file('es/aprende/grafica-xbarra-r/index.html')).toContain('Disponible')
    // A tool still to be built names its phase (the scatterplot until it is built).
    const planned = buildSite(
      [
        { lang: 'en', id: 'scatterplot', text: `${front({ slug: 'scatterplot', tools: 'graph.scatterplot' })}Body.` },
        { lang: 'es', id: 'scatterplot', text: `${front({ slug: 'grafica-de-dispersion', tools: 'graph.scatterplot' })}Cuerpo.` },
      ],
      '/c.css',
      '2026-12-02',
    )
    const page = (name: string) => planned.files.find((f) => f.fileName === name)?.source ?? ''
    expect(page('learn/scatterplot/index.html')).toContain('Coming in phase P1')
    expect(page('es/aprende/grafica-de-dispersion/index.html')).toContain('Llega en la fase P1')
    expect(file('learn/what-is-spc/index.html')).not.toContain('class="toolbox"')
  })

  it('describes each page for search engines', () => {
    const page = file('learn/what-is-spc/index.html')
    const data = [...page.matchAll(/<script type="application\/ld\+json">(.*?)<\/script>/g)].map((m) => JSON.parse(m[1]))
    expect(data.map((d) => d['@type'])).toEqual(['Article', 'BreadcrumbList', 'FAQPage'])
    expect(data[2].mainEntity[0]).toEqual({ '@type': 'Question', name: 'Is it hard?', acceptedAnswer: { '@type': 'Answer', text: 'No.' } })
    expect(page).toContain('<title>SPC explained | StatLab</title>')
    expect(page).toContain('<meta property="og:type" content="article">')
  })

  it('lists every page in the sitemap with its translations', () => {
    const xml = file('sitemap.xml')
    expect(xml).toContain('<loc>https://statlab.cc/es/aprende/que-es-cep/</loc><lastmod>2026-12-02</lastmod>')
    expect(xml.match(/<url>/g)).toHaveLength(7)
    expect(file('robots.txt')).toContain('Sitemap: https://statlab.cc/sitemap.xml')
  })

  it('loads the demo script only on pages with a demo', () => {
    const demo = '```demo\n{"type": "normal-area", "title": "Area"}\n```'
    const withDemo = buildSite([...sources.slice(0, 2), { ...sources[2], text: `${sources[2].text}\n\n${demo}` }, sources[3]], '/c.css', '2026-12-02', '/assets/learn-demos.js')
    expect(withDemo.problems).toEqual([])
    const page = (name: string) => withDemo.files.find((f) => f.fileName === name)?.source ?? ''
    expect(page('learn/xbar-r-chart/index.html')).toContain('<script type="module" src="/assets/learn-demos.js"></script>')
    expect(page('learn/xbar-r-chart/index.html')).toContain('<figure class="demo demo--normal-area"')
    expect(page('learn/what-is-spc/index.html')).not.toContain('learn-demos')
    expect(page('es/aprende/grafica-xbarra-r/index.html')).not.toContain('learn-demos')
  })

  it('reports what keeps the site from building', () => {
    const broken = buildSite([...sources.slice(0, 3), { lang: 'es', id: 'xbar-r-chart', text: `${front({ slug: 'g' })}[x](learn:nope)` }], '/c.css', '2026-12-02')
    expect(broken.problems).toEqual(['es/xbar-r-chart: link to unknown article "nope"'])
  })
})
