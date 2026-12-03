// The report as Markdown (GitHub-flavored tables). Graphs are either embedded as data URIs, so a
// single file is complete, or linked to the SVG files next to it in the ZIP download.
import { drawingToSvg, PRINT_PALETTE } from '../charts/shapes'
import type { Block, ReportDoc, TableData } from './document'

/** Text that Markdown shows as written: its markup characters escaped. */
export function escapeMarkdown(text: string): string {
  return text
    .replace(/[\\`*_[\]<>|~]/g, (char) => `\\${char}`)
    .replace(/^(\s*)(#+|[+=-]+|\d+[.)])(?=\s|$)/gm, (_, space: string, mark: string) =>
      /^\d/.test(mark) ? `${space}${mark.slice(0, -1)}\\${mark.slice(-1)}` : `${space}\\${mark}`,
    )
}

const cell = (text: string) => escapeMarkdown(text).replace(/\s*\n\s*/g, ' ') || ' '

function tableMarkdown(table: TableData): string {
  const lines = [
    `| ${table.head.map(cell).join(' | ')} |`,
    `| ${table.numeric.map((numeric) => (numeric ? '---:' : ':---')).join(' | ')} |`,
    ...table.rows.map((row) => `| ${row.map(cell).join(' | ')} |`),
  ]
  return lines.join('\n')
}

/** A fence longer than any run of backticks in the code. */
const fence = (code: string) => '`'.repeat(Math.max(3, ...[...code.matchAll(/`+/g)].map((run) => run[0].length + 1)))

const base64 = (text: string) => {
  const bytes = new TextEncoder().encode(text)
  let binary = ''
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000))
  return btoa(binary)
}

/** Graphs as data URIs, as links to their files in the ZIP, or as their labels alone (for an AI app reading the results). */
export type MarkdownImages = 'inline' | 'files' | 'labels'

/** Where a graph's SVG file sits in the ZIP download. */
export const graphPath = (name: string) => `graphs/${name}.svg`

function blockMarkdown(block: Block, images: MarkdownImages): string {
  switch (block.kind) {
    case 'title':
      return `# ${escapeMarkdown(block.text)}`
    case 'heading':
      return `${'#'.repeat(block.level)} ${escapeMarkdown(block.text)}`
    case 'meta':
      return `*${escapeMarkdown(block.text)}*`
    case 'paragraph':
      return escapeMarkdown(block.text).replace(/\n/g, '  \n')
    case 'table':
      return [tableMarkdown(block.table), block.note ? `*${escapeMarkdown(block.note)}*` : ''].filter(Boolean).join('\n\n')
    case 'drawing': {
      const alt = escapeMarkdown(block.drawing.label)
      if (images === 'labels') return `*[${alt}]*`
      const src = images === 'inline' ? `data:image/svg+xml;base64,${base64(drawingToSvg(block.drawing, PRINT_PALETTE))}` : graphPath(block.name)
      return `![${alt}](${src})`
    }
    case 'code': {
      const marks = fence(block.text)
      return `${marks}python\n${block.text.replace(/\n+$/, '')}\n${marks}`
    }
    case 'link':
      return `${escapeMarkdown(block.lead)} [${escapeMarkdown(block.text)}](<${block.url}>)`
  }
}

/** The whole report as one Markdown document. */
export function reportMarkdown(doc: ReportDoc, images: MarkdownImages): string {
  return `${doc.blocks.map((block) => blockMarkdown(block, images)).join('\n\n')}\n`
}
