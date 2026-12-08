// The report as a PDF, written directly: text in the standard PDF fonts (Helvetica and Courier,
// which every reader has, so nothing is embedded), tables that shrink or split to fit the page,
// graphs as vector shapes, links, bookmarks and numbered pages. The text uses WinAnsiEncoding
// (Windows-1252), which covers English, Spanish and the other Western European languages.
import { PRINT_PALETTE, type ColorRole, type Drawing, type Shape } from '../charts/shapes'
import { largest } from '../data/extent'
import { translate } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { Block, ReportDoc, TableData } from './document'
import { HELVETICA, HELVETICA_BOLD } from './fontMetrics'
import { crc32 } from './zip'

type Font = 'F1' | 'F2' | 'F3'
type Rgb = readonly [number, number, number]

export const PAPER_SIZES = { letter: [612, 792], a4: [595.28, 841.89] } as const

/** Windows-1252 codes 0x80–0x9F, by Unicode character. */
const CP1252: Record<string, number> = {
  '€': 0x80, '‚': 0x82, ƒ: 0x83, '„': 0x84, '…': 0x85, '†': 0x86, '‡': 0x87, ˆ: 0x88, '‰': 0x89, Š: 0x8a, '‹': 0x8b, Œ: 0x8c, Ž: 0x8e,
  '‘': 0x91, '’': 0x92, '“': 0x93, '”': 0x94, '•': 0x95, '–': 0x96, '—': 0x97, '˜': 0x98, '™': 0x99, š: 0x9a, '›': 0x9b, œ: 0x9c, ž: 0x9e, Ÿ: 0x9f,
}

/** Characters the fonts lack, written with ones they have. */
const SUBSTITUTE: Record<string, string> = {
  '−': '-', '‐': '-', '‑': '-', '≥': '>=', '≤': '<=', '≠': '!=', '≈': '~', '→': '->', '←': '<-', '√': 'sqrt', '∞': 'inf',
  'μ': 'µ', 'σ': 's', 'Σ': 'S', 'α': 'a', 'β': 'b', 'Δ': 'D', '✓': 'v', '✔': 'v', '✗': 'x', ' ': ' ', ' ': ' ',
  ' ': ' ', ' ': ' ', ' ': ' ', ' ': ' ', '​': '', '﻿': '', '­': '', '\t': '    ',
}

/** Text as WinAnsiEncoding codes; characters outside it become a near equivalent or "?". */
export function winAnsi(text: string): number[] {
  const codes: number[] = []
  for (const char of text.normalize('NFC')) {
    const substitute = SUBSTITUTE[char]
    if (substitute !== undefined) {
      for (const c of substitute) codes.push(...winAnsi(c))
      continue
    }
    const point = char.codePointAt(0)!
    if (point >= 0x20 && point < 0x7f) codes.push(point)
    else if (point >= 0xa0 && point <= 0xff) codes.push(point)
    else if (CP1252[char] !== undefined) codes.push(CP1252[char])
    else if (point < 0x20 || (point >= 0x7f && point < 0xa0)) continue
    else {
      // A letter with an accent Latin-1 lacks (ő, ł is not decomposable) keeps its base letter.
      const base = char.normalize('NFD')[0]
      codes.push(base !== char && base.charCodeAt(0) < 0x7f ? base.charCodeAt(0) : 0x3f)
    }
  }
  return codes
}

const unitWidth = (codes: readonly number[], font: Font) => {
  if (font === 'F3') return codes.length * 0.6
  const widths = font === 'F2' ? HELVETICA_BOLD : HELVETICA
  let sum = 0
  for (const code of codes) sum += widths[code - 32] ?? 0
  return sum / 1000
}

/** The width of text in points. */
export const textWidth = (text: string, font: Font, size: number) => unitWidth(winAnsi(text), font) * size

/** A PDF literal string of WinAnsi codes, kept to ASCII with octal escapes. */
const literal = (codes: readonly number[]) => {
  let out = '('
  for (const code of codes) {
    if (code === 0x28 || code === 0x29 || code === 0x5c) out += `\\${String.fromCharCode(code)}`
    else if (code < 0x20 || code > 0x7e) out += `\\${code.toString(8).padStart(3, '0')}`
    else out += String.fromCharCode(code)
  }
  return `${out})`
}

