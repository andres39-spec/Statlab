// Run charts as views: the chart with its median, tables of the runs about the median and the runs
// up or down with their approximate p-values, a reading in words and a glossary.
import { formatTick } from '../charts/axes'
import { controlChartPanels } from '../charts/controlChart'
import type { Regional } from '../data/regional'
import type { Lang } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { formatStatistic } from './descriptive'
import type { RunChartResult, RunChartRow } from './qualityResult'
import { say, type ResultView, type TableData } from './view'

type Say = ReturnType<typeof say>

const capitalized = (text: string) => text.charAt(0).toUpperCase() + text.slice(1)

/** A table of text cells, with the numbers kept at full precision for files. */
export function cellsTable(head: string[], rows: { cells: string[]; values: (number | null)[] }[], numeric: boolean[]): TableData {
  return {
    head,
    rows: rows.map((row) => row.cells),
    numeric,
    sheet: {
      columns: head.map((name, i) =>
        numeric[i] ? { name, type: 'numeric' as const, values: rows.map((row) => row.values[i] ?? null) } : { name, type: 'text' as const, values: rows.map((row) => row.cells[i]) },
      ),
    },
  }
}

/** A p-value to 3 decimals, with the region's decimal mark. */
export const writeP = (value: number | null, regional: Regional) => (value === null ? '*' : formatTick(value, 3, regional.decimal))

function pointName(row: RunChartRow, i: number, t: Say): string {
  if (row.labels) return row.labels[i] || '*'
  return t(row.grouped ? results.rcPointSubgroup : results.ccPointObservation, { i: String(i + 1) })
}

function rowsText(row: RunChartRow, i: number, t: Say): string {
  const [first, last] = row.rows[i]
  return first === last ? t(results.ccRow, { first: String(first) }) : t(results.ccRows, { first: String(first), last: String(last) })
}

/** The reading of one chart's two tests. */
function reading(row: RunChartRow, regional: Regional, t: Say): string[] {
  const out: string[] = []
  const expected = (value: number) => formatTick(value, 1, regional.decimal)
  const { about, updown } = row
  if (about) {
    if (about.z === null) out.push(t(results.rcExplainNoAbout))
    else if ((about.clustering ?? 1) < 0.05) out.push(t(results.rcExplainClustering, { runs: String(about.runs), expected: expected(about.expected), p: writeP(about.clustering, regional) }))
    else if ((about.mixtures ?? 1) < 0.05) out.push(t(results.rcExplainMixtures, { runs: String(about.runs), expected: expected(about.expected), p: writeP(about.mixtures, regional) }))
    else out.push(t(results.rcExplainAboutRandom, { runs: String(about.runs), expected: expected(about.expected), p1: writeP(about.clustering, regional), p2: writeP(about.mixtures, regional) }))
    if (about.longest > 1) out.push(t(results.rcExplainLongest, { k: String(about.longest), from: pointName(row, about.first, t), to: pointName(row, about.last, t) }))
    if (about.onMedian === 1) out.push(t(results.rcExplainOnMedianOne))
    else if (about.onMedian > 1) out.push(t(results.rcExplainOnMedian, { k: String(about.onMedian) }))
  }
  if (updown) {
    if ((updown.trends ?? 1) < 0.05) out.push(t(results.rcExplainTrends, { runs: String(updown.runs), expected: expected(updown.expected), p: writeP(updown.trends, regional) }))
    else if ((updown.oscillation ?? 1) < 0.05) out.push(t(results.rcExplainOscillation, { runs: String(updown.runs), expected: expected(updown.expected), p: writeP(updown.oscillation, regional) }))
    else out.push(t(results.rcExplainUpDownRandom, { runs: String(updown.runs), expected: expected(updown.expected), p1: writeP(updown.trends, regional), p2: writeP(updown.oscillation, regional) }))
    if (updown.flat === 1) out.push(t(results.rcExplainFlatOne))
    else if (updown.flat > 1) out.push(t(results.rcExplainFlat, { k: String(updown.flat) }))
  }
  return out
}

