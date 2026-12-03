// The project report as data: which pieces it can hold (the items the Report dialog lists, each
// with a checkbox) and the document those choices make, as blocks that the HTML, Markdown and PDF
// writers each lay out. Everything is written in one language, with the region's numbers.
import type { AnalysisResult } from '../analyses/types'
import { resultView, type ResultView, type TableData } from '../analyses/view'
import type { Drawing } from '../charts/shapes'
import { columnLabel, displayValue } from '../data/format'
import type { Regional } from '../data/regional'
import { rowCount, usedColumnCount, type Worksheet } from '../data/worksheet'
import { plural, translate, type Lang, type Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { AnalysisEntry, OutputEntry, ProjectInfo } from '../output/entries'
import type { ReportSettings } from './settings'

export const SITE = 'https://statlab.cc'

/** Above this many cells the data start unticked, and the report shows only the first rows. */
export const DATA_DEFAULT_CELLS = 1_000
export const DATA_MAX_ROWS = 500

export interface ReportInput {
  info: ProjectInfo
  entries: readonly OutputEntry[]
  worksheet: Worksheet
  /** The name in Project details, which signs the report along with the entries' authors. */
  author: string
  /** The project's file name, if it has one. */
  fileName: string | null
  regional: Regional
  lang: Lang
  now: Date
  /** The Learn article about a tool, if there is one. */
  learnLink?: (tool: string, lang: Lang) => { path: string; title: string } | undefined
}

/** Something the report can include, with a checkbox in the Report dialog. */
export interface ReportItem {
  key: string
  label: string
  defaultOn: boolean
  children?: ReportItem[]
}

export type { TableData }

export type Block =
  | { kind: 'title'; text: string }
  | { kind: 'heading'; text: string; level: 2 | 3 }
  | { kind: 'meta'; text: string }
  | { kind: 'paragraph'; text: string }
  | { kind: 'table'; table: TableData; note?: string }
  /** `parts` are the same picture in pieces (one per column) that a page break may separate. */
  | { kind: 'drawing'; drawing: Drawing; parts: Drawing[]; name: string }
  | { kind: 'code'; text: string; name: string }
  | { kind: 'link'; lead: string; text: string; url: string }

export interface ReportDoc {
  title: string
  lang: Lang
  blocks: Block[]
  /** For the foot of every page. */
  footer: string
}

/** The analyses that finished, which are the ones a report can show. */
const finished = (entry: OutputEntry): entry is AnalysisEntry & { status: { state: 'done'; result: AnalysisResult } } =>
  entry.kind === 'analysis' && entry.status.state === 'done'

/** What the report can show, in Output order. Messages about files and planned tools are never offered. */
const reportable = (entries: readonly OutputEntry[]) =>
  entries.filter((entry) => finished(entry) || entry.kind === 'note' || (entry.kind === 'message' && !entry.transient))

/** A finished analysis with the name its files get: its place among the analyses and its English title. */
export interface ReportAnalysis {
  entry: AnalysisEntry
  result: AnalysisResult
  /** Such as 01-descriptive-statistics; the same whatever is ticked, so files keep their names. */
  name: string
}

export function reportAnalyses(entries: readonly OutputEntry[]): ReportAnalysis[] {
  return entries.filter(finished).map((entry, i) => ({
    entry,
    result: entry.status.result,
    name: `${String(i + 1).padStart(2, '0')}-${fileSlug(translate(entry.title, 'en'))}`,
  }))
}

const t = (text: Localized, lang: Lang, vars?: Record<string, string>) => translate(text, lang, vars)

/** The file name of one of a result's several graphs or tables: 01-histogram, or 01-histogram-2 for the second. */
export const partName = (name: string, index: number, count: number) => (count > 1 ? `${name}-${index + 1}` : name)

/** What an analysis shows, in the report's language and numbers. */
export const viewOf = (analysis: { result: AnalysisResult }, input: Pick<ReportInput, 'regional' | 'lang'>): ResultView =>
  resultView(analysis.result, input.regional, input.lang)

const shorten = (text: string, length: number) => {
  const line = text.replace(/\s+/g, ' ').trim()
  return line.length > length ? `${line.slice(0, length - 1).trimEnd()}…` : line
}

export const titleOf = (input: Pick<ReportInput, 'info' | 'lang'>) => input.info.title.trim() || t(ui.reportUntitled, input.lang)

/** The pieces of the report, each with its default: everything but the Python code, and the data only when small. */
export function reportItems(input: ReportInput): ReportItem[] {
  const { lang, worksheet } = input
  const columns = usedColumnCount(worksheet)
  const rows = rowCount(worksheet)
  const items: ReportItem[] = [{ key: 'cover', label: t(ui.reportCover, lang), defaultOn: true }]
  if (columns > 0) {
    items.push({
      key: 'data',
      label: t(ui.reportData, lang, {
        columns: t(plural(columns, ui.reportColumnsOne, ui.reportColumns), lang, { count: String(columns) }),
        rows: t(plural(rows, ui.reportRowsOne, ui.reportRows), lang, { count: String(rows) }),
      }),
      defaultOn: columns * rows <= DATA_DEFAULT_CELLS,
    })
  }
  for (const entry of reportable(input.entries)) {
    if (entry.kind === 'analysis' && finished(entry)) {
      const view = viewOf(entry.status, input)
      const children: ReportItem[] = []
      if (view.tables.length) children.push({ key: `${entry.id}#table`, label: t(view.tables.length > 1 ? ui.reportTables : ui.reportTable, lang), defaultOn: true })
      if (view.graphs.length) children.push({ key: `${entry.id}#graph`, label: view.graphs.length > 1 ? t(ui.reportGraphs, lang) : view.graphs[0].title, defaultOn: true })
      if (view.explain.length) children.push({ key: `${entry.id}#explain`, label: t(ui.explainTitle, lang), defaultOn: true })
      children.push({ key: `${entry.id}#code`, label: t(ui.reportCode, lang), defaultOn: false })
      items.push({ key: entry.id, label: t(entry.title, lang), defaultOn: true, children })
    } else if (entry.kind === 'note') {
      items.push({ key: entry.id, label: `${t(ui.note, lang)}: ${shorten(entry.text, 60)}`, defaultOn: true })
    } else if (entry.kind === 'message') {
      items.push({ key: entry.id, label: `${t(entry.title, lang)}: ${shorten(t(entry.text, lang, entry.vars), 60)}`, defaultOn: false })
    }
  }
  return items
}

/** Whether a piece is in the report: its default, unless the reader flipped it. */
export function isIncluded(item: Pick<ReportItem, 'key' | 'defaultOn'>, settings: ReportSettings): boolean {
  return item.defaultOn !== settings.toggled.includes(item.key)
}

/** Flip one piece, keeping only keys the report still has. */
export function toggle(settings: ReportSettings, key: string, items: readonly ReportItem[]): ReportSettings {
  const keys = new Set(items.flatMap((item) => [item.key, ...(item.children ?? []).map((child) => child.key)]))
  const toggled = settings.toggled.includes(key) ? settings.toggled.filter((k) => k !== key) : [...settings.toggled, key]
  return { ...settings, toggled: toggled.filter((k) => keys.has(k)) }
}

/** The worksheet as a table, up to DATA_MAX_ROWS rows. */
export function dataTable(worksheet: Worksheet, regional: Regional): { table: TableData; shown: number; total: number } {
  const columns = worksheet.columns.slice(0, usedColumnCount(worksheet))
  const total = rowCount(worksheet)
  const shown = Math.min(total, DATA_MAX_ROWS)
  const head = columns.map((column, i) => [columnLabel(i, column), column.name].filter(Boolean).join(' '))
  const rows = Array.from({ length: shown }, (_, row) => columns.map((column) => displayValue(column.values[row] ?? null, column.type, regional)))
  return { table: { head, rows, numeric: columns.map((column) => column.type !== 'text'), sheet: { columns } }, shown, total }
}

/** "Ana · 3 December 2026": who added something and when. */
function signature(entry: OutputEntry, lang: Lang): string {
  const date = new Date(entry.createdAt)
  const when = Number.isNaN(date.getTime()) ? '' : new Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' }).format(date)
  return [entry.author ? t(ui.entryBy, lang, { name: entry.author }) : '', when].filter(Boolean).join(' · ')
}

/** The report the settings ask for. */
export function buildReport(input: ReportInput, settings: ReportSettings): ReportDoc {
  const { lang, regional } = input
  const items = reportItems(input)
  const on = (key: string) => {
    const item = items.find((candidate) => candidate.key === key) ?? items.flatMap((candidate) => candidate.children ?? []).find((child) => child.key === key)
    return item !== undefined && isIncluded(item, settings)
  }
  const title = titleOf(input)
  const date = new Intl.DateTimeFormat(lang, { dateStyle: 'long' }).format(input.now)
  const blocks: Block[] = []
  const entries = reportable(input.entries)

  if (on('cover')) {
    blocks.push({ kind: 'title', text: title })
    const description = input.info.description.trim()
    if (description) for (const paragraph of description.split(/\n\s*\n/)) blocks.push({ kind: 'paragraph', text: paragraph.trim() })
    const authors = [...new Set([...entries.map((entry) => entry.author?.trim() ?? ''), input.author.trim()].filter(Boolean))]
    const lines = [
      authors.length ? t(ui.reportPreparedBy, lang, { names: authors.join(', '), date }) : t(ui.reportPrepared, lang, { date }),
      input.fileName ? t(ui.reportProjectFile, lang, { name: input.fileName }) : '',
    ].filter(Boolean)
    for (const line of lines) blocks.push({ kind: 'meta', text: line })
  }

  if (on('data')) {
    const { table, shown, total } = dataTable(input.worksheet, regional)
    blocks.push({ kind: 'heading', text: t(ui.reportDataHeading, lang), level: 2 })
    blocks.push({ kind: 'table', table, note: shown < total ? t(ui.reportDataCut, lang, { shown: String(shown), total: String(total) }) : undefined })
  }

  const names = new Map(reportAnalyses(entries).map((analysis) => [analysis.entry.id, analysis.name]))
  for (const entry of entries) {
    if (!on(entry.id)) continue
    if (entry.kind === 'analysis' && finished(entry)) {
      const name = names.get(entry.id) ?? entry.id
      blocks.push({ kind: 'heading', text: t(entry.title, lang), level: 2 })
      const by = signature(entry, lang)
      if (by) blocks.push({ kind: 'meta', text: by })
      const view = viewOf(entry.status, input)
      if (on(`${entry.id}#table`)) {
        for (const table of view.tables) {
          if (table.caption) blocks.push({ kind: 'heading', text: table.caption, level: 3 })
          blocks.push({ kind: 'table', table: table.table })
        }
      }
      if (on(`${entry.id}#graph`)) {
        view.graphs.forEach((graph, i) => {
          blocks.push({ kind: 'drawing', drawing: graph.drawing, parts: graph.parts, name: partName(name, i, view.graphs.length) })
          if (graph.key) blocks.push({ kind: 'meta', text: graph.key })
        })
      }
      if (on(`${entry.id}#explain`)) {
        blocks.push({ kind: 'heading', text: t(ui.explainTitle, lang), level: 3 })
        for (const paragraph of view.explain) blocks.push({ kind: 'paragraph', text: paragraph })
        const link = input.learnLink?.(entry.analysis, lang)
        if (link) blocks.push({ kind: 'link', lead: t(ui.learnMore, lang), text: link.title, url: `${SITE}${link.path}` })
      }
      if (on(`${entry.id}#code`)) {
        blocks.push({ kind: 'heading', text: t(ui.reportCode, lang), level: 3 })
        blocks.push({ kind: 'code', text: entry.code, name })
      }
    } else if (entry.kind === 'note') {
      blocks.push({ kind: 'heading', text: t(ui.note, lang), level: 2 })
      const by = signature(entry, lang)
      if (by) blocks.push({ kind: 'meta', text: by })
      for (const paragraph of entry.text.split(/\n\s*\n/)) blocks.push({ kind: 'paragraph', text: paragraph.trim() })
    } else if (entry.kind === 'message') {
      blocks.push({ kind: 'heading', text: t(entry.title, lang), level: 3 })
      blocks.push({ kind: 'paragraph', text: t(entry.text, lang, entry.vars) })
    }
  }

  blocks.push({ kind: 'meta', text: t(ui.reportMadeWith, lang) })
  return { title, lang, blocks, footer: `${title} · ${date}` }
}

/** A file name from a title: lowercase ASCII words joined by hyphens. */
export function fileSlug(text: string): string {
  const slug = text
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 60)
    .replace(/-+$/, '')
  return slug || 'report'
}
