// The Graph menu's core graphs as views: a small table of the numbers behind each graph, the graphs,
// a reading in words and a glossary.
import { formatTick } from '../charts/axes'
import { boxplotDrawing, individualValueDrawing, type PointGroup, type VerticalBox } from '../charts/groups'
import { histogramDrawing } from '../charts/histogram'
import type { Drawing } from '../charts/shapes'
import { timeSeriesDrawing } from '../charts/timeSeries'
import type { Regional } from '../data/regional'
import type { Lang } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { ui } from '../i18n/strings'
import { formatStatistic } from './descriptive'
import type { GroupedResult, GroupRow, HistogramResult, HistogramRow, TimeSeriesResult } from './graphsResult'
import { say, type ResultView, type TableData, type ViewGraph } from './view'

type Cell = { shown: string; value: number | null }

/** A table whose first `labels` columns name the row and whose other columns hold numbers. */
function table(head: string[], labels: number, rows: { names: string[]; cells: Cell[] }[]): TableData {
  return {
    head,
    rows: rows.map((row) => [...row.names, ...row.cells.map((cell) => cell.shown)]),
    numeric: head.map((_, i) => i >= labels),
    sheet: {
      columns: [
        ...head.slice(0, labels).map((name, i) => ({ name, type: 'text' as const, values: rows.map((row) => row.names[i]) })),
        ...head.slice(labels).map((name, i) => ({ name, type: 'numeric' as const, values: rows.map((row) => row.cells[i]?.value ?? null) })),
      ],
    },
  }
}

/** Numbers as the region writes them: statistics with two more decimals than the data, values as recorded. */
function formats(regional: Regional) {
  const stat = (value: number | null, decimals: number) => formatStatistic(value, 'Mean', decimals, regional)
  const data = (value: number | null, decimals: number) => (value === null ? '*' : formatTick(value, decimals, regional.decimal))
  const count = (value: number): Cell => ({ shown: String(value), value })
  const cell = (value: number | null, decimals: number): Cell => ({ shown: stat(value, decimals), value })
  return { stat, data, count, cell }
}

/** A list of values for a sentence, at most five. */
function listed(values: readonly number[], decimals: number, regional: Regional): string {
  const text = values
    .slice(0, 5)
    .map((value) => formatTick(value, decimals, regional.decimal))
    .join(regional.decimal === ',' ? '; ' : ', ')
  return values.length > 5 ? `${text} …` : text
}

function missingSentence(missing: number, t: ReturnType<typeof say>): string[] {
  return missing === 1 ? [t(results.explainMissingOne)] : missing > 1 ? [t(results.explainMissing, { missing: String(missing) })] : []
}

// ——— Histogram ———

function edgeText(value: number, decimals: number, regional: Regional): string {
  const text = String(Number(value.toFixed(Math.min(10, decimals + 2))))
  return regional.decimal === ',' ? text.replace('.', ',') : text
}

function tallest(row: HistogramRow): number {
  let best = 0
  row.bins.counts.forEach((count, i) => {
    if (count > row.bins.counts[best]) best = i
  })
  return best
}