export function runChartView(result: RunChartResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const graphs: ResultView['graphs'] = []
  const explain: string[] = []
  const aboutRows: { cells: string[]; values: (number | null)[] }[] = []
  const updownRows: { cells: string[]; values: (number | null)[] }[] = []
  let signal = false
  let few = false

  for (const row of result.rows) {
    const title = t(results.rcTitle, { name: row.name })
    const points = row.points.filter((value) => value !== null).length
    if (points === 0 || row.median === null) {
      explain.push(t(results.rcExplainNoData, { name: row.name }))
      continue
    }
    const decimals = row.decimals + (row.grouped ? 2 : 0)
    const write = (value: number | null) => (value === null ? '*' : formatTick(value, decimals, regional.decimal))
    const median = formatStatistic(row.median, 'Median', row.decimals, regional)
    explain.push(t(results.rcExplainPoints, { name: row.name, n: String(points), median }))
    if (row.grouped) explain.push(t(result.plot === 'median' ? results.rcExplainGroupedMedian : results.rcExplainGroupedMean))
    const parts = reading(row, regional, t)
    explain.push(...parts)
    if (row.missing === 1) explain.push(t(results.explainMissingOne))
    else if (row.missing > 1) explain.push(t(results.explainMissing, { missing: String(row.missing) }))
    const { about, updown } = row
    signal ||= [about?.clustering, about?.mixtures, updown?.trends, updown?.oscillation].some((p) => p !== null && p !== undefined && p < 0.05)
    few ||= points < 10

    if (about) {
      aboutRows.push({
        cells: [row.name, String(points), median, String(about.runs), formatTick(about.expected, 3, regional.decimal), String(about.longest), writeP(about.clustering, regional), writeP(about.mixtures, regional)],
        values: [null, points, row.median, about.runs, about.expected, about.longest, about.clustering, about.mixtures],
      })
    }
    if (updown) {
      updownRows.push({
        cells: [row.name, String(updown.runs), formatTick(updown.expected, 3, regional.decimal), String(updown.longest), writeP(updown.trends, regional), writeP(updown.oscillation, regional)],
        values: [null, updown.runs, updown.expected, updown.longest, updown.trends, updown.oscillation],
      })
    }

    const centerLabel = t(results.rcMedianLabel, { value: formatTick(row.median, row.decimals + 2, regional.decimal) })
    const [drawing] = controlChartPanels({
      title,
      label: t(results.rcLabel, { title, n: String(points), median, runs: about ? String(about.runs) : '*', updown: updown ? String(updown.runs) : '*' }),
      xTitle: t(row.grouped ? results.rcSubgroup : results.ccObservation),
      panels: [
        {
          yTitle: row.grouped ? t(result.plot === 'median' ? results.rcYMedian : results.rcYMean) : row.name,
          values: row.points,
          center: row.points.map(() => row.median),
          ucl: row.points.map(() => null),
          lcl: row.points.map(() => null),
          failures: row.points.map(() => []),
          labels: { ucl: null, center: centerLabel, lcl: null },
          tip: (i, value) => t(results.ccTip, { At: capitalized(pointName(row, i, t)), rows: rowsText(row, i, t), value: write(value) }),
          observations: row.observations ?? undefined,
        },
      ],
      stages: [],
      xLabels: row.labels,
      decimal: regional.decimal,
    })
    graphs.push({ title, drawing, parts: [], key: [t(results.rcKey), row.grouped ? t(results.rcKeyObservations) : ''].filter(Boolean).join(' ') })
  }
  if (signal) explain.push(t(results.rcExplainSignal))
  if (few) explain.push(t(results.rcExplainFew))

  const pTitle = t(results.rcPTitle)
  const aboutHead = [t(results.analysisVariable), t(results.rcPoints), t(results.statMedian), t(results.rcRuns), t(results.rcExpected), t(results.rcLongest), t(results.rcPClustering), t(results.rcPMixtures)]
  const updownHead = [t(results.analysisVariable), t(results.rcRuns), t(results.rcExpected), t(results.rcLongest), t(results.rcPTrends), t(results.rcPOscillation)]
  const tables: ResultView['tables'] = []
  if (aboutRows.length) {
    tables.push({
      caption: t(results.rcAboutCaption),
      table: cellsTable(aboutHead, aboutRows, aboutHead.map((_, i) => i > 0)),
      titles: [undefined, undefined, undefined, undefined, undefined, t(results.rcLongestTitle), pTitle, pTitle],
    })
  }
  if (updownRows.length) {
    tables.push({
      caption: t(results.rcUpDownCaption),
      table: cellsTable(updownHead, updownRows, updownHead.map((_, i) => i > 0)),
      titles: [undefined, undefined, undefined, t(results.rcLongestTitle), pTitle, pTitle],
    })
  }
  const glossary = [
    { term: t(results.rcGlossaryAboutTerm), text: t(results.rcGlossaryAbout) },
    { term: t(results.rcGlossaryUpDownTerm), text: t(results.rcGlossaryUpDown) },
    { term: t(results.rcGlossaryClusteringTerm), text: t(results.rcGlossaryClustering) },
    { term: t(results.rcGlossaryTrendsTerm), text: t(results.rcGlossaryTrends) },
  ]
  return { tables, graphs, explain, glossary }
}
