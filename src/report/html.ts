// The report as one self-contained web page: the preview in the Report dialog, the page it prints,
// and the HTML download. Graphs are inline SVG in fixed colors; nothing loads from the network.
import { drawingToSvg, FONT_FAMILY, PRINT_PALETTE } from '../charts/shapes'
import { translate } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { Block, ReportDoc, TableData } from './document'

const escape = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

/** A string for CSS `content`, quoted and escaped. */
const cssString = (text: string) => `"${text.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, ' ')}"`

/** "Page {page} of {pages}" as CSS content with page counters. */
export function pageCounter(template: string): string {
  return template
    .split(/(\{page\}|\{pages\})/)
    .filter(Boolean)
    .map((part) => (part === '{page}' ? 'counter(page)' : part === '{pages}' ? 'counter(pages)' : cssString(part)))
    .join(' ')
}

function tableHtml(table: TableData, note?: string): string {
  const cell = (tag: 'th' | 'td', text: string, i: number) => `<${tag}${table.numeric[i] ? ' class="num"' : ''}>${escape(text)}</${tag}>`
  return [
    '<div class="table">',
    '<table>',
    `<thead><tr>${table.head.map((text, i) => cell('th', text, i)).join('')}</tr></thead>`,
    `<tbody>${table.rows.map((row) => `<tr>${row.map((text, i) => cell('td', text, i)).join('')}</tr>`).join('')}</tbody>`,
    '</table>',
    '</div>',
    note ? `<p class="meta">${escape(note)}</p>` : '',
  ].join('')
}

function blockHtml(block: Block): string {
  switch (block.kind) {
    case 'title':
      return `<h1>${escape(block.text)}</h1>`
    case 'heading':
      return `<h${block.level}>${escape(block.text)}</h${block.level}>`
    case 'meta':
      return `<p class="meta">${escape(block.text)}</p>`
    case 'paragraph':
      return `<p>${escape(block.text)}</p>`
    case 'table':
      return tableHtml(block.table, block.note)
    case 'drawing':
      return `<figure class="graph">${drawingToSvg(block.drawing, PRINT_PALETTE)}</figure>`
    case 'code':
      return `<pre><code>${escape(block.text)}</code></pre>`
    case 'link':
      return `<p>${escape(block.lead)} <a href="${escape(block.url)}" target="_blank" rel="noopener">${escape(block.text)}</a></p>`
  }
}

const PAGE = { letter: { size: 'letter', width: '8.5in' }, a4: { size: 'A4', width: '210mm' } } as const

function style(doc: ReportDoc, paper: 'letter' | 'a4'): string {
  const page = translate(ui.reportPage, doc.lang)
  return `
@page {
  size: ${PAGE[paper].size};
  margin: 0.75in 0.7in 0.8in;
  @bottom-left { content: ${cssString(doc.footer)}; font: 8pt ${FONT_FAMILY}; color: #57606b; }
  @bottom-right { content: ${pageCounter(page)}; font: 8pt ${FONT_FAMILY}; color: #57606b; }
}
:root { color-scheme: light; }
* { box-sizing: border-box; }
html { background: #e9ecef; }
body {
  margin: 0 auto;
  padding: 0.75in 0.7in;
  max-width: ${PAGE[paper].width};
  min-height: 100vh;
  background: #fff;
  color: #1b1f24;
  font: 10.5pt/1.45 ${FONT_FAMILY};
  overflow-wrap: break-word;
}
h1 { font-size: 20pt; line-height: 1.2; margin: 0 0 0.5em; }
h2 { font-size: 14pt; margin: 1.6em 0 0.3em; break-after: avoid; }
h3 { font-size: 11.5pt; margin: 1.1em 0 0.25em; break-after: avoid; }
p { margin: 0 0 0.6em; white-space: pre-line; }
.meta { color: #57606b; font-size: 8.5pt; }
a { color: #1f4fbf; }
.table { overflow-x: auto; margin: 0.5em 0 0.8em; }
table { border-collapse: collapse; font-size: 9pt; font-variant-numeric: tabular-nums; }
th, td { padding: 3px 8px; border-bottom: 1px solid #d9dde2; text-align: left; white-space: nowrap; vertical-align: top; }
th { background: #f0f2f4; font-weight: 600; border-bottom-color: #b8bec7; }
.num { text-align: right; }
thead { display: table-header-group; }
tr { break-inside: avoid; }
.graph { margin: 0.6em 0 0.9em; break-inside: avoid; }
.graph svg { display: block; max-width: 100%; height: auto; }
pre { background: #f5f6f7; border: 1px solid #e1e4e8; border-radius: 4px; padding: 8px 10px; font-size: 8pt; line-height: 1.35; white-space: pre-wrap; overflow-wrap: anywhere; }
.empty { color: #57606b; font-style: italic; }
@media (max-width: 640px) { body { padding: 20px 16px; } }
@media print {
  html { background: none; }
  body { padding: 0; max-width: none; min-height: 0; }
  .table { overflow: visible; }
  a { color: inherit; }
}`
}

/** The whole report as a standalone HTML page sized for the paper. */
export function reportHtml(doc: ReportDoc, paper: 'letter' | 'a4', empty?: string): string {
  const body = doc.blocks.length > 1 || !empty ? doc.blocks.map(blockHtml).join('\n') : `<p class="empty">${escape(empty)}</p>`
  return [
    '<!doctype html>',
    `<html lang="${doc.lang}">`,
    '<head>',
    '<meta charset="utf-8">',
    '<meta name="viewport" content="width=device-width, initial-scale=1">',
    '<meta name="generator" content="StatLab">',
    `<title>${escape(doc.title)}</title>`,
    `<style>${style(doc, paper)}</style>`,
    '</head>',
    '<body>',
    body,
    '</body>',
    '</html>',
    '',
  ].join('\n')
}
