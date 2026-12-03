// A result as what it shows: tables, graphs, a reading in words and a glossary, all written in one
// language with the region's numbers. The Output pane draws it on screen and File › Report lays the
// same pieces out in PDF, HTML and Markdown, so the two always agree.
import type { Drawing } from '../charts/shapes'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { translate, type Lang, type Localized } from '../i18n/i18n'
import { capabilityView } from './capabilityView'
import { barChartView, pieChartView } from './categoryGraphsView'
import { controlChartView } from './controlChartView'
import { descriptiveView } from './descriptiveView'
import { distributionPlotView } from './distributionPlotView'
import { graphicalSummaryView } from './graphicalSummaryView'
import { groupedView, histogramView, timeSeriesView } from './graphsView'
import { normalityView } from './normalityView'
import { causeEffectView } from './causeEffectView'
import { chunkyView } from './chunkyView'
import { paretoView } from './paretoView'
import { probabilityPlotView } from './probabilityPlotView'
import { bubbleView, matrixView, scatterView } from './relationGraphsView'
import { dotplotView, intervalView } from './spreadGraphsView'
import { runChartView } from './runChartView'
import type { AnalysisResult } from './types'

export interface TableData {
  head: string[]
  rows: string[][]
  /** Which columns hold numbers (right-aligned). */
  numeric: boolean[]
  /** The same table with full-precision numbers, for CSV and Excel files. */
  sheet: Worksheet
}

export interface ViewTable {
  table: TableData
  /** What a heading means, shown when pointing at it; by column. */
  titles?: (string | undefined)[]
  /** A heading above the table when a result has several. */
  caption?: string
}

export interface ViewGraph {
  /** Such as "Summary plot" or "Histogram of Bore". */
  title: string
  /** The whole picture. */
  drawing: Drawing
  /** The same picture in pieces (one per column) that a page break may separate; empty if it is one piece. */
  parts: Drawing[]
  /** How to read the graph, under it. */
  key?: string
}

export interface ResultView {
  tables: ViewTable[]
  graphs: ViewGraph[]
  /** The reading in words, a paragraph each. */
  explain: string[]
  glossary: { term: string; text: string }[]
}

/** Helpers every view uses: text in the chosen language. */
export const say = (lang: Lang) => (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars)

/** What a result shows, in one language. */
export function resultView(result: AnalysisResult, regional: Regional, lang: Lang): ResultView {
  switch (result.kind) {
    case 'descriptive':
      return descriptiveView(result, regional, lang)
    case 'graphical-summary':
      return graphicalSummaryView(result, regional, lang)
    case 'normality':
      return normalityView(result, regional, lang)
    case 'histogram':
      return histogramView(result, regional, lang)
    case 'boxplot':
    case 'individual-value':
      return groupedView(result, regional, lang)
    case 'time-series':
      return timeSeriesView(result, regional, lang)
    case 'control-chart':
      return controlChartView(result, regional, lang)
    case 'capability':
      return capabilityView(result, regional, lang)
    case 'run-chart':
      return runChartView(result, regional, lang)
    case 'pareto':
      return paretoView(result, regional, lang)
    case 'cause-effect':
      return causeEffectView(result, regional, lang)
    case 'chunky':
      return chunkyView(result, regional, lang)
    case 'probability-plot':
      return probabilityPlotView(result, regional, lang)
    case 'distribution-plot':
      return distributionPlotView(result, regional, lang)
    case 'dotplot':
      return dotplotView(result, regional, lang)
    case 'interval-plot':
      return intervalView(result, regional, lang)
    case 'scatterplot':
      return scatterView(result, regional, lang)
    case 'matrix-plot':
      return matrixView(result, regional, lang)
    case 'bubble-plot':
      return bubbleView(result, regional, lang)
    case 'bar-chart':
      return barChartView(result, regional, lang)
    case 'pie-chart':
      return pieChartView(result, regional, lang)
  }
}

/** A table of text rows: the first column names the row, the others hold numbers given as [shown, full]. */
export function numberTable(head: string[], rows: { name: string; cells: { shown: string; value: number | null }[] }[]): TableData {
  return {
    head,
    rows: rows.map((row) => [row.name, ...row.cells.map((cell) => cell.shown)]),
    numeric: head.map((_, i) => i > 0),
    sheet: {
      columns: [
        { name: head[0], type: 'text', values: rows.map((row) => row.name) },
        ...head.slice(1).map((name, i) => ({ name, type: 'numeric' as const, values: rows.map((row) => row.cells[i]?.value ?? null) })),
      ],
    },
  }
}