/** A PDF text string outside page content (bookmarks, document info): UTF-16BE in hex. */
const unicodeString = (text: string) => {
  let hex = '<FEFF'
  for (let i = 0; i < text.length; i++) hex += text.charCodeAt(i).toString(16).padStart(4, '0').toUpperCase()
  return `${hex}>`
}

const num = (value: number) => {
  const fixed = value.toFixed(2)
  return fixed.includes('.') ? fixed.replace(/\.?0+$/, '') || '0' : fixed
}

const hexColor = (hex: string): Rgb => {
  const value = Number.parseInt(hex.slice(1), 16)
  return [((value >> 16) & 255) / 255, ((value >> 8) & 255) / 255, (value & 255) / 255]
}
const rgb = (color: Rgb) => color.map((c) => num(c)).join(' ')

const INK = hexColor(PRINT_PALETTE.text)
const MUTED = hexColor(PRINT_PALETTE.muted)
const LINK = hexColor(PRINT_PALETTE.box)
const RULE: Rgb = [0.85, 0.87, 0.89]
const HEAD_RULE: Rgb = [0.72, 0.75, 0.78]
const SHADE: Rgb = [0.94, 0.95, 0.96]
const CODE_SHADE: Rgb = [0.96, 0.965, 0.97]

const MARGIN_X = 54
const MARGIN_TOP = 54
const MARGIN_BOTTOM = 64
/** Graphs are drawn at the size the HTML report shows them: a drawing unit is a CSS pixel, 3/4 point. */
const GRAPH_SCALE = 0.75

interface Style {
  font: Font
  size: number
  color: Rgb
}
interface Token extends Style {
  codes: number[]
  url?: string
}
interface Segment extends Token {
  x: number
  width: number
}

interface Page {
  ops: string[]
  links: { rect: [number, number, number, number]; url: string }[]
}

interface Bookmark {
  title: string
  page: number
  top: number
}

const TEXT = { font: 'F1', size: 10, color: INK } as const
const META = { font: 'F1', size: 8.5, color: MUTED } as const