export function histogramView(result: HistogramResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { stat, count, cell } = formats(regional)
  const head = [t(results.graphVariable), t(results.statN), t(results.statNMissing), t(results.statMean), t(results.statStDev), t(results.summarySkewness)]
  const tableData = table(
    head,
    1,
    result.rows.map((row) => ({
      names: [row.name],
      cells: [count(row.n), count(row.missing), cell(row.mean, row.decimals), cell(row.stdev, row.decimals), { shown: row.skewness === null ? '*' : formatTick(row.skewness, 4, regional.decimal), value: row.skewness }],
    })),
  )
  const graphs: ViewGraph[] = []
  const explain: string[] = []
  for (const row of result.rows) {
    const edge = (value: number) => edgeText(value, row.decimals, regional)
    if (row.n === 0 || row.bins.counts.length === 0) {
      explain.push(t(results.graphExplainEmpty, { name: row.name }))
      continue
    }
    const { edges, counts } = row.bins
    const top = tallest(row)
    const fit = result.fit && row.mean !== null && row.stdev !== null && row.stdev > 0 ? { mean: row.mean, stdev: row.stdev, n: row.n } : null
    const title = t(results.histogramTitle, { name: row.name })
    const vars = {
      name: row.name,
      n: String(row.n),
      bars: String(counts.length),
      width: edge(edges[1] - edges[0]),
      low: edge(edges[0]),
      high: edge(edges.at(-1)!),
      barLow: edge(edges[top]),
      barHigh: edge(edges[top + 1]),
      count: String(counts[top]),
    }
    const drawing = histogramDrawing({
      title,
      subtitle: fit ? t(results.normalityPlotSubtitle, { mean: stat(fit.mean, row.decimals), stdev: stat(fit.stdev, row.decimals), n: String(row.n) }) : undefined,
      xTitle: row.name,
      yTitle: t(results.frequency),
      label: t(results.histogramLabel, vars),
      bins: row.bins,
      fit,
      tip: (low, high, n) => t(results.barTip, { low: edge(low), high: edge(high), count: String(n) }),
      decimal: regional.decimal,
    })
    graphs.push({ title, drawing, parts: [], key: [t(results.histogramKey), fit ? t(results.histogramKeyFit) : ''].filter(Boolean).join(' ') })
    const sentences =
      row.stdev === 0 && row.mean !== null
        ? [t(results.histogramExplainSame, { n: String(row.n), name: row.name, value: formatTick(row.mean, row.decimals, regional.decimal) })]
        : [t(results.histogramExplain, vars)]
    sentences.push(...missingSentence(row.missing, t))
    if (fit) sentences.push(t(results.histogramExplainFit, { mean: stat(fit.mean, row.decimals), stdev: stat(fit.stdev, row.decimals) }))
    if (row.skewness !== null && row.n >= 10) {
      const skew = formatTick(row.skewness, 2, regional.decimal)
      if (row.skewness > 0.5) sentences.push(t(results.summaryExplainSkewRight, { skew }))
      else if (row.skewness < -0.5) sentences.push(t(results.summaryExplainSkewLeft, { skew }))
    }
    if (row.n < 20 && row.stdev !== 0) sentences.push(t(results.histogramExplainFew))
    explain.push(sentences.join(' '))
  }
  const glossary = [
    { term: t(results.glossaryBarTerm), text: t(results.glossaryBar) },
    ...(result.fit ? [{ term: t(results.glossaryNormalCurveTerm), text: t(results.glossaryNormalCurve) }] : []),
    { term: t(results.summarySkewness), text: t(results.glossarySkewness) },
  ]
  return { tables: [{ table: tableData, titles: [undefined, t(results.statNTitle), t(results.statNMissingTitle), undefined, t(results.statStDevTitle)] }], graphs, explain, glossary }
}

// ——— Boxplot and individual value plot ———

/** What names a box: its variable, or its group when the graph is of one variable by group. */
const boxName = (row: GroupRow) => (row.group === null ? row.variable : `${row.variable}, ${row.group}`)
const axisLabel = (row: GroupRow) => row.group ?? row.variable

/** The graphs: one for all variables side by side, or one per variable, by group. */
function graphSets(result: GroupedResult): { variable: string | null; rows: GroupRow[] }[] {
  if (result.groupName === null) return [{ variable: null, rows: result.rows }]
  const variables = [...new Set(result.rows.map((row) => row.variable))]
  return variables.map((variable) => ({ variable, rows: result.rows.filter((row) => row.variable === variable) }))
}

function valueRange(rows: readonly GroupRow[]): [number, number] | null {
  let lo = Infinity
  let hi = -Infinity
  for (const row of rows) {
    if (row.minimum !== null) lo = Math.min(lo, row.minimum)
    if (row.maximum !== null) hi = Math.max(hi, row.maximum)
  }
  return lo <= hi ? [lo, hi] : null
}

