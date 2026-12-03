import { describe, expect, it } from 'vitest'
import type { Drawing } from '../charts/shapes'
import type { Block, ReportDoc, TableData } from './document'
import { pageCounter, reportHtml } from './html'
import { escapeMarkdown, reportMarkdown } from './markdown'
import { PAPER_SIZES, reportPdf, textWidth, winAnsi } from './pdf'
import { crc32, zip } from './zip'

const drawing: Drawing = {
  width: 400,
  height: 92,
  label: 'Bore: from 20.00 to 20.05 <mean 20.02>',
  fontSize: 13,
  shapes: [
    { kind: 'line', x1: 16, y1: 66, x2: 384, y2: 66, color: 'axis', width: 1 },
    { kind: 'rect', x: 100, y: 30, w: 120, h: 22, fill: 'boxFill', color: 'box', width: 1.5 },
    { kind: 'polygon', points: [[150, 35], [155, 41], [150, 47], [145, 41]], fill: 'mean', color: 'paper', width: 1 },
    { kind: 'text', x: 200, y: 84, text: '20.02', color: 'muted', anchor: 'middle' },
  ],
}

const table = (columns: number, rows: number): TableData => {
  const head = ['Variable', ...Array.from({ length: columns - 1 }, (_, i) => `Statistic ${i + 1}`)]
  return {
    head,
    rows: Array.from({ length: rows }, (_, r) => [`C${r + 1}`, ...Array.from({ length: columns - 1 }, (_, i) => (r * 1000 + i).toFixed(4))]),
    numeric: head.map((_, i) => i > 0),
    sheet: { columns: [] },
  }
}

const doc = (blocks: Block[], lang: 'en' | 'es' = 'en'): ReportDoc => ({ title: 'Bore study', lang, blocks, footer: 'Bore study · December 3, 2026' })

const sample = doc([
  { kind: 'title', text: 'Bore study' },
  { kind: 'paragraph', text: 'Line 4 <bores> & sleeves.\nSecond line.' },
  { kind: 'meta', text: 'Prepared by Ana' },
  { kind: 'heading', text: 'Descriptive statistics', level: 2 },
  { kind: 'table', table: table(3, 2), note: 'Two rows | shown' },
  { kind: 'drawing', drawing, parts: [drawing], name: '01-descriptive-statistics' },
  { kind: 'heading', text: 'What these results say', level: 3 },
  { kind: 'link', lead: 'Learn more:', text: 'Descriptive statistics', url: 'https://statlab.cc/learn/descriptive-statistics/' },
  { kind: 'code', text: 'import numpy as np\n```\nprint(1)', name: '01-descriptive-statistics' },
  { kind: 'meta', text: 'Made with StatLab' },
])

const ascii = (bytes: Uint8Array) => Array.from(bytes, (b) => String.fromCharCode(b)).join('')

describe('the HTML report', () => {
  it('is a standalone page with escaped text, the graph and the paper size', () => {
    const html = reportHtml(sample, 'a4')
    expect(html.startsWith('<!doctype html>\n<html lang="en">')).toBe(true)
    expect(html).toContain('<title>Bore study</title>')
    expect(html).toContain('<p>Line 4 &lt;bores&gt; &amp; sleeves.\nSecond line.</p>')
    expect(html).toContain('size: A4;')
    expect(html).toContain('<th class="num">Statistic 1</th>')
    expect(html).toContain('<td>C1</td><td class="num">0.0000</td>')
    expect(html).toContain('<svg xmlns="http://www.w3.org/2000/svg"')
    expect(html).toContain('fill="#e3eafa"')
    expect(html).toContain('<a href="https://statlab.cc/learn/descriptive-statistics/" target="_blank" rel="noopener">')
    expect(html).not.toMatch(/<script|https?:\/\/(?!statlab\.cc|www\.w3\.org)/)
    expect(reportHtml(sample, 'letter')).toContain('size: letter;')
  })

  it('numbers printed pages in the report’s language', () => {
    expect(pageCounter('Página {page} de {pages}')).toBe('"Página " counter(page) " de " counter(pages)')
    expect(reportHtml(doc([{ kind: 'meta', text: 'x' }], 'es'), 'a4')).toContain('@bottom-right { content: "Página " counter(page) " de " counter(pages)')
  })

  it('says so when nothing is ticked', () => {
    expect(reportHtml(doc([{ kind: 'meta', text: 'Made with StatLab' }]), 'a4', 'Nothing is ticked.')).toContain('<p class="empty">Nothing is ticked.</p>')
  })
})

