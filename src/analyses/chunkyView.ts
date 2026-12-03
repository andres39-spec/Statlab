// Chunky-data checks as views: the range chart with the values the range can take, tables of the
// increment and of the count within the limits, and a verdict in words by Wheeler's rule.
import { formatTick } from '../charts/axes'
import { controlChartPanels } from '../charts/controlChart'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { formatStatistic } from './descriptive'
import type { ChunkyResult, ChunkyRow, ChunkyVerdict } from './qualityResult'
import { cellsTable } from './runChartView'
import { say, type ResultView } from './view'

/** Possible values drawn as lines on the chart, up to this many. */
const MOST_LEVELS = 40

const VERDICT: Record<ChunkyVerdict, Localized> = {
  adequate: results.ckAdequate,
  borderline: results.ckBorderline,
  chunky: results.ckChunky,
  severe: results.ckSevere,
}

const EXPLAIN: Record<ChunkyVerdict, Localized> = {
  adequate: results.ckExplainAdequate,
  borderline: results.ckExplainBorderline,
  chunky: results.ckExplainChunky,
  severe: results.ckExplainSevere,
}

const capitalized = (text: string) => text.charAt(0).toUpperCase() + text.slice(1)

/** A number as written, to 12 significant digits, with the region's decimal mark. */
const plain = (value: number, regional: Regional) => {
  const text = String(Number(value.toPrecision(12)))
  return regional.decimal === ',' ? text.replace('.', ',') : text
}

/** The multiples of the increment within the widest limits, or null when there are too many to draw. */
function levelsOf(row: ChunkyRow): number[] | null {
  if (row.increment === null || row.limits.length === 0) return null
  const lo = Math.min(...row.limits.map((limits) => limits.lcl ?? 0))
  const hi = Math.max(...row.limits.map((limits) => limits.ucl ?? 0))
  const first = Math.ceil(lo / row.increment - 1e-9)
  const last = Math.floor(hi / row.increment + 1e-9)
  if (last - first + 1 > MOST_LEVELS) return null
  return Array.from({ length: Math.max(0, last - first + 1) }, (_, k) => (first + k) * row.increment!)
}

