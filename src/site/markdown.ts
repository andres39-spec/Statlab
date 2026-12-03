// Turns an article's Markdown into HTML: learn: and app: links, ```formula, ```chart, ```demo,
// ```constants and ```glossary blocks, heading anchors, scrollable tables, and the FAQ that search engines read as structured data.
import { Marked, type Token, type Tokens } from 'marked'
import type { Lang } from '../i18n/i18n'
import { ChartError, renderChart } from './charts.ts'
import { DemoError, renderDemo } from './demos.ts'
import { ReferenceBlockError, renderConstants, renderGlossary } from './reference.ts'

export interface Faq {
  question: string
  answer: string
}

export interface RenderedArticle {
  html: string
  faq: Faq[]
  /** Article ids linked with learn:, in order of first use. */
  links: string[]
  /** Broken links and charts, one line each; the page still renders without them. */
  problems: string[]
  /** How many interactive demos the page has (the page loads their script only when it has one). */
  demos: number
}

export interface RenderOptions {
  lang: Lang
  /** The page address of an article id in this language, or undefined if there is none. */
  resolve: (id: string) => string | undefined
  /** An article's short title in this language, for links that name it. */
  titleOf?: (id: string) => string | undefined
}

const FAQ_HEADINGS = /^(frequently asked questions|preguntas frecuentes)$/i

export const escapeHtml = (text: string) =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

/** "Cómo funciona" → "como-funciona". */
export const anchorFor = (text: string) =>
  text
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/<[^>]*>/g, '')
    .replace(/&[a-z]+;|&#\d+;/g, '')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '') || 'section'

const textOf = (html: string) =>
  html
    .replace(/<\/?(p|li|ul|ol|br|div|h\d|tr|td|th|table|thead|tbody|blockquote|pre|figure|figcaption)\b[^>]*>/g, ' ')
    .replace(/<[^>]*>/g, '')
    .replace(/&nbsp;/g, ' ')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&amp;/g, '&')
    .replace(/\s+/g, ' ')
    .trim()

/** Renders an article, listing its broken links and charts in `problems`. */
export function renderArticle(markdown: string, options: RenderOptions): RenderedArticle {
  const problems: string[] = []
  const links: string[] = []
  const anchors = new Map<string, number>()
  let charts = 0
  let demoBlocks = 0
  let demos = 0

  const marked = new Marked({
    gfm: true,
    renderer: {
      code({ text, lang }: Tokens.Code) {
        if (lang === 'formula') return `<div class="formula"><code>${escapeHtml(text)}</code></div>\n`
        if (lang === 'chart') {
          charts++
          try {
            const { svg, title } = renderChart(text, options.lang, `chart-${charts}`)
            return `<figure class="chart">${svg}<figcaption>${escapeHtml(title)}</figcaption></figure>\n`
          } catch (error) {
            if (!(error instanceof ChartError)) throw error
            problems.push(`chart ${charts}: ${error.message}`)
            return ''
          }
        }
        if (lang === 'demo') {
          demoBlocks++
          try {
            const { html } = renderDemo(text, options.lang, `demo-${demoBlocks}`)
            demos++
            return html
          } catch (error) {
            if (!(error instanceof DemoError)) throw error
            problems.push(`demo ${demoBlocks}: ${error.message}`)
            return ''
          }
        }
        if (lang === 'constants' || lang === 'glossary') {
          try {
            return lang === 'constants' ? renderConstants(text, options.lang) : renderGlossary(text, options.lang, options.resolve, options.titleOf)
          } catch (error) {
            if (!(error instanceof ReferenceBlockError)) throw error
            problems.push(error.message)
            return ''
          }
        }
        return `<pre><code>${escapeHtml(text)}</code></pre>\n`
      },
      link({ href, title, tokens }: Tokens.Link) {
        const inner = this.parser.parseInline(tokens)
        let target = href
        if (href.startsWith('learn:')) {
          const [id, hash] = href.slice('learn:'.length).split('#')
          const path = options.resolve(id)
          if (!path) problems.push(`link to unknown article "${id}"`)
          else if (!links.includes(id)) links.push(id)
          target = `${path ?? '#'}${hash ? `#${hash}` : ''}`
        } else if (href === 'app:' || href.startsWith('app:')) {
          target = '/'
        } else if (!/^(https?:|mailto:|#)/.test(href)) {
          problems.push(`link "${href}" must be learn:<id>, app:, https:// or #anchor`)
        }
        const external = /^https?:/.test(target)
        return `<a href="${escapeHtml(target)}"${title ? ` title="${escapeHtml(title)}"` : ''}${external ? ' rel="noopener"' : ''}>${inner}</a>`
      },
      heading({ tokens, depth }: Tokens.Heading) {
        const inner = this.parser.parseInline(tokens)
        if (depth === 1) problems.push('use ## and ### headings; the title is the page\'s only #')
        const base = anchorFor(inner)
        const seen = anchors.get(base) ?? 0
        anchors.set(base, seen + 1)
        const id = seen ? `${base}-${seen + 1}` : base
        return `<h${depth} id="${id}">${inner}</h${depth}>\n`
      },
      table(token: Tokens.Table) {
        const head = token.header.map((cell) => `<th${cell.align ? ` style="text-align:${cell.align}"` : ''}>${this.parser.parseInline(cell.tokens)}</th>`).join('')
        const rows = token.rows
          .map((row) => `<tr>${row.map((cell) => `<td${cell.align ? ` style="text-align:${cell.align}"` : ''}>${this.parser.parseInline(cell.tokens)}</td>`).join('')}</tr>`)
          .join('\n')
        return `<div class="table-wrap"><table>\n<thead><tr>${head}</tr></thead>\n<tbody>\n${rows}\n</tbody>\n</table></div>\n`
      },
    },
  })

  const tokens = marked.lexer(markdown)
  const html = marked.parser(tokens)
  const faq = extractFaq(tokens, marked)
  return { html, faq, links, problems: [...new Set(problems)], demos }
}

/** The questions (### headings) under the FAQ heading, each with its answer as plain text. */
function extractFaq(tokens: Token[], marked: Marked): Faq[] {
  const start = tokens.findIndex((t) => t.type === 'heading' && (t as Tokens.Heading).depth === 2 && FAQ_HEADINGS.test((t as Tokens.Heading).text.trim()))
  if (start < 0) return []
  const faq: Faq[] = []
  let current: { question: string; body: Token[] } | null = null
  const flush = () => {
    if (current) {
      const answer = textOf(marked.parser(current.body))
      if (answer) faq.push({ question: textOf(marked.parseInline(current.question) as string), answer })
    }
  }
  for (const token of tokens.slice(start + 1)) {
    if (token.type === 'heading') {
      const heading = token as Tokens.Heading
      if (heading.depth <= 2) break
      if (heading.depth === 3) {
        flush()
        current = { question: heading.text, body: [] }
        continue
      }
    }
    current?.body.push(token)
  }
  flush()
  return faq
}
