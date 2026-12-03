// The Learn articles (content/learn/{en,es}/<id>.md): reading their front matter, and checking
// the whole set before the build turns it into pages. Format: content/learn/README.md.
import { allLeaves } from '../app/menus.ts'
import type { Lang, Localized } from '../i18n/i18n'

export const SITE = 'https://statlab.cc'
export const ARTICLE_LANGS: readonly Lang[] = ['en', 'es']

/** Categories in the order the Learn hub lists them. */
export const CATEGORIES = {
  spc: { en: 'Statistical process control', es: 'Control estadístico de procesos' },
  'control-charts': { en: 'Control charts', es: 'Gráficas de control' },
  capability: { en: 'Process capability', es: 'Capacidad de proceso' },
  msa: { en: 'Measurement systems', es: 'Sistemas de medición' },
  'quality-tools': { en: 'Quality tools', es: 'Herramientas de calidad' },
  'dominant-cause': { en: 'Dominant-cause search', es: 'Búsqueda de la causa dominante' },
  improvement: { en: 'Improvement methods', es: 'Métodos de mejora' },
  'basic-statistics': { en: 'Basic statistics', es: 'Estadística básica' },
  'hypothesis-tests': { en: 'Hypothesis tests', es: 'Pruebas de hipótesis' },
  anova: { en: 'ANOVA', es: 'ANOVA' },
  regression: { en: 'Regression', es: 'Regresión' },
  doe: { en: 'Design of experiments', es: 'Diseño de experimentos' },
  power: { en: 'Power and sample size', es: 'Potencia y tamaño de muestra' },
  reliability: { en: 'Reliability and survival', es: 'Confiabilidad y supervivencia' },
  'time-series': { en: 'Time series', es: 'Series de tiempo' },
  multivariate: { en: 'Multivariate analysis', es: 'Análisis multivariado' },
  predictive: { en: 'Predictive analytics', es: 'Analítica predictiva' },
  graphs: { en: 'Graphs', es: 'Gráficas' },
  data: { en: 'Data and calculations', es: 'Datos y cálculos' },
  reference: { en: 'Reference: formulas, constants and glossary', es: 'Referencia: fórmulas, constantes y glosario' },
} satisfies Record<string, Localized>

export type Category = keyof typeof CATEGORIES
const isCategory = (value: string): value is Category => Object.hasOwn(CATEGORIES, value)

export interface Article {
  id: string
  lang: Lang
  title: string
  description: string
  slug: string
  category: Category
  /** Dotted menu ids of the tools the article covers. */
  tools: string[]
  /** Ids of related articles. */
  related: string[]
  /** YYYY-MM-DD */
  updated: string
  /** Markdown after the front matter. */
  body: string
}

export class ArticleError extends Error {}

const KEYS = ['title', 'description', 'slug', 'category', 'tools', 'related', 'updated'] as const
const ID = /^[a-z0-9]+(-[a-z0-9]+)*$/
const list = (value: string) =>
  value
    .split(',')
    .map((item) => item.trim())
    .filter(Boolean)

/** Reads one article file. Throws ArticleError naming the file when its front matter is wrong. */
export function parseArticle(id: string, lang: Lang, text: string): Article {
  const where = `content/learn/${lang}/${id}.md`
  const normalized = text.replace(/^﻿/, '').replace(/\r\n?/g, '\n')
  const match = /^---\n([\s\S]*?)\n---\n?/.exec(normalized)
  if (!match) throw new ArticleError(`${where}: missing front matter between --- lines`)
  const data: Record<string, string> = {}
  for (const line of match[1].split('\n')) {
    if (!line.trim()) continue
    const field = /^([a-z]+):(.*)$/.exec(line)
    if (!field) throw new ArticleError(`${where}: front matter line is not "key: value": ${line}`)
    data[field[1]] = field[2].trim()
  }
  for (const key of KEYS) {
    if (!(key in data)) throw new ArticleError(`${where}: front matter is missing "${key}"`)
  }
  for (const key of ['title', 'description', 'slug', 'category', 'updated'] as const) {
    if (!data[key]) throw new ArticleError(`${where}: "${key}" is empty`)
  }
  if (!ID.test(id)) throw new ArticleError(`${where}: the file name must be lowercase words and hyphens`)
  if (!ID.test(data.slug)) throw new ArticleError(`${where}: slug "${data.slug}" must be lowercase letters, digits and hyphens`)
  if (!isCategory(data.category)) throw new ArticleError(`${where}: unknown category "${data.category}"`)
  if (!/^\d{4}-\d{2}-\d{2}$/.test(data.updated)) throw new ArticleError(`${where}: "updated" must be YYYY-MM-DD`)
  return {
    id,
    lang,
    title: data.title,
    description: data.description,
    slug: data.slug,
    category: data.category,
    tools: list(data.tools),
    related: list(data.related),
    updated: data.updated,
    body: normalized.slice(match[0].length).trim(),
  }
}