/** The report as PDF bytes, on Letter or A4 paper. */
export function reportPdf(doc: ReportDoc, paper: 'letter' | 'a4', now: Date): Uint8Array<ArrayBuffer> {
  const [pageWidth, pageHeight] = PAPER_SIZES[paper]
  const width = pageWidth - 2 * MARGIN_X
  const bottom = pageHeight - MARGIN_BOTTOM
  const pages: Page[] = []
  const bookmarks: Bookmark[] = []
  let page!: Page
  /** Distance from the top of the page to where the next block starts. */
  let y = 0

  const newPage = () => {
    page = { ops: [], links: [] }
    pages.push(page)
    y = MARGIN_TOP
  }
  const atTop = () => y <= MARGIN_TOP + 0.01
  /** Start a new page unless `height` more points fit on this one. */
  const ensure = (height: number) => {
    if (y + height > bottom && !atTop()) newPage()
  }
  const space = (points: number) => {
    if (!atTop()) y += points
  }
  const pdfY = (top: number) => pageHeight - top

  const drawText = (x: number, baseline: number, codes: readonly number[], style: Style) => {
    if (codes.length === 0) return
    page.ops.push(`BT /${style.font} ${num(style.size)} Tf ${rgb(style.color)} rg ${num(x)} ${num(pdfY(baseline))} Td ${literal(codes)} Tj ET`)
  }
  const fillRect = (x: number, top: number, w: number, h: number, color: Rgb) => {
    page.ops.push(`${rgb(color)} rg ${num(x)} ${num(pdfY(top + h))} ${num(w)} ${num(h)} re f`)
  }
  const rule = (x1: number, x2: number, top: number, color: Rgb, lineWidth: number) => {
    page.ops.push(`${num(lineWidth)} w ${rgb(color)} RG ${num(x1)} ${num(pdfY(top))} m ${num(x2)} ${num(pdfY(top))} l S`)
  }

  /** Cut text to fit a width, ending in "…". */
  const fit = (codes: number[], style: Style, maxWidth: number): number[] => {
    if (unitWidth(codes, style.font) * style.size <= maxWidth + 0.01) return codes
    const ellipsis = 0x85
    let cut = codes.length
    while (cut > 0 && unitWidth([...codes.slice(0, cut), ellipsis], style.font) * style.size > maxWidth) cut--
    return [...codes.slice(0, cut), ellipsis]
  }

  /** Words in lines no wider than `maxWidth`; a word too long for a line is broken. */
  const wrap = (runs: readonly { text: string; style: Style; url?: string }[], maxWidth: number): Segment[][] => {
    const lines: Segment[][] = []
    let line: Segment[] = []
    let lineWidth = 0
    const push = () => {
      lines.push(line)
      line = []
      lineWidth = 0
    }
    for (const run of runs) {
      const hardLines = run.text.split('\n')
      hardLines.forEach((hard, index) => {
        if (index > 0) push()
        for (const word of hard.split(/ +/).filter(Boolean)) {
          let codes = winAnsi(word)
          const spaceWidth = line.length ? unitWidth([0x20], run.style.font) * run.style.size : 0
          let wordWidth = unitWidth(codes, run.style.font) * run.style.size
          if (line.length && lineWidth + spaceWidth + wordWidth > maxWidth) push()
          while (wordWidth > maxWidth) {
            let cut = codes.length - 1
            while (cut > 1 && unitWidth(codes.slice(0, cut), run.style.font) * run.style.size > maxWidth) cut--
            line.push({ ...run.style, codes: codes.slice(0, cut), url: run.url, x: 0, width: unitWidth(codes.slice(0, cut), run.style.font) * run.style.size })
            push()
            codes = codes.slice(cut)
            wordWidth = unitWidth(codes, run.style.font) * run.style.size
          }
          const gap = line.length ? unitWidth([0x20], run.style.font) * run.style.size : 0
          const previous = line.at(-1)
          if (previous && previous.font === run.style.font && previous.size === run.style.size && previous.color === run.style.color && previous.url === run.url) {
            previous.codes = [...previous.codes, 0x20, ...codes]
            previous.width += gap + wordWidth
          } else {
            line.push({ ...run.style, codes, url: run.url, x: lineWidth + gap, width: wordWidth })
          }
          lineWidth += gap + wordWidth
        }
      })
    }
    if (line.length) push()
    return lines
  }

  /** Lines of text, each moving to a new page when it does not fit. */
  const writeLines = (lines: Segment[][], leading: number, size: number, x = MARGIN_X) => {
    for (const line of lines) {
      ensure(leading)
      const baseline = y + (leading - size) / 2 + size * 0.78
      for (const segment of line) {
        drawText(x + segment.x, baseline, segment.codes, segment)
        if (segment.url) page.links.push({ rect: [x + segment.x, pdfY(baseline + size * 0.22), x + segment.x + segment.width, pdfY(baseline - size * 0.8)], url: segment.url })
      }
      y += leading
    }
  }

  const paragraph = (text: string, style: Style, leading: number, after: number) => {
    writeLines(wrap([{ text, style }], width), leading, style.size)
    y += after
  }

  const heading = (text: string, level: 1 | 2 | 3) => {
    const style: Style = { font: 'F2', size: level === 1 ? 20 : level === 2 ? 14 : 11.5, color: INK }
    const leading = level === 1 ? 24 : level === 2 ? 18 : 15
    const lines = wrap([{ text, style }], width)
    space(level === 1 ? 0 : level === 2 ? 14 : 8)
    // Keep a heading with the start of what follows it.
    ensure(lines.length * leading + (level === 1 ? 30 : 48))
    if (level < 3) bookmarks.push({ title: text, page: pages.length - 1, top: y })
    writeLines(lines, leading, style.size)
    y += level === 1 ? 10 : level === 2 ? 5 : 3
  }

  const table = (data: TableData, note?: string) => {
    const columns = data.head.length
    const cells = (row: number, column: number) => (row < 0 ? data.head[column] : data.rows[row][column]) ?? ''
    const codes = [data.head, ...data.rows].map((row) => row.map((text) => winAnsi(text)))
    const natural = Array.from({ length: columns }, (_, column) =>
      // A fold rather than Math.max(...rows), whose arguments overflow the stack past about 100,000 rows.
      largest(
        codes.slice(1).map((row) => unitWidth(row[column] ?? [], 'F1')),
        unitWidth(codes[0][column], 'F2'),
      ),
    )
    const maxCell = width * 0.42
    const columnWidth = (column: number, size: number) => Math.min(natural[column] * size, maxCell) + size * 1.2
    const total = (size: number, list: number[]) => list.reduce((sum, column) => sum + columnWidth(column, size), 0)
    const all = Array.from({ length: columns }, (_, i) => i)
    const size = [9, 8.5, 8, 7.5, 7, 6.5].find((candidate) => total(candidate, all) <= width) ?? 6.5
    // Too wide even in small type: split the columns into groups, each led by the first column.
    const groups: number[][] = []
    let group: number[] = [0]
    for (let column = 1; column < columns; column++) {
      if (group.length > 1 && total(size, [...group, column]) > width) {
        groups.push(group)
        group = [0]
      }
      group.push(column)
    }
    groups.push(group)

    const rowHeight = size * 1.75
    const pad = size * 0.6
    groups.forEach((list, index) => {
      if (index > 0) y += 8
      const widths = list.map((column) => columnWidth(column, size))
      const tableWidth = widths.reduce((sum, w) => sum + w, 0)
      const drawRow = (row: number) => {
        const header = row < 0
        const style: Style = { font: header ? 'F2' : 'F1', size, color: INK }
        if (header) fillRect(MARGIN_X, y, tableWidth, rowHeight, SHADE)
        let x = MARGIN_X
        list.forEach((column, i) => {
          const text = fit(codes[row + 1][column] ?? winAnsi(cells(row, column)), style, widths[i] - 2 * pad)
          const w = unitWidth(text, style.font) * size
          drawText(data.numeric[column] ? x + widths[i] - pad - w : x + pad, y + rowHeight / 2 + size * 0.35, text, style)
          x += widths[i]
        })
        y += rowHeight
        rule(MARGIN_X, MARGIN_X + tableWidth, y, header ? HEAD_RULE : RULE, header ? 0.75 : 0.5)
      }
      ensure(rowHeight * 2)
      drawRow(-1)
      for (let row = 0; row < data.rows.length; row++) {
        if (y + rowHeight > bottom) {
          newPage()
          drawRow(-1)
        }
        drawRow(row)
      }
    })
    y += 6
    if (note) paragraph(note, META, 11.5, 4)
    y += 6
  }

  const drawing = (block: Extract<Block, { kind: 'drawing' }>) => {
    const parts = block.parts.length ? block.parts : [block.drawing]
    for (const part of parts) {
      const scale = Math.min(GRAPH_SCALE, width / part.width)
      ensure(part.height * scale)
      drawShapes(part, MARGIN_X, y, scale)
      y += part.height * scale
    }
    y += 8
  }

  const drawShapes = (picture: Drawing, left: number, top: number, scale: number) => {
    const color = (role: ColorRole) => rgb(hexColor(PRINT_PALETTE[role]))
    const X = (x: number) => num(left + x * scale)
    const Y = (value: number) => num(pdfY(top + value * scale))
    /** Line width, colors and dash; then how to paint: stroke, fill or both. */
    const pen = (shape: { width: number; color: ColorRole; dash?: boolean }, fill: ColorRole | null) => {
      const stroke = shape.width > 0
      const setup = `${num(shape.width * scale)} w ${color(shape.color)} RG${fill ? ` ${color(fill)} rg` : ''}${shape.dash ? ` [${num(5 * scale)} ${num(4 * scale)}] 0 d` : ' [] 0 d'}`
      return { setup, paint: fill ? (stroke ? 'B' : 'f') : stroke ? 'S' : 'n' }
    }
    const through = (points: readonly [number, number][]) => points.map(([px, py], i) => `${X(px)} ${Y(py)} ${i ? 'l' : 'm'}`).join(' ')
    const ops: string[] = ['q', '0 J 1 j']
    for (const shape of picture.shapes as Shape[]) {
      switch (shape.kind) {
        case 'line': {
          const { setup } = pen(shape, null)
          ops.push(`${setup} ${X(shape.x1)} ${Y(shape.y1)} m ${X(shape.x2)} ${Y(shape.y2)} l S`)
          break
        }
        case 'rect': {
          const { setup, paint } = pen(shape, shape.fill)
          ops.push(`${setup} ${X(shape.x)} ${Y(shape.y + shape.h)} ${num(shape.w * scale)} ${num(shape.h * scale)} re ${paint}`)
          break
        }
        case 'polygon': {
          const { setup, paint } = pen(shape, shape.fill)
          ops.push(`${setup} ${through(shape.points)} h ${paint}`)
          break
        }
        case 'path': {
          if (shape.points.length < 2) break
          const { setup } = pen(shape, null)
          ops.push(`${setup} ${through(shape.points)} S`)
          break
        }
        case 'circle': {
          // Four Bézier arcs; k is the usual control-point distance for a quarter circle.
          const { setup, paint } = pen(shape, shape.fill)
          const k = 0.5523 * shape.r
          const { cx, cy, r } = shape
          const c = (x1: number, y1: number, x2: number, y2: number, x3: number, y3: number) => `${X(x1)} ${Y(y1)} ${X(x2)} ${Y(y2)} ${X(x3)} ${Y(y3)} c`
          ops.push(
            [
              setup,
              `${X(cx + r)} ${Y(cy)} m`,
              c(cx + r, cy + k, cx + k, cy + r, cx, cy + r),
              c(cx - k, cy + r, cx - r, cy + k, cx - r, cy),
              c(cx - r, cy - k, cx - k, cy - r, cx, cy - r),
              c(cx + k, cy - r, cx + r, cy - k, cx + r, cy),
              `h ${paint}`,
            ].join(' '),
          )
          break
        }
        case 'text': {
          const font: Font = shape.bold ? 'F2' : 'F1'
          const size = (shape.size ?? picture.fontSize) * scale
          const codes = winAnsi(shape.text)
          const w = unitWidth(codes, font) * size
          const shift = shape.anchor === 'middle' ? w / 2 : shape.anchor === 'end' ? w : 0
          const x = left + shape.x * scale
          const y = pdfY(top + shape.y * scale)
          // Rotated text runs upward, so the anchor moves it down the page instead of left.
          const matrix = shape.rotate ? `0 1 -1 0 ${num(x)} ${num(y - shift)} Tm` : `1 0 0 1 ${num(x - shift)} ${num(y)} Tm`
          ops.push(`BT /${font} ${num(size)} Tf ${color(shape.color)} rg ${matrix} ${literal(codes)} Tj ET`)
          break
        }
      }
    }
    ops.push('Q')
    page.ops.push(ops.join('\n'))
  }

  const code = (text: string) => {
    const size = 8
    const leading = 10
    const perLine = Math.floor((width - 12) / (0.6 * size))
    const lines = text
      .replace(/\t/g, '    ')
      .replace(/\n+$/, '')
      .split('\n')
      .flatMap((line) => (line.length <= perLine ? [line] : Array.from({ length: Math.ceil(line.length / perLine) }, (_, i) => line.slice(i * perLine, (i + 1) * perLine))))
    y += 2
    for (const line of lines) {
      ensure(leading)
      fillRect(MARGIN_X, y, width, leading, CODE_SHADE)
      drawText(MARGIN_X + 6, y + leading * 0.75, winAnsi(line), { font: 'F3', size, color: INK })
      y += leading
    }
    y += 10
  }

  newPage()
  for (const block of doc.blocks) {
    switch (block.kind) {
      case 'title':
        heading(block.text, 1)
        break
      case 'heading':
        heading(block.text, block.level)
        break
      case 'meta':
        paragraph(block.text, META, 11.5, 5)
        break
      case 'paragraph':
        paragraph(block.text, TEXT, 14, 7)
        break
      case 'link':
        writeLines(wrap([{ text: block.lead, style: TEXT }, { text: block.text, style: { ...TEXT, color: LINK }, url: block.url }], width), 14, TEXT.size)
        y += 7
        break
      case 'table':
        table(block.table, block.note)
        break
      case 'drawing':
        drawing(block)
        break
      case 'code':
        code(block.text)
        break
    }
  }

  // Page footers, now that the number of pages is known.
  const footerStyle: Style = { font: 'F1', size: 8, color: MUTED }
  pages.forEach((p, index) => {
    page = p
    const baseline = pageHeight - 34
    const number = winAnsi(translate(ui.reportPage, doc.lang, { page: String(index + 1), pages: String(pages.length) }))
    const numberWidth = unitWidth(number, 'F1') * footerStyle.size
    drawText(MARGIN_X, baseline, fit(winAnsi(doc.footer), footerStyle, width - numberWidth - 24), footerStyle)
    drawText(MARGIN_X + width - numberWidth, baseline, number, footerStyle)
  })

  return writePdf(doc, pages, bookmarks, pageWidth, pageHeight, now)
}