export function chunkyView(result: ChunkyResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const graphs: ResultView['graphs'] = []
  const explain: string[] = []
  const dataRows: { cells: string[]; values: (number | null)[] }[] = []
  const limitRows: { cells: string[]; values: (number | null)[] }[] = []

  for (const row of result.rows) {
    const increment = row.increment === null ? '*' : plain(row.increment, regional)
    const n = row.n
    dataRows.push({
      cells: [row.name, String(n), row.given && row.increment !== null ? t(results.ckGiven, { value: increment }) : increment, String(row.distinct), formatStatistic(row.sigma, 'Mean', row.decimals, regional)],
      values: [null, n, row.increment, row.distinct, row.sigma],
    })
    if (n === 0) {
      explain.push(t(results.rcExplainNoData, { name: row.name }))
      continue
    }
    if (row.increment === null && !row.given) explain.push(t(results.ckExplainConstant, { name: row.name, n: String(n) }))
    else explain.push(t(row.given ? results.ckExplainGiven : results.ckExplainIncrement, { name: row.name, increment, distinct: String(row.distinct), n: String(n) }))
    if (row.limits.length === 0) {
      explain.push(t(results.ckExplainNoRanges, { name: row.name }))
      continue
    }

    const decimals = row.decimals + 2
    const write = (value: number | null) => (value === null ? '*' : formatTick(value, decimals, regional.decimal))
    for (const limits of row.limits) {
      const kind = row.individual ? t(results.ckMoving) : t(results.ckSubgroupsOf, { n: String(limits.n) })
      limitRows.push({
        cells: [row.name, kind, String(limits.ranges), String(limits.zeros), write(limits.lcl), write(limits.ucl), String(limits.values), t(VERDICT[limits.verdict])],
        values: [null, null, limits.ranges, limits.zeros, limits.lcl, limits.ucl, limits.values, null],
      })
      const threshold = limits.n === 2 ? 3 : 4
      const count = limits.verdict === 'severe' ? t(limits.values === 1 ? results.ckValuesOne : results.ckValuesMany, { count: String(limits.values) }) : String(limits.values)
      explain.push(t(EXPLAIN[limits.verdict], { kind, ucl: write(limits.ucl), count, borderline: String(threshold + 1) }))
      if (limits.zeros > 0) explain.push(t(results.ckExplainZeros, { zeros: String(limits.zeros), ranges: String(limits.ranges) }))
    }
    if (row.missing === 1) explain.push(t(results.explainMissingOne))
    else if (row.missing > 1) explain.push(t(results.explainMissing, { missing: String(row.missing) }))

    // The range chart, with the possible values of the range drawn across it.
    const title = t(row.individual ? results.ckChartTitleMR : results.ckChartTitle, { name: row.name })
    const levels = levelsOf(row)
    const last = (list: readonly (number | null)[]) => [...list].reverse().find((value) => value !== null) ?? null
    const line = (name: Localized, value: number | null) => (value === null ? null : t(results.ccLineLabel, { line: t(name), value: write(value) }))
    const pointName = (i: number) => (row.labels ? row.labels[i] || '*' : t(row.individual ? results.ccPointObservation : results.ccPointSample, { i: String(i + 1) }))
    const rowsText = (i: number) => {
      const [first, lastRow] = row.rows[i]
      return first === lastRow ? t(results.ccRow, { first: String(first) }) : t(results.ccRows, { first: String(first), last: String(lastRow) })
    }
    const ranges = row.limits.reduce((sum, limits) => sum + limits.ranges, 0)
    const [drawing] = controlChartPanels({
      title,
      label: t(results.ckLabel, { title, n: String(ranges), count: String(row.limits[0].values), ucl: write(row.limits[0].ucl) }),
      xTitle: t(row.individual ? results.ccObservation : results.ccSample),
      panels: [
        {
          yTitle: t(row.individual ? results.ccYMR : results.ccYR),
          values: row.ranges,
          center: row.center,
          ucl: row.ucl,
          lcl: row.lcl,
          failures: row.ranges.map(() => []),
          labels: { ucl: line(results.ccUcl, last(row.ucl)), center: line(results.ccCl, last(row.center)), lcl: line(results.ccLcl, last(row.lcl)) },
          tip: (i, value) => t(results.ccTip, { At: capitalized(pointName(i)), rows: rowsText(i), value: formatTick(value, row.decimals, regional.decimal) }),
          levels: levels ?? undefined,
        },
      ],
      stages: [],
      xLabels: row.labels,
      decimal: regional.decimal,
    })
    graphs.push({ title, drawing, parts: [], key: levels ? t(results.ckKey, { increment }) : t(results.ckKeyMany) })
  }
  if (limitRows.length > 0) explain.push(t(results.ckExplainRule))

  const dataHead = [t(results.analysisVariable), t(results.statN), t(results.ckIncrement), t(results.ckDistinct), t(results.ccSigmaWithin)]
  const limitHead = [t(results.analysisVariable), t(results.ckRangesOf), t(results.ckRanges), t(results.ckZeros), t(results.ccLclHead), t(results.ccUclHead), t(results.ckValues), t(results.ckVerdict)]
  const tables: ResultView['tables'] = [
    {
      caption: t(results.ckDataCaption),
      table: cellsTable(dataHead, dataRows, [false, true, true, true, true]),
      titles: [undefined, t(results.statNTitle), t(results.ckIncrementTitle), undefined, t(results.ccSigmaWithinTitle)],
    },
  ]
  if (limitRows.length > 0) {
    tables.push({
      caption: t(results.ckLimitsCaption),
      table: cellsTable(limitHead, limitRows, [false, false, true, true, true, true, true, false]),
      titles: [undefined, undefined, undefined, undefined, undefined, undefined, t(results.ckValuesTitle), undefined],
    })
  }
  const glossary = [
    { term: t(results.ckGlossaryIncrementTerm), text: t(results.ckGlossaryIncrement) },
    { term: t(results.ckGlossaryChunkyTerm), text: t(results.ckGlossaryChunky) },
    { term: t(results.ckGlossaryValuesTerm), text: t(results.ckGlossaryValues) },
  ]
  return { tables, graphs, explain, glossary }
}