describe('the Markdown report', () => {
  it('keeps text literal', () => {
    expect(escapeMarkdown('a*b_c [x](y) <i> | ~')).toBe('a\\*b\\_c \\[x\\](y) \\<i\\> \\| \\~')
    expect(escapeMarkdown('# not a heading\n- not a list\n1. not a list\n---')).toBe('\\# not a heading\n\\- not a list\n1\\. not a list\n\\---')
  })

  it('writes headings, GFM tables, graphs, fenced code and links', () => {
    const md = reportMarkdown(sample, 'files')
    expect(md).toContain('# Bore study\n\n')
    expect(md).toContain('Line 4 \\<bores\\> & sleeves.  \nSecond line.')
    expect(md).toContain('| Variable | Statistic 1 | Statistic 2 |\n| :--- | ---: | ---: |\n| C1 | 0.0000 | 1.0000 |')
    expect(md).toContain('*Two rows \\| shown*')
    expect(md).toContain('![Bore: from 20.00 to 20.05 \\<mean 20.02\\>](graphs/01-descriptive-statistics.svg)')
    expect(md).toContain('````python\nimport numpy as np\n```\nprint(1)\n````')
    expect(md).toContain('Learn more: [Descriptive statistics](<https://statlab.cc/learn/descriptive-statistics/>)')
    const inline = reportMarkdown(sample, 'inline')
    const uri = inline.match(/\]\(data:image\/svg\+xml;base64,([A-Za-z0-9+/=]+)\)/)
    expect(uri).not.toBeNull()
    expect(new TextDecoder().decode(Uint8Array.from(atob(uri![1]), (c) => c.charCodeAt(0)))).toContain('<title>Bore: from 20.00 to 20.05 &lt;mean 20.02&gt;</title>')
  })
})

describe('the ZIP writer', () => {
  it('computes CRC-32', () => {
    expect(crc32(new TextEncoder().encode('hello'))).toBe(0x3610a686)
    expect(crc32(new Uint8Array())).toBe(0)
  })

  it('stores files with UTF-8 names and a central directory', () => {
    const files = [
      { name: 'report.md', data: new TextEncoder().encode('# Hi\n') },
      { name: 'gráficas/a.svg', data: new TextEncoder().encode('<svg/>') },
    ]
    const bytes = zip(files, new Date(2026, 11, 3, 14, 30, 10))
    const view = new DataView(bytes.buffer)
    expect(view.getUint32(0, true)).toBe(0x04034b50)
    expect(view.getUint16(6, true)).toBe(0x0800)
    expect(view.getUint16(10, true)).toBe((14 << 11) | (30 << 5) | 5)
    expect(view.getUint16(12, true)).toBe(((2026 - 1980) << 9) | (12 << 5) | 3)
    const end = bytes.length - 22
    expect(view.getUint32(end, true)).toBe(0x06054b50)
    expect(view.getUint16(end + 10, true)).toBe(2)
    const centralStart = view.getUint32(end + 16, true)
    expect(view.getUint32(centralStart, true)).toBe(0x02014b50)
    expect(centralStart + view.getUint32(end + 12, true)).toBe(end)
    expect(new TextDecoder().decode(bytes.subarray(30, 39))).toBe('report.md')
  })
})