/** PDF date: D:YYYYMMDDHHmmSSZ in UTC. */
const pdfDate = (date: Date) => `D:${date.toISOString().replace(/[-:T]/g, '').slice(0, 14)}Z`

function writePdf(doc: ReportDoc, pages: Page[], bookmarks: Bookmark[], pageWidth: number, pageHeight: number, now: Date): Uint8Array<ArrayBuffer> {
  const objects: string[] = []
  const reserve = () => objects.push('') // object number = index + 1
  const set = (id: number, body: string) => {
    objects[id - 1] = body
  }
  const catalog = reserve()
  const pagesId = reserve()
  const fonts = [reserve(), reserve(), reserve()]
  const info = reserve()
  set(fonts[0], '<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>')
  set(fonts[1], '<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>')
  set(fonts[2], '<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>')
  set(info, `<< /Title ${unicodeString(doc.title)} /Creator (StatLab \\(statlab.cc\\)) /Producer (StatLab) /CreationDate (${pdfDate(now)}) >>`)

  const pageIds: number[] = []
  for (const page of pages) {
    const id = reserve()
    const content = reserve()
    pageIds.push(id)
    const stream = page.ops.join('\n')
    set(content, `<< /Length ${stream.length} >>\nstream\n${stream}\nendstream`)
    const annots = page.links.map((link) => {
      const annot = reserve()
      const uri = link.url.replace(/[^\x21-\x7e]/g, (c) => encodeURIComponent(c)).replace(/[()\\]/g, (c) => `\\${c}`)
      set(annot, `<< /Type /Annot /Subtype /Link /Rect [${link.rect.map(num).join(' ')}] /Border [0 0 0] /A << /Type /Action /S /URI /URI (${uri}) >> >>`)
      return `${annot} 0 R`
    })
    set(
      id,
      `<< /Type /Page /Parent ${pagesId} 0 R /MediaBox [0 0 ${num(pageWidth)} ${num(pageHeight)}] /Resources << /Font << /F1 ${fonts[0]} 0 R /F2 ${fonts[1]} 0 R /F3 ${fonts[2]} 0 R >> >> /Contents ${content} 0 R${annots.length ? ` /Annots [${annots.join(' ')}]` : ''} >>`,
    )
  }
  set(pagesId, `<< /Type /Pages /Kids [${pageIds.map((id) => `${id} 0 R`).join(' ')}] /Count ${pageIds.length} >>`)

  let outlines = ''
  if (bookmarks.length) {
    const root = reserve()
    const ids = bookmarks.map(() => reserve())
    bookmarks.forEach((bookmark, i) => {
      const links = [i > 0 ? `/Prev ${ids[i - 1]} 0 R` : '', i < ids.length - 1 ? `/Next ${ids[i + 1]} 0 R` : ''].filter(Boolean).join(' ')
      set(ids[i], `<< /Title ${unicodeString(bookmark.title)} /Parent ${root} 0 R ${links} /Dest [${pageIds[bookmark.page]} 0 R /XYZ 0 ${num(pageHeight - bookmark.top + 6)} 0] >>`)
    })
    set(root, `<< /Type /Outlines /First ${ids[0]} 0 R /Last ${ids.at(-1)} 0 R /Count ${ids.length} >>`)
    outlines = ` /Outlines ${root} 0 R /PageMode /UseOutlines`
  }
  set(catalog, `<< /Type /Catalog /Pages ${pagesId} 0 R /Lang (${doc.lang})${outlines} /ViewerPreferences << /DisplayDocTitle true >> >>`)

  // Everything after the header is ASCII, so string lengths are byte counts.
  const header = new Uint8Array([...new TextEncoder().encode('%PDF-1.7\n%'), 0xe2, 0xe3, 0xcf, 0xd3, 0x0a])
  let body = ''
  const offsets: number[] = []
  objects.forEach((object, i) => {
    offsets.push(header.length + body.length)
    body += `${i + 1} 0 obj\n${object}\nendobj\n`
  })
  const xref = header.length + body.length
  const id = [crc32(new TextEncoder().encode(body)), now.getTime() >>> 0, objects.length, pages.length].map((n) => n.toString(16).padStart(8, '0')).join('')
  body += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${offsets.map((offset) => `${String(offset).padStart(10, '0')} 00000 n \n`).join('')}`
  body += `trailer\n<< /Size ${objects.length + 1} /Root ${catalog} 0 R /Info ${info} 0 R /ID [<${id}> <${id}>] >>\nstartxref\n${xref}\n%%EOF\n`
  if (/[^\n -~]/.test(body)) throw new Error('PDF body must be ASCII')
  const out = new Uint8Array(header.length + body.length)
  out.set(header)
  for (let i = 0; i < body.length; i++) out[header.length + i] = body.charCodeAt(i)
  return out
}