export function groupedView(result: GroupedResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { stat, data, count, cell } = formats(regional)
  const box = result.kind === 'boxplot'
  const grouped = result.groupName !== null
  const names = grouped ? [t(results.graphVariable), result.groupName!] : [t(results.graphVariable)]
  const head = box
    ? [...names, t(results.statN), t(results.statNMissing), t(results.statMinimum), t(results.statQ1), t(results.statMedian), t(results.statQ3), t(results.statMaximum), t(results.graphIqr), t(results.graphOutliers)]
    : [...names, t(results.statN), t(results.statNMissing), t(results.statMean), t(results.statStDev), t(results.statMinimum), t(results.statMedian), t(results.statMaximum)]
  const tableData = table(
    head,
    names.length,
    result.rows.map((row) => {
      const d = row.decimals
      const iqr = row.q1 === null || row.q3 === null ? null : row.q3 - row.q1
      const cells = box
        ? [count(row.n), count(row.missing), cell(row.minimum, d), cell(row.q1, d), cell(row.median, d), cell(row.q3, d), cell(row.maximum, d), cell(iqr, d), count(row.outliers.length)]
        : [count(row.n), count(row.missing), cell(row.mean, d), cell(row.stdev, d), cell(row.minimum, d), cell(row.median, d), cell(row.maximum, d)]
      return { names: grouped ? [row.variable, row.group ?? ''] : [row.variable], cells }
    }),
  )
  const titles = [...names.map(() => undefined), t(results.statNTitle), t(results.statNMissingTitle), ...(box ? [undefined, t(results.statQ1Title), undefined, t(results.statQ3Title), undefined, t(results.graphIqrTitle)] : [undefined, t(results.statStDevTitle)])]

  const graphs: ViewGraph[] = []
  for (const set of graphSets(result)) {
    const range = valueRange(set.rows)
    if (!range) continue
    const variables = [...new Set(set.rows.map((row) => row.variable))]
    const name = set.variable ?? variables.join(', ')
    const title = grouped ? t(box ? results.boxplotTitleBy : results.ivpTitleBy, { name, group: result.groupName! }) : t(box ? results.boxplotTitle : results.ivpTitle, { name })
    const frameInput = {
      title,
      xTitle: grouped ? result.groupName! : undefined,
      yTitle: variables.length === 1 ? variables[0] : t(results.graphData),
      labels: set.rows.map(axisLabel),
      lo: range[0],
      hi: range[1],
      decimal: regional.decimal,
    }
    const meanTip = (row: GroupRow) => t(results.meanTip, { name: boxName(row), mean: stat(row.mean, row.decimals) })
    let drawing: Drawing
    if (box) {
      const boxes: (VerticalBox | null)[] = set.rows.map((row) =>
        row.q1 === null || row.median === null || row.q3 === null || row.low === null || row.high === null
          ? null
          : {
              q1: row.q1,
              median: row.median,
              q3: row.q3,
              low: row.low,
              high: row.high,
              mean: result.showMean ? row.mean : null,
              outliers: row.outliers,
              tip: t(results.boxTip, { name: boxName(row), n: String(row.n), q1: stat(row.q1, row.decimals), median: stat(row.median, row.decimals), q3: stat(row.q3, row.decimals) }),
              outlierTip: (value) => t(results.outlierTip, { value: data(value, row.decimals) }),
              meanTip: meanTip(row),
            },
      )
      const parts = set.rows
        .filter((row) => row.median !== null)
        .map((row) =>
          t(results.boxLabelPart, {
            name: axisLabel(row),
            median: stat(row.median, row.decimals),
            q1: stat(row.q1, row.decimals),
            q3: stat(row.q3, row.decimals),
            low: data(row.low, row.decimals),
            high: data(row.high, row.decimals),
            outliers: String(row.outliers.length),
          }),
        )
      drawing = boxplotDrawing({ ...frameInput, label: `${title}. ${parts.join('; ')}.`, boxes })
    } else {
      const groups: PointGroup[] = set.rows.map((row) => ({
        values: row.values ?? [],
        mean: result.showMean ? row.mean : null,
        tip: (value) => t(results.valueTip, { name: boxName(row), value: data(value, row.decimals) }),
        meanTip: meanTip(row),
      }))
      const parts = set.rows
        .filter((row) => row.n > 0)
        .map((row) => t(results.ivpLabelPart, { name: axisLabel(row), n: String(row.n), min: data(row.minimum, row.decimals), max: data(row.maximum, row.decimals), mean: stat(row.mean, row.decimals) }))
      drawing = individualValueDrawing({ ...frameInput, label: `${title}. ${parts.join('; ')}.`, groups })
    }
    const key = [t(box ? results.boxplotKey : results.ivpKey), result.showMean ? t(results.graphMeanKey) : ''].filter(Boolean).join(' ')
    graphs.push({ title, drawing, parts: [], key })
  }

  return { tables: [{ table: tableData, titles }], graphs, explain: groupedExplain(result, regional, lang), glossary: groupedGlossary(result, lang) }
}