describe('the PDF report', () => {
  it('writes Spanish and symbols in the standard fonts', () => {
    expect(winAnsi('Página ñ €')).toEqual([80, 0xe1, 103, 105, 110, 97, 32, 0xf1, 32, 0x80])
    expect(String.fromCharCode(...winAnsi('x − y ≥ 2 · σ'))).toBe('x - y >= 2 · s')
    expect(String.fromCharCode(...winAnsi('ő 東'))).toBe('o ?')
    expect(winAnsi('a b\u0007')).toEqual([97, 32, 98])
    expect(textWidth('Hello', 'F1', 10)).toBeCloseTo(((722 + 556 + 222 + 222 + 556) / 1000) * 10)
    expect(textWidth('abc', 'F3', 10)).toBeCloseTo(18)
  })

  it('is a well-formed PDF: header, objects at their xref offsets, trailer', () => {
    const bytes = reportPdf(sample, 'letter', new Date('2026-12-03T12:00:00Z'))
    const text = ascii(bytes)
    expect(text.startsWith('%PDF-1.7\n%')).toBe(true)
    expect(text.endsWith('%%EOF\n')).toBe(true)
    const start = Number(text.match(/startxref\n(\d+)\n/)![1])
    expect(text.slice(start, start + 4)).toBe('xref')
    const entries = [...text.slice(start).matchAll(/^(\d{10}) 00000 n $/gm)].map((m) => Number(m[1]))
    entries.forEach((offset, i) => expect(text.slice(offset, offset + `${i + 1} 0 obj`.length)).toBe(`${i + 1} 0 obj`))
    expect(text).toContain('/MediaBox [0 0 612 792]')
    expect(text).toContain('/Title <FEFF0042006F0072')
    expect(text).toContain('/Lang (en)')
    expect(text).toContain('/URI (https://statlab.cc/learn/descriptive-statistics/)')
    expect(text).toContain('/BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding')
    expect(text).toContain('(Page 1 of 1) Tj')
    expect(text).toContain('/Outlines')
    // Stream lengths match their contents.
    for (const match of text.matchAll(/<< \/Length (\d+) >>\nstream\n/g)) {
      const from = match.index! + match[0].length
      expect(text.slice(from + Number(match[1]), from + Number(match[1]) + 10)).toBe('\nendstream')
    }
  })

  it('breaks long reports into numbered pages, repeating table headers', () => {
    const long = doc([{ kind: 'heading', text: 'Data', level: 2 }, { kind: 'table', table: table(3, 120) }])
    const text = ascii(reportPdf(long, 'a4', new Date('2026-12-03T12:00:00Z')))
    const pages = Number(text.match(/\/Count (\d+) >>/)![1])
    expect(pages).toBeGreaterThan(1)
    expect(text).toContain(`(Page ${pages} of ${pages}) Tj`)
    expect(text.split('(Statistic 1) Tj').length - 1).toBe(pages)
    expect(text).toContain('/MediaBox [0 0 595.28 841.89]')
  })

  it('splits tables too wide for the page, repeating the first column', () => {
    const wide = doc([{ kind: 'table', table: table(40, 2) }])
    const text = ascii(reportPdf(wide, 'letter', new Date('2026-12-03T12:00:00Z')))
    expect(text.split('(Variable) Tj').length - 1).toBeGreaterThan(1)
    expect(text).toContain('(Statistic 39) Tj')
    expect(text).toContain('/F2 6.5 Tf')
  })

  it('escapes text in content streams and keeps them ASCII', () => {
    const text = ascii(reportPdf(doc([{ kind: 'paragraph', text: 'Página (1) \\ 東' }], 'es'), 'a4', new Date('2026-12-03T12:00:00Z')))
    expect(text).toContain('(P\\341gina \\(1\\) \\\\ ?) Tj')
    expect(text).toContain('(P\\341gina 1 de 1) Tj')
  })

  it('draws circles, open paths, dashes and upright axis titles as vectors', () => {
    const chart: Drawing = {
      width: 200,
      height: 100,
      label: 'Chart',
      fontSize: 12,
      shapes: [
        { kind: 'circle', cx: 50, cy: 50, r: 4, fill: 'point', color: 'paper', width: 1 },
        { kind: 'path', points: [[0, 0], [100, 50], [200, 0]], color: 'curve', width: 2, dash: true },
        { kind: 'rect', x: 10, y: 10, w: 20, h: 20, fill: null, color: 'axis', width: 1 },
        { kind: 'text', x: 10, y: 50, text: 'Percent', color: 'text', rotate: -90, anchor: 'middle', size: 10 },
      ],
    }
    const text = ascii(reportPdf(doc([{ kind: 'drawing', drawing: chart, parts: [], name: 'chart' }]), 'letter', new Date('2026-12-03T12:00:00Z')))
    // Four Bézier arcs make the circle, filled and outlined.
    expect(text.match(/ c /g)?.length).toBeGreaterThanOrEqual(4)
    expect(text).toMatch(/h B\n/)
    expect(text).toMatch(/\[3\.75 3\] 0 d [^\n]* S\n/)
    expect(text).toMatch(/ re S\n/)
    expect(text).toMatch(/\/F1 7\.5 Tf [^\n]* 0 1 -1 0 [\d.]+ [\d.]+ Tm \(Percent\) Tj/)
  })

  it('fits A4 and Letter', () => {
    expect(PAPER_SIZES.letter).toEqual([612, 792])
    expect(PAPER_SIZES.a4).toEqual([595.28, 841.89])
  })
})