/** Where the app links to read about a tool. */
export interface ToolLink {
  path: string
  title: string
}
export type ToolLinks = Record<string, Partial<Record<Lang, ToolLink>>>

/** What the file for AI assistants says about a tool: its article and the article's description. */
export interface ToolSummary extends ToolLink {
  description: string
}
export type ToolSummaries = Record<string, Partial<Record<Lang, ToolSummary>>>

/** For each menu tool, in each language, something about the article that covers it most closely: the one listing the fewest tools. */
function byTool<T>(articles: readonly Article[], pick: (article: Article) => T): Record<string, Partial<Record<Lang, T>>> {
  const out: Record<string, Partial<Record<Lang, T>>> = {}
  const closest = [...articles].sort((p, q) => p.tools.length - q.tools.length || p.id.localeCompare(q.id))
  for (const article of closest) {
    for (const tool of article.tools) {
      const forTool = (out[tool] ??= {})
      forTool[article.lang] ??= pick(article)
    }
  }
  return out
}

/** For each menu tool, in each language, the article that covers it most closely. */
export const toolLinks = (articles: readonly Article[]): ToolLinks => byTool(articles, (article) => ({ path: articlePath(article), title: article.title }))

/** The same articles with their descriptions, for the file for AI assistants. */
export const toolSummaries = (articles: readonly Article[]): ToolSummaries =>
  byTool(articles, (article) => ({ path: articlePath(article), title: article.title, description: article.description }))

export const hubPath = (lang: Lang) => (lang === 'en' ? '/learn/' : '/es/aprende/')
export const articlePath = (article: Pick<Article, 'lang' | 'slug'>) => `${hubPath(article.lang)}${article.slug}/`

/** All articles, in both languages, checked against each other and the menus. */
export interface Library {
  articles: readonly Article[]
  get(id: string, lang: Lang): Article | undefined
  /** One language's articles in hub order: by category, topic guides first, then by title. */
  inLang(lang: Lang): Article[]
}

const MENU_IDS = new Set([...allLeaves()].map(([id]) => id))

/** Every problem with the set, one line each. An empty list means the set can be built. */
export function checkArticles(articles: readonly Article[]): string[] {
  const problems: string[] = []
  const byKey = new Map(articles.map((a) => [`${a.lang}/${a.id}`, a]))
  const ids = new Set(articles.map((a) => a.id))
  for (const id of ids) {
    for (const lang of ARTICLE_LANGS) if (!byKey.has(`${lang}/${id}`)) problems.push(`${id}: missing the ${lang} version`)
    const en = byKey.get(`en/${id}`)
    const es = byKey.get(`es/${id}`)
    if (en && es) {
      if (en.category !== es.category) problems.push(`${id}: the category differs between languages`)
      if ([...en.tools].sort().join() !== [...es.tools].sort().join()) problems.push(`${id}: the tools differ between languages`)
    }
  }
  for (const lang of ARTICLE_LANGS) {
    const seen = new Map<string, string>()
    for (const a of articles.filter((x) => x.lang === lang)) {
      const other = seen.get(a.slug)
      if (other) problems.push(`${lang}/${a.id}: slug "${a.slug}" is also used by ${other}`)
      seen.set(a.slug, a.id)
    }
  }
  for (const a of articles) {
    const where = `${a.lang}/${a.id}`
    for (const tool of a.tools) if (!MENU_IDS.has(tool)) problems.push(`${where}: unknown tool "${tool}"`)
    for (const id of a.related) {
      if (id === a.id) problems.push(`${where}: lists itself as related`)
      else if (!ids.has(id)) problems.push(`${where}: related article "${id}" does not exist`)
    }
  }
  return problems
}

export function createLibrary(articles: readonly Article[]): Library {
  const byKey = new Map(articles.map((a) => [`${a.lang}/${a.id}`, a]))
  const order = Object.keys(CATEGORIES)
  return {
    articles,
    get: (id, lang) => byKey.get(`${lang}/${id}`),
    inLang: (lang) =>
      articles
        .filter((a) => a.lang === lang)
        .sort(
          (p, q) =>
            order.indexOf(p.category) - order.indexOf(q.category) ||
            Number(p.tools.length > 0) - Number(q.tools.length > 0) ||
            p.title.localeCompare(q.title, lang),
        ),
  }
}