/** A paragraph per graph: each box or group in a sentence (up to 12), then how they compare. */
function groupedExplain(result: GroupedResult, regional: Regional, lang: Lang): string[] {
  const t = say(lang)
  const { stat, data } = formats(regional)
  const box = result.kind === 'boxplot'
  return graphSets(result).map((set) => {
    const sentences: string[] = []
    const present = set.rows.filter((row) => row.n > 0)
    for (const row of set.rows.length <= 12 ? set.rows : []) {
      const name = boxName(row)
      if (row.n === 0) {
        sentences.push(t(results.graphExplainEmpty, { name }))
        continue
      }
      if (box) {
        if (row.n < 5) sentences.push(t(results.boxExplainFew, { name, n: String(row.n) }))
        else sentences.push(t(results.boxExplain, { name, median: stat(row.median, row.decimals), q1: stat(row.q1, row.decimals), q3: stat(row.q3, row.decimals), low: data(row.low, row.decimals), high: data(row.high, row.decimals) }))
      } else if (row.n === 1) sentences.push(t(results.ivpExplainOne, { name, value: data(row.minimum, row.decimals) }))
      else sentences.push(t(results.ivpExplain, { name, n: String(row.n), min: data(row.minimum, row.decimals), max: data(row.maximum, row.decimals), mean: stat(row.mean, row.decimals) }))
      sentences.push(...missingSentence(row.missing, t))
    }
    if (box) {
      const outliers = set.rows.flatMap((row) => row.outliers.map((value) => ({ value, decimals: row.decimals })))
      if (outliers.length) {
        const decimals = Math.max(...outliers.map((o) => o.decimals))
        const values = listed(
          outliers.map((o) => o.value),
          decimals,
          regional,
        )
        sentences.push(outliers.length === 1 ? t(results.summaryExplainOutliersOne, { values }) : t(results.summaryExplainOutliers, { count: String(outliers.length), values }))
      }
    }
    if (present.length > 1) {
      const key = (row: GroupRow) => (box ? row.median : row.mean) ?? 0
      const low = present.reduce((a, b) => (key(b) < key(a) ? b : a))
      const high = present.reduce((a, b) => (key(b) > key(a) ? b : a))
      // Equal medians (or means) leave nothing to compare.
      if (key(low) !== key(high)) sentences.push(
        t(box ? results.boxExplainCompare : results.ivpExplainCompare, {
          low: stat(key(low), low.decimals),
          lowName: axisLabel(low),
          high: stat(key(high), high.decimals),
          highName: axisLabel(high),
        }),
      )
    }
    return sentences.join(' ')
  })
}

