// The graphical summary as a view: one table with a column per variable, and for each variable a
// histogram with its normal curve, a boxplot on the same scale and the confidence intervals.
import { formatTick } from '../charts/axes'
import { histogramPanel, horizontalBox, intervalPanel, type Interval } from '../charts/histogram'
import { stackDrawings, type Drawing, type Shape } from '../charts/shapes'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { formatStatistic } from './descriptive'
import type { GraphicalSummaryResult, SummaryRow, SummaryStatistic } from './graphicalSummary'
import { formatP, pInWords, significant } from './normalityView'
import { say, type ResultView, type TableData } from './view'

type Format = 'count' | 'data' | 'square' | 'shape' | 'test' | 'p'

/** The rows of the table: one statistic, or an interval from two. */
type Line = { label: Localized; title?: Localized; stat: SummaryStatistic; format: Format } | { label: Localized; interval: [SummaryStatistic, SummaryStatistic] }

const LINES: Line[] = [
  { label: ui.summaryA2, stat: 'A2', format: 'test' },
  { label: ui.normalityPValue, stat: 'P', format: 'p' },
  { label: ui.statMean, stat: 'Mean', format: 'data' },
  { label: ui.statStDev, title: ui.statStDevTitle, stat: 'StDev', format: 'data' },
  { label: ui.summaryVariance, stat: 'Variance', format: 'square' },
  { label: ui.summarySkewness, stat: 'Skewness', format: 'shape' },
  { label: ui.summaryKurtosis, stat: 'Kurtosis', format: 'shape' },
  { label: ui.statN, title: ui.statNTitle, stat: 'N', format: 'count' },
  { label: ui.statNMissing, title: ui.statNMissingTitle, stat: 'N*', format: 'count' },
  { label: ui.statMinimum, stat: 'Minimum', format: 'data' },
  { label: ui.statQ1, title: ui.statQ1Title, stat: 'Q1', format: 'data' },
  { label: ui.statMedian, stat: 'Median', format: 'data' },
  { label: ui.statQ3, title: ui.statQ3Title, stat: 'Q3', format: 'data' },
  { label: ui.statMaximum, stat: 'Maximum', format: 'data' },
  { label: ui.summaryCiMean, interval: ['Mean lower', 'Mean upper'] },
  { label: ui.summaryCiMedian, interval: ['Median lower', 'Median upper'] },
  { label: ui.summaryCiStdev, interval: ['StDev lower', 'StDev upper'] },
]

function show(row: SummaryRow, stat: SummaryStatistic, format: Format, regional: Regional): string {
  const value = row.stats[stat]
  if (format === 'p') return formatP(row.p, regional)
  if (value === null) return '*'
  switch (format) {
    case 'count':
      return String(value)
    case 'data':
      return formatStatistic(value, 'Mean', row.decimals, regional)
    case 'square':
      return formatStatistic(value, 'Mean', Math.min(10, 2 * row.decimals + 1), regional)
    case 'shape':
      return formatTick(value, 4, regional.decimal)
    case 'test':
      return formatTick(value, 3, regional.decimal)
  }
}

