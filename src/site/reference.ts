// The Learn reference pages' generated parts: the table of control chart constants (```constants
// blocks) and the bilingual glossary (```glossary blocks), both built from data rather than typed,
// so they always match what StatLab computes and says.
import references from '../analyses/references/control-charts.json' with { type: 'json' }
import { translate, type Lang } from '../i18n/i18n.ts'
import { GLOSSARY } from './glossary.ts'
import { anchorFor, escapeHtml as esc } from './markdown.ts'

export class ReferenceBlockError extends Error {}

export interface ControlConstants {
  n: number
  A2: number
  A3: number
  c4: number
  B3: number
  B4: number
  d2: number
  d3: number
  D3: number
  D4: number
  E2: number
}

/** The sizes with exact d2, d3 and c4 (mpmath, scripts/references/controlCharts.py) that the table offers. */
const MIN_N = 2
const MAX_N = 50

/**
 * The constants for subgroups of n values, from the exact d2 (the mean of the range of n standard
 * normal values), d3 (its standard deviation) and c4 (the mean of the sample standard deviation).
 */
export function controlConstants(n: number): ControlConstants {
  const exact = (references.constants as Record<string, { d2: number; d3: number; c4: number }>)[String(n)]
  if (!exact) throw new ReferenceBlockError(`no constants for n = ${n}`)
  const { d2, d3, c4 } = exact
  const root = Math.sqrt(n)
  const s = (3 * Math.sqrt(1 - c4 * c4)) / c4
  return {
    n,
    A2: 3 / (d2 * root),
    A3: 3 / (c4 * root),
    c4,
    B3: Math.max(0, 1 - s),
    B4: 1 + s,
    d2,
    d3,
    D3: Math.max(0, 1 - (3 * d3) / d2),
    D4: 1 + (3 * d3) / d2,
    E2: 3 / d2,
  }
}

const COLUMNS: { key: keyof ControlConstants; head: string }[] = [
  { key: 'A2', head: 'A₂' },
  { key: 'A3', head: 'A₃' },
  { key: 'c4', head: 'c₄' },
  { key: 'B3', head: 'B₃' },
  { key: 'B4', head: 'B₄' },
  { key: 'd2', head: 'd₂' },
  { key: 'd3', head: 'd₃' },
  { key: 'D3', head: 'D₃' },
  { key: 'D4', head: 'D₄' },
  { key: 'E2', head: 'E₂' },
]

const CAPTION = { en: 'Control chart constants for subgroups of n values', es: 'Constantes de las gráficas de control para subgrupos de n valores' }

/** A ```constants block: {"from": 2, "to": 25} gives a row for each n from 2 to 25. */
export function renderConstants(json: string, lang: Lang): string {
  let options: unknown
  try {
    options = JSON.parse(json)
  } catch {
    throw new ReferenceBlockError('constants: not valid JSON')
  }
  const { from, to } = (options ?? {}) as { from?: unknown; to?: unknown }
  const size = (value: unknown) => Number.isInteger(value) && (value as number) >= MIN_N && (value as number) <= MAX_N
  if (!size(from) || !size(to) || (from as number) > (to as number)) throw new ReferenceBlockError(`constants: "from" and "to" must be whole numbers from ${MIN_N} to ${MAX_N}, "from" first`)
  const rows: string[] = []
  for (let n = from as number; n <= (to as number); n++) {
    const row = controlConstants(n)
    // Four decimals, and 0 for a lower factor that is 0 by definition.
    rows.push(`<tr><th scope="row">${n}</th>${COLUMNS.map(({ key }) => `<td>${row[key] === 0 ? '0' : row[key].toFixed(4)}</td>`).join('')}</tr>`)
  }
  const head = `<tr><th scope="col">n</th>${COLUMNS.map(({ head }) => `<th scope="col">${head}</th>`).join('')}</tr>`
  return `<div class="table-wrap"><table class="constants">\n<caption>${esc(translate(CAPTION, lang))}</caption>\n<thead>${head}</thead>\n<tbody>\n${rows.join('\n')}\n</tbody>\n</table></div>\n`
}

const MORE = { en: 'More: {title}', es: 'Más: {title}' }
const capitalize = (text: string) => text.charAt(0).toLocaleUpperCase() + text.slice(1)

/**
 * A ```glossary block: every term of the glossary in alphabetical order, with its name in the other
 * language and a link to the article that explains it. `resolve` gives an article's address and
 * title in this language.
 */
export function renderGlossary(_json: string, lang: Lang, resolve: (id: string) => string | undefined, titleOf: (id: string) => string | undefined = () => undefined): string {
  const other: Lang = lang === 'en' ? 'es' : 'en'
  const collator = new Intl.Collator(lang, { sensitivity: 'base', numeric: true })
  const entries = [...GLOSSARY].sort((a, b) => collator.compare(a.term[lang], b.term[lang]))
  const anchors = new Set<string>()
  const items = entries.map((entry) => {
    const term = capitalize(entry.term[lang])
    let id = anchorFor(term)
    while (anchors.has(id)) id = `${id}-2`
    anchors.add(id)
    const path = resolve(entry.article)
    if (!path) throw new ReferenceBlockError(`glossary: "${term}" links to unknown article "${entry.article}"`)
    const title = titleOf(entry.article)
    const text = capitalize(translate(entry.text, lang, entry.vars))
    const otherTerm = capitalize(entry.term[other])
    const alias = otherTerm === term ? '' : ` <span class="glossary__other" lang="${other}">${esc(otherTerm)}</span>`
    const link = `<a href="${esc(path)}">${esc(title ? translate(MORE, lang, { title }) : entry.article)}</a>`
    return `<dt id="${id}">${esc(term)}${alias}</dt>\n<dd><p>${esc(text)} ${link}</p></dd>`
  })
  return `<dl class="glossary">\n${items.join('\n')}\n</dl>\n`
}