function groupedGlossary(result: GroupedResult, lang: Lang): ResultView['glossary'] {
  const t = say(lang)
  if (result.kind === 'boxplot') {
    return [
      { term: t(results.glossaryBoxTerm), text: t(results.glossaryBox) },
      { term: t(results.glossaryWhiskerTerm), text: t(results.glossaryWhisker) },
      { term: t(results.glossaryOutlierTerm), text: t(results.glossaryOutlier) },
    ]
  }
  return [
    { term: t(results.glossaryIndividualValueTerm), text: t(results.glossaryIndividualValue) },
    { term: t(results.statMean), text: t(results.glossaryMean) },
    { term: t(results.statStDev), text: t(results.glossaryStDev) },
  ]
}

// ——— Time series plot ———

export function timeSeriesView(result: TimeSeriesResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { stat, data, count, cell } = formats(regional)
  const head = [t(ui.graphSeries), t(results.statN), t(results.statNMissing), t(results.statMean), t(results.statStDev), t(results.statMinimum), t(results.statMaximum)]
  const tableData = table(
    head,
    1,
    result.rows.map((row) => ({
      names: [row.name],
      cells: [count(row.n), count(row.missing), cell(row.mean, row.decimals), cell(row.stdev, row.decimals), cell(row.minimum, row.decimals), cell(row.maximum, row.decimals)],
    })),
  )
  const at = (index: number) => (result.stamps ? result.stamps[index] || '*' : t(results.graphPoint, { i: String(index + 1) }))
  const tipAt = (index: number) => (result.stamps ? result.stamps[index] || '*' : String(index + 1))
  const sets = result.overlay ? [result.rows] : result.rows.map((row) => [row])
  const graphs: ViewGraph[] = []
  for (const rows of sets) {
    const shown = rows.filter((row) => row.n > 0)
    if (!shown.length) continue
    const title = t(results.tsTitle, { name: shown.map((row) => row.name).join(', ') })
    const parts = shown.map((row) => t(results.tsLabelPart, { name: row.name, n: String(row.n), min: data(row.minimum, row.decimals), max: data(row.maximum, row.decimals) }))
    const drawing = timeSeriesDrawing({
      title,
      xTitle: result.stampName ?? t(results.graphIndex),
      yTitle: shown.length === 1 ? shown[0].name : t(results.graphData),
      label: `${title}. ${parts.join('; ')}.`,
      series: shown.map((row) => ({ name: row.name, values: row.values, tip: (index, value) => t(results.tsTip, { name: row.name, at: tipAt(index), value: data(value, row.decimals) }) })),
      stamps: result.stamps,
      decimal: regional.decimal,
    })
    graphs.push({ title, drawing, parts: [], key: t(results.tsKey) })
  }
  const explain = result.rows.map((row) => {
    if (row.n === 0 || row.minimum === null || row.maximum === null) return t(results.graphExplainEmpty, { name: row.name })
    const minAt = row.values.indexOf(row.minimum)
    const maxAt = row.values.indexOf(row.maximum)
    const sentences = [
      t(results.tsExplain, { name: row.name, n: String(row.n), min: data(row.minimum, row.decimals), minAt: at(minAt), max: data(row.maximum, row.decimals), maxAt: at(maxAt), mean: stat(row.mean, row.decimals) }),
    ]
    const gaps = row.values.filter((value) => value === null).length
    if (gaps === 1) sentences.push(t(results.tsExplainGapOne))
    else if (gaps > 1) sentences.push(t(results.tsExplainGaps, { missing: String(gaps) }))
    return sentences.join(' ')
  })
  if (result.rows.some((row) => row.n > 0)) explain.push(t(results.tsExplainRead))
  return {
    tables: [{ table: tableData, titles: [undefined, t(results.statNTitle), t(results.statNMissingTitle), undefined, t(results.statStDevTitle)] }],
    graphs,
    explain,
    glossary: [
      { term: t(results.glossaryTimeSeriesTerm), text: t(results.glossaryTimeSeries) },
      { term: result.stampName ? t(results.graphStampTerm) : t(results.graphIndex), text: t(results.glossaryStamp) },
    ],
  }
}