function summaryTable(result: GraphicalSummaryResult, regional: Regional, lang: Lang): { table: TableData; titles: (string | undefined)[] } {
  const t = say(lang)
  const level = formatTick(result.confidence * 100, 0, regional.decimal)
  const head = [t(ui.summaryStatistic), ...result.rows.map((row) => row.name)]
  const rows = LINES.map((line) => {
    const label = t(line.label, { level })
    if ('interval' in line) {
      return [label, ...result.rows.map((row) => (row.stats[line.interval[0]] === null ? '*' : t(ui.summaryRange, { low: show(row, line.interval[0], 'data', regional), high: show(row, line.interval[1], 'data', regional) })))]
    }
    return [label, ...result.rows.map((row) => show(row, line.stat, line.format, regional))]
  })
  // For files: every number at full precision, intervals as two rows; a p-value bound (<0.005) as its value.
  const sheetLines = LINES.flatMap((line) => {
    const label = t(line.label, { level })
    if ('interval' in line) {
      return [
        { label: t(ui.summaryLower, { name: label }), values: result.rows.map((row) => row.stats[line.interval[0]]) },
        { label: t(ui.summaryUpper, { name: label }), values: result.rows.map((row) => row.stats[line.interval[1]]) },
      ]
    }
    return [{ label, values: result.rows.map((row) => row.stats[line.stat]) }]
  })
  const table: TableData = {
    head,
    rows,
    numeric: head.map((_, i) => i > 0),
    sheet: {
      columns: [
        { name: head[0], type: 'text', values: sheetLines.map((line) => line.label) },
        ...result.rows.map((row, i) => ({ name: row.name, type: 'numeric' as const, values: sheetLines.map((line) => line.values[i]) })),
      ],
    },
  }
  const titles = LINES.map((line) => ('title' in line && line.title ? t(line.title) : undefined))
  return { table, titles: [undefined, ...titles] }
}

/** One variable's picture: histogram and normal curve, the boxplot under it on the same scale, then the intervals. */
function summaryDrawing(row: SummaryRow, confidence: number, regional: Regional, lang: Lang): Drawing | null {
  const t = say(lang)
  const s = row.stats
  if (s.N === 0 || s.N === null || s.Q1 === null || s.Median === null || s.Q3 === null || s.Mean === null) return null
  const level = formatTick(confidence * 100, 0, regional.decimal)
  const data = (value: number | null) => (value === null ? '*' : formatStatistic(value, 'Mean', row.decimals, regional))
  const edge = (value: number) => {
    const text = String(Number(value.toFixed(Math.min(10, row.decimals + 2))))
    return regional.decimal === ',' ? text.replace('.', ',') : text
  }
  const panel = histogramPanel({
    title: t(ui.summaryTitle, { name: row.name }),
    subtitle: s.A2 === null ? undefined : t(ui.summarySubtitle, { a2: formatTick(s.A2, 3, regional.decimal), p: formatP(row.p, regional) }),
    yTitle: t(ui.frequency),
    label: '',
    bins: row.bins,
    fit: s.StDev !== null && s.StDev > 0 ? { mean: s.Mean, stdev: s.StDev, n: s.N } : null,
    tip: (low, high, count) => t(ui.barTip, { low: edge(low), high: edge(high), count: String(count) }),
    decimal: regional.decimal,
    height: 300,
  })
  const width = panel.width
  const strip: Shape[] = horizontalBox(
    panel.frame.x,
    24,
    11,
    { q1: s.Q1, median: s.Median, q3: s.Q3, low: s['Whisker low'] ?? s.Minimum ?? s.Q1, high: s['Whisker high'] ?? s.Maximum ?? s.Q3, outliers: row.outliers },
    (value) => t(ui.outlierTip, { value: formatTick(value, row.decimals, regional.decimal) }),
  )
  const parts: Drawing[] = [
    { width, height: panel.height, label: '', fontSize: 12, shapes: panel.shapes },
    { width, height: 48, label: '', fontSize: 12, shapes: strip },
  ]
  const intervals: Interval[] = []
  const add = (name: Localized, center: number | null, low: number | null, high: number | null) => {
    if (center === null || low === null || high === null) return
    const label = t(name)
    intervals.push({ label, center, low, high, tip: t(ui.intervalTip, { name: label, center: data(center), level, low: data(low), high: data(high) }) })
  }
  add(ui.summaryMean, s.Mean, s['Mean lower'], s['Mean upper'])
  add(ui.summaryMedian, s.Median, s['Median lower'], s['Median upper'])
  if (intervals.length) parts.push(intervalPanel({ title: t(ui.summaryIntervals, { level }), intervals, width, decimal: regional.decimal }))
  const label = t(ui.summaryLabel, {
    name: row.name,
    level,
    meanLow: data(s['Mean lower']),
    meanHigh: data(s['Mean upper']),
    medianLow: data(s['Median lower']),
    medianHigh: data(s['Median upper']),
  })
  return stackDrawings(parts, label)
}

