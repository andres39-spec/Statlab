// The files a report can be downloaded as: the whole report (PDF, HTML, Markdown) and its parts
// (each graph, table and script, and the data), alone or together in one ZIP.
import { drawingToSvg, PRINT_PALETTE, type Drawing } from '../charts/shapes'
import { csvOptionsFor, worksheetToCsv } from '../files/csv'
import { usedColumnCount, type Worksheet } from '../data/worksheet'
import type { Regional } from '../data/regional'
import { buildReport, isIncluded, partName, reportAnalyses, reportItems, viewOf, type ReportDoc, type ReportInput } from './document'
import { reportHtml } from './html'
import { notebook, type NotebookResult } from './notebook'
import { graphPath, reportMarkdown } from './markdown'
import { reportPdf } from './pdf'
import type { ReportSettings } from './settings'
import { zip, type ZipFile } from './zip'

const encoder = new TextEncoder()
const UTF8_BOM = [0xef, 0xbb, 0xbf]

/** A worksheet as CSV bytes with the region's separators, marked UTF-8 so Excel reads accents right. */
export function csvBytes(worksheet: Worksheet, regional: Regional): Uint8Array<ArrayBuffer> {
  const text = encoder.encode(worksheetToCsv(worksheet, csvOptionsFor(regional)))
  const bytes = new Uint8Array(UTF8_BOM.length + text.length)
  bytes.set(UTF8_BOM)
  bytes.set(text, UTF8_BOM.length)
  return bytes
}

export const svgBytes = (drawing: Drawing) => encoder.encode(`<?xml version="1.0" encoding="UTF-8"?>\n${drawingToSvg(drawing, PRINT_PALETTE)}\n`)

export interface BundleOptions {
  paper: 'letter' | 'a4'
  /** The project file, so whoever gets the ZIP can open the work itself. */
  project?: { name: string; data: Uint8Array }
  /** A PNG copy of a graph, where the browser can draw one. */
  png?: (drawing: Drawing) => Promise<Uint8Array | null>
}

/** The report and every part of it, as files for a ZIP. */
export async function reportBundle(input: ReportInput, settings: ReportSettings, options: BundleOptions): Promise<ZipFile[]> {
  const doc: ReportDoc = buildReport(input, settings)
  const files: ZipFile[] = [
    { name: 'report.pdf', data: reportPdf(doc, options.paper, input.now) },
    { name: 'report.html', data: encoder.encode(reportHtml(doc, options.paper)) },
    { name: 'report.md', data: encoder.encode(reportMarkdown(doc, 'files')) },
  ]
  const items = reportItems(input)
  const included = new Set(items.filter((item) => isIncluded(item, settings)).map((item) => item.key))
  const scripts: NotebookResult[] = []
  for (const analysis of reportAnalyses(input.entries)) {
    const { entry, name } = analysis
    if (!included.has(entry.id)) continue
    const view = viewOf(analysis, input)
    for (const [i, graph] of view.graphs.entries()) {
      const file = partName(name, i, view.graphs.length)
      files.push({ name: graphPath(file), data: svgBytes(graph.drawing) })
      const png = await options.png?.(graph.drawing)
      if (png) files.push({ name: `graphs/${file}.png`, data: png })
    }
    view.tables.forEach((table, i) => files.push({ name: `tables/${partName(name, i, view.tables.length)}.csv`, data: csvBytes(table.table.sheet, input.regional) }))
    files.push({ name: `code/${name}.py`, data: encoder.encode(entry.code) })
    scripts.push({ title: entry.title[input.lang], author: entry.author, when: entry.updatedAt ?? entry.createdAt, code: entry.code })
  }
  // Every script in one notebook, to run the whole report's calculations in Jupyter.
  if (scripts.length > 0) files.push({ name: 'code/notebook.ipynb', data: encoder.encode(notebook(scripts, input.lang, doc.title)) })
  if (usedColumnCount(input.worksheet) > 0) files.push({ name: 'data/data.csv', data: csvBytes(input.worksheet, input.regional) })
  if (options.project) files.push({ name: options.project.name, data: options.project.data })
  return files
}

/** The bundle as one ZIP file. */
export async function reportZip(input: ReportInput, settings: ReportSettings, options: BundleOptions): Promise<Uint8Array<ArrayBuffer>> {
  return zip(await reportBundle(input, settings, options), input.now)
}
