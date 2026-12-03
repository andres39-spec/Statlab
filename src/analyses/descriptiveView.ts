// Descriptive statistics as a view: the table, the summary plot of each column, the reading in
// words and what each statistic means.
import { stackDrawings, type Drawing } from '../charts/shapes'
import { summaryPlotDrawing } from '../charts/summaryPlot'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { formatStatistic, STATISTICS, type DescriptiveResult, type Statistic } from './descriptive'
import { explainDescriptive } from './explain'
import { say, type ResultView, type TableData } from './view'

export const HEADERS: Record<Statistic, { label: Localized; title?: Localized }> = {
  N: { label: ui.statN, title: ui.statNTitle },
  'N*': { label: ui.statNMissing, title: ui.statNMissingTitle },
  Mean: { label: ui.statMean },
  'SE Mean': { label: ui.statSEMean, title: ui.statSEMeanTitle },
  StDev: { label: ui.statStDev, title: ui.statStDevTitle },
  Minimum: { label: ui.statMinimum },
  Q1: { label: ui.statQ1, title: ui.statQ1Title },
  Median: { label: ui.statMedian },
  Q3: { label: ui.statQ3, title: ui.statQ3Title },
  Maximum: { label: ui.statMaximum },
}

/** The statistics that the glossary defines, each with the table's own heading. */
const GLOSSARY: { terms: Statistic[]; text: Localized }[] = [
  { terms: ['N'], text: ui.glossaryN },
  { terms: ['N*'], text: ui.glossaryNMissing },
  { terms: ['Mean'], text: ui.glossaryMean },
  { terms: ['SE Mean'], text: ui.glossarySEMean },
  { terms: ['StDev'], text: ui.glossaryStDev },
  { terms: ['Q1', 'Median', 'Q3'], text: ui.glossaryQuartiles },
  { terms: ['Minimum', 'Maximum'], text: ui.glossaryExtremes },
]

/** One row per variable, one column per statistic: shown numbers, and full numbers for files. */
export function descriptiveTable(result: DescriptiveResult, regional: Regional, lang: Lang): TableData {
  const t = say(lang)
  const head = [t(ui.analysisVariable), ...STATISTICS.map((statistic) => t(HEADERS[statistic].label))]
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

/** The summary plot of each column that has one. */
export function descriptiveDrawings(result: DescriptiveResult, regional: Regional, lang: Lang): Drawing[] {
  const t = say(lang)
  return result.rows.flatMap((row) => {
    const { Minimum: min, Q1: q1, Median: median, Q3: q3, Maximum: max, Mean: mean } = row.stats
    const show = (value: number | null) => formatStatistic(value, 'Mean', row.decimals, regional)
    const label = t(ui.summaryPlotLabel, { name: row.name, min: show(min), q1: show(q1), median: show(median), q3: show(q3), max: show(max), mean: show(mean) })
    const drawing = summaryPlotDrawing({ min, q1, median, q3, max, mean }, { name: row.name, label, decimal: regional.decimal })
    return drawing ? [drawing] : []
  })
}

export function descriptiveView(result: DescriptiveResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const parts = descriptiveDrawings(result, regional, lang)
  const drawing = stackDrawings(parts, parts.map((part) => part.label).join(' '))
  return {
    tables: [{ table: descriptiveTable(result, regional, lang), titles: [undefined, ...STATISTICS.map((s) => (HEADERS[s].title ? t(HEADERS[s].title) : undefined))] }],
    graphs: drawing ? [{ title: t(ui.summaryPlotTitle), drawing, parts: parts.length > 1 ? parts : [], key: t(ui.summaryPlotKey) }] : [],
    explain: result.rows.map((row) =>
      explainDescriptive(row, regional)
        .map((sentence) => t(sentence.text, sentence.vars))
        .join(' '),
    ),
    glossary: GLOSSARY.map(({ terms, text }) => ({ term: terms.map((term) => t(HEADERS[term].label)).join(', '), text: t(text) })),
  }
}
