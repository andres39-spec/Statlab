// The project report as data: which pieces it can hold (the items the Report dialog lists, each
// with a checkbox) and the document those choices make, as blocks that the HTML, Markdown and PDF
// writers each lay out. Everything is written in one language, with the region's numbers.
import { explainDescriptive } from '../analyses/explain'
import { formatStatistic, STATISTICS, type DescriptiveResult } from '../analyses/descriptive'
import { stackDrawings, type Drawing } from '../charts/shapes'
import { summaryPlotDrawing } from '../charts/summaryPlot'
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

export interface TableData {
  head: string[]
  rows: string[][]
  /** Which columns hold numbers (right-aligned). */
  numeric: boolean[]
  /** The same table with full-precision numbers, for CSV and Excel files. */
  sheet: Worksheet
}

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
const finished = (entry: OutputEntry): entry is AnalysisEntry & { status: { state: 'done'; result: DescriptiveResult } } =>
  entry.kind === 'analysis' && entry.status.state === 'done'

/** What the report can show, in Output order. Messages about files and planned tools are never offered. */
const reportable = (entries: readonly OutputEntry[]) =>
  entries.filter((entry) => finished(entry) || entry.kind === 'note' || (entry.kind === 'message' && !entry.transient))

/** A finished analysis with the name its files get: its place among the analyses and its English title. */
export interface ReportAnalysis {
  entry: AnalysisEntry
  result: DescriptiveResult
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
    if (entry.kind === 'analysis') {
      items.push({
        key: entry.id,
        label: t(entry.title, lang),
        defaultOn: true,
        children: [
          { key: `${entry.id}#table`, label: t(ui.reportTable, lang), defaultOn: true },
          { key: `${entry.id}#graph`, label: t(ui.summaryPlotTitle, lang), defaultOn: true },
          { key: `${entry.id}#explain`, label: t(ui.explainTitle, lang), defaultOn: true },
          { key: `${entry.id}#code`, label: t(ui.reportCode, lang), defaultOn: false },
        ],
      })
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

/** A descriptive statistics result as a table: shown numbers, and full numbers for files. */
export function descriptiveTable(result: DescriptiveResult, regional: Regional, lang: Lang): TableData {
  const labels = {
    N: ui.statN,
    'N*': ui.statNMissing,
    Mean: ui.statMean,
    'SE Mean': ui.statSEMean,
    StDev: ui.statStDev,
    Minimum: ui.statMinimum,
    Q1: ui.statQ1,
    Median: ui.statMedian,
    Q3: ui.statQ3,
    Maximum: ui.statMaximum,
  } as const
  const head = [t(ui.analysisVariable, lang), ...STATISTICS.map((statistic) => t(labels[statistic], lang))]
  return {
    head,
    rows: result.rows.map((row) => [row.name, ...STATISTICS.map((statistic) => formatStatistic(row.stats[statistic], statistic, row.decimals, regional))]),
    numeric: head.map((_, i) => i > 0),
    sheet: {
      columns: [
        { name: head[0], type: 'text', values: result.rows.map((row) => row.name) },
        ...STATISTICS.map((statistic, i) => ({ name: head[i + 1], type: 'numeric' as const, values: result.rows.map((row) => row.stats[statistic]) })),
      ],
    },
  }
}

/** The summary plot of each column of a result that has one. */
export function descriptiveDrawings(result: DescriptiveResult, regional: Regional, lang: Lang): Drawing[] {
  return result.rows.flatMap((row) => {
    const { Minimum: min, Q1: q1, Median: median, Q3: q3, Maximum: max, Mean: mean } = row.stats
    const show = (value: number | null) => formatStatistic(value, 'Mean', row.decimals, regional)
    const label = t(ui.summaryPlotLabel, lang, { name: row.name, min: show(min), q1: show(q1), median: show(median), q3: show(q3), max: show(max), mean: show(mean) })
    const drawing = summaryPlotDrawing({ min, q1, median, q3, max, mean }, { name: row.name, label, decimal: regional.decimal })
    return drawing ? [drawing] : []
  })
}

/** The summary plots of a result stacked into one drawing; null if none can be drawn. */
export function descriptiveDrawing(result: DescriptiveResult, regional: Regional, lang: Lang): Drawing | null {
  const drawings = descriptiveDrawings(result, regional, lang)
  return stackDrawings(drawings, drawings.map((drawing) => drawing.label).join(' '))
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
      const result = entry.status.result
      if (on(`${entry.id}#table`)) blocks.push({ kind: 'table', table: descriptiveTable(result, regional, lang) })
      const parts = on(`${entry.id}#graph`) ? descriptiveDrawings(result, regional, lang) : []
      const drawing = stackDrawings(parts, parts.map((part) => part.label).join(' '))
      if (drawing) blocks.push({ kind: 'drawing', drawing, parts, name })
      if (on(`${entry.id}#explain`)) {
        blocks.push({ kind: 'heading', text: t(ui.explainTitle, lang), level: 3 })
        for (const row of result.rows) {
          blocks.push({ kind: 'paragraph', text: explainDescriptive(row, regional).map((s) => t(s.text, lang, s.vars)).join(' ') })
        }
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
