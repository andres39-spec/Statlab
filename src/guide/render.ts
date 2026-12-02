import { Marked } from 'marked'

export interface GuideSection {
  id: string
  title: string
}

/** Every id in the guide gets this prefix, so it cannot clash with the rest of the page. */
const PREFIX = 'guide-'
const EXPLICIT_ID = /\s*\{#([a-z0-9-]+)\}\s*$/

const escapeAttribute = (text: string) => text.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;')

/**
 * Render the guide's Markdown to HTML. Headings take the explicit id written after
 * them ("## Keyboard shortcuts {#shortcuts}"), so links and the Help menu reach the
 * same section in every language. Level-2 headings make up the table of contents.
 *
 * The Markdown is the guide bundled with the app, not user input, so the HTML can be
 * inserted as is.
 */
export function renderGuide(markdown: string): { html: string; sections: GuideSection[] } {
  const sections: GuideSection[] = []
  const marked = new Marked({ gfm: true })
  marked.use({
    renderer: {
      heading({ tokens, depth, text }) {
        const id = PREFIX + (EXPLICIT_ID.exec(text)?.[1] ?? text.toLowerCase().replace(/[^a-z0-9]+/g, '-'))
        const title = text.replace(EXPLICIT_ID, '')
        if (depth === 2) sections.push({ id, title })
        const inner = this.parser.parseInline(tokens).replace(EXPLICIT_ID, '')
        // tabindex lets the table of contents move keyboard focus to the section.
        return `<h${depth} id="${id}" tabindex="-1">${inner}</h${depth}>\n`
      },
      link({ href, tokens }) {
        const inner = this.parser.parseInline(tokens)
        if (href.startsWith('#')) return `<a href="#${PREFIX}${escapeAttribute(href.slice(1))}">${inner}</a>`
        return `<a href="${escapeAttribute(href)}" target="_blank" rel="noopener noreferrer">${inner}</a>`
      },
    },
  })
  const html = marked.parse(markdown, { async: false })
  return { html, sections }
}