function explain(row: SummaryRow, confidence: number, regional: Regional, lang: Lang): string {
  const t = say(lang)
  const s = row.stats
  const n = s.N ?? 0
  const data = (value: number | null) => (value === null ? '*' : formatStatistic(value, 'Mean', row.decimals, regional))
  const sentences: string[] = []
  if (n === 0) return t(ui.explainEmpty, { name: row.name })
  sentences.push(n === 1 ? t(ui.explainCountOne, { name: row.name }) : t(ui.explainCount, { name: row.name, n: String(n) }))
  const missing = s['N*'] ?? 0
  if (missing === 1) sentences.push(t(ui.explainMissingOne))
  else if (missing > 1) sentences.push(t(ui.explainMissing, { missing: String(missing) }))
  if (row.p) sentences.push(t(significant(row.p) ? ui.summaryExplainNotNormal : ui.summaryExplainNormal, { p: pInWords(row.p, regional, lang) }))
  if (s.Skewness !== null && n >= 10) {
    const skew = formatTick(s.Skewness, 2, regional.decimal)
    if (s.Skewness > 0.5) sentences.push(t(ui.summaryExplainSkewRight, { skew }))
    else if (s.Skewness < -0.5) sentences.push(t(ui.summaryExplainSkewLeft, { skew }))
  }
  if (s.Kurtosis !== null && n >= 20) {
    const kurtosis = formatTick(s.Kurtosis, 2, regional.decimal)
    if (s.Kurtosis > 1) sentences.push(t(ui.summaryExplainHeavy, { kurtosis }))
    else if (s.Kurtosis < -1) sentences.push(t(ui.summaryExplainLight, { kurtosis }))
  }
  if (s['Mean lower'] !== null && s['StDev lower'] !== null) {
    sentences.push(
      t(ui.summaryExplainIntervals, {
        level: formatTick(confidence * 100, 0, regional.decimal),
        meanLow: data(s['Mean lower']),
        meanHigh: data(s['Mean upper']),
        sdLow: data(s['StDev lower']),
        sdHigh: data(s['StDev upper']),
      }),
    )
    if (s['Median lower'] !== null) sentences.push(t(ui.summaryExplainMedian, { low: data(s['Median lower']), high: data(s['Median upper']) }))
  }
  if (row.outliers.length) {
    const values = row.outliers
      .slice(0, 5)
      .map((value) => formatTick(value, row.decimals, regional.decimal))
      .join(regional.decimal === ',' ? '; ' : ', ') + (row.outliers.length > 5 ? ' …' : '')
    sentences.push(row.outliers.length === 1 ? t(ui.summaryExplainOutliersOne, { values }) : t(ui.summaryExplainOutliers, { count: String(row.outliers.length), values }))
  }
  return sentences.join(' ')
}

export function graphicalSummaryView(result: GraphicalSummaryResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { table, titles } = summaryTable(result, regional, lang)
  const graphs = result.rows.flatMap((row) => {
    const drawing = summaryDrawing(row, result.confidence, regional, lang)
    return drawing ? [{ title: t(ui.summaryTitle, { name: row.name }), drawing, parts: [], key: t(ui.summaryKey) }] : []
  })
  return {
    tables: [{ table, titles }],
    graphs,
    explain: result.rows.map((row) => explain(row, result.confidence, regional, lang)),
    glossary: [
      { term: 'A²', text: t(ui.glossaryAd) },
      { term: t(ui.normalityPValue), text: t(ui.glossaryPValue) },
      { term: t(ui.summaryVariance), text: t(ui.glossaryVariance) },
      { term: t(ui.summarySkewness), text: t(ui.glossarySkewness) },
      { term: t(ui.summaryKurtosis), text: t(ui.glossaryKurtosis) },
      { term: t(ui.glossaryCiTerm), text: t(ui.glossaryCi) },
    ],
  }
}
