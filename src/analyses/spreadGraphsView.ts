// Graph › Dotplot and Graph › Interval plot as views: the numbers behind each row of dots or each
// interval, the graphs, a reading in words and a glossary.
import { formatTick } from '../charts/axes'
import { dotplotDrawing } from '../charts/dotplot'
import { intervalDrawing, type IntervalMark } from '../charts/groups'
import type { Regional } from '../data/regional'
import type { Lang } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { formatStatistic } from './descriptive'
import type { DotplotResult, DotRow, IntervalPlotResult, IntervalRow } from './spreadGraphsResult'
import { say, type ResultView, type TableData, type ViewGraph } from './view'

type Cell = { shown: string; value: number | null }
type Row = DotRow | IntervalRow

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

function formats(regional: Regional) {
  const stat = (value: number | null, decimals: number) => formatStatistic(value, 'Mean', decimals, regional)
  const data = (value: number | null, decimals: number) => (value === null ? '*' : formatTick(value, decimals, regional.decimal))
  const count = (value: number): Cell => ({ shown: String(value), value })
  const cell = (value: number | null, decimals: number): Cell => ({ shown: stat(value, decimals), value })
  return { stat, data, count, cell }
}

const rowName = (row: Row) => (row.group === null ? row.variable : `${row.variable}, ${row.group}`)
const axisLabel = (row: Row) => row.group ?? row.variable

/** The graphs: one for every variable together, or one per variable by group. */
function graphSets<R extends Row>(rows: readonly R[], groupName: string | null): { variable: string | null; rows: R[] }[] {
  if (groupName === null) return [{ variable: null, rows: [...rows] }]
  return [...new Set(rows.map((row) => row.variable))].map((variable) => ({ variable, rows: rows.filter((row) => row.variable === variable) }))
}

function missingSentence(missing: number, t: ReturnType<typeof say>): string[] {
  return missing === 1 ? [t(results.explainMissingOne)] : missing > 1 ? [t(results.explainMissing, { missing: String(missing) })] : []
}

/** The tables' name columns and their headings. */
function nameColumns(groupName: string | null, t: ReturnType<typeof say>) {
  const head = groupName === null ? [t(results.graphVariable)] : [t(results.graphVariable), groupName]
  const names = (row: Row) => (groupName === null ? [row.variable] : [row.variable, row.group ?? ''])
  return { head, names }
}

// ——— Dotplot ———

/** Decimals that write the interval width and the centers exactly. */
const widthDecimals = (width: number) => Math.max(0, Math.min(10, -Math.floor(Math.log10(width) + 1e-9)))

export function dotplotView(result: DotplotResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { stat, data, count, cell } = formats(regional)
  const names = nameColumns(result.groupName, t)
  const head = [...names.head, t(results.statN), t(results.statNMissing), t(results.statMean), t(results.statStDev), t(results.statMinimum), t(results.statMedian), t(results.statMaximum)]
  const tableData = table(
    head,
    names.head.length,
    result.rows.map((row) => ({
      names: names.names(row),
      cells: [count(row.n), count(row.missing), cell(row.mean, row.decimals), cell(row.stdev, row.decimals), cell(row.minimum, row.decimals), cell(row.median, row.decimals), cell(row.maximum, row.decimals)],
    })),
  )
  const wd = widthDecimals(result.width)
  const at = (value: number) => formatTick(value, wd, regional.decimal)
  const width = at(result.width)
  const resolution = Math.max(0, ...result.rows.map((row) => row.decimals))
  const exact = Math.abs(result.width - 10 ** -resolution) < 1e-12

  const graphs: ViewGraph[] = []
  for (const set of graphSets(result.rows, result.groupName)) {
    const rows = set.rows.filter((row) => row.n > 0)
    if (!rows.length) continue
    const variables = [...new Set(rows.map((row) => row.variable))]
    const name = set.variable ?? variables.join(', ')
    const title = result.groupName === null ? t(results.dotTitle, { name }) : t(results.dotTitleBy, { name, group: result.groupName })
    const parts = rows.map((row) => t(results.dotLabelPart, { name: axisLabel(row), n: String(row.n), min: data(row.minimum, row.decimals), max: data(row.maximum, row.decimals) }))
    const { drawing, perDot } = dotplotDrawing({
      title,
      xTitle: variables.length === 1 ? variables[0] : t(results.graphData),
      label: `${title}. ${parts.join('; ')}.`,
      width: result.width,
      rows: rows.map((row) => ({
        name: axisLabel(row),
        centers: row.centers,
        counts: row.counts,
        tip: (center, n) => t(n === 1 ? results.dotTipOne : results.dotTip, { name: rowName(row), at: at(center), count: String(n) }),
      })),
      decimal: regional.decimal,
    })
    const key = [t(perDot === 1 ? results.dotKey : results.dotKeyMany, { width, n: String(perDot) })].join(' ')
    graphs.push({ title, drawing, parts: [], key })
  }

  const explain = graphSets(result.rows, result.groupName).map((set) => {
    const sentences: string[] = []
    for (const row of set.rows.length <= 12 ? set.rows : []) {
      const name = rowName(row)
      if (row.n === 0) {
        sentences.push(t(results.graphExplainEmpty, { name }))
        continue
      }
      const tallest = row.counts.indexOf(Math.max(...row.counts))
      sentences.push(
        row.n === 1
          ? t(results.ivpExplainOne, { name, value: data(row.minimum, row.decimals) })
          : row.counts[tallest] === 1
            ? t(results.dotExplainApart, { name, n: String(row.n), min: data(row.minimum, row.decimals), max: data(row.maximum, row.decimals), median: stat(row.median, row.decimals) })
            : t(results.dotExplain, { name, n: String(row.n), min: data(row.minimum, row.decimals), max: data(row.maximum, row.decimals), median: stat(row.median, row.decimals), at: at(row.centers[tallest]), count: String(row.counts[tallest]) }),
      )
      sentences.push(...missingSentence(row.missing, t))
    }
    const present = set.rows.filter((row) => row.n > 0 && row.median !== null)
    if (present.length > 1) {
      const low = present.reduce((a, b) => (b.median! < a.median! ? b : a))
      const high = present.reduce((a, b) => (b.median! > a.median! ? b : a))
      if (low.median !== high.median) sentences.push(t(results.dotExplainCompare, { low: stat(low.median, low.decimals), lowName: axisLabel(low), high: stat(high.median, high.decimals), highName: axisLabel(high) }))
    }
    return sentences.join(' ')
  })
  if (result.rows.some((row) => row.n > 0)) explain.push(t(exact ? results.dotExplainResolution : results.dotExplainWidth, { width }))

  return {
    tables: [{ table: tableData, titles: [...names.head.map(() => undefined), t(results.statNTitle), t(results.statNMissingTitle), undefined, t(results.statStDevTitle)] }],
    graphs,
    explain,
    glossary: [
      { term: t(results.dotGlossaryTerm), text: t(results.dotGlossary) },
      { term: t(results.dotGlossaryWidthTerm), text: t(results.dotGlossaryWidth) },
      { term: t(results.statMedian), text: t(results.dotGlossaryMedian) },
    ],
  }
}

// ——— Interval plot ———

export function intervalView(result: IntervalPlotResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { stat, data, count, cell } = formats(regional)
  const ci = result.bars === 'ci'
  const level = result.level === null ? '' : formatTick(result.level, Number.isInteger(result.level) ? 0 : 1, regional.decimal)
  const names = nameColumns(result.groupName, t)
  const head = [...names.head, t(results.statN), t(results.statNMissing), t(results.statMean), t(results.statStDev), t(results.statSEMean), t(results.ipLower), t(results.ipUpper)]
  const caption = ci ? t(result.pooled ? results.ipCaptionCiPooled : results.ipCaptionCi, { level }) : t(result.pooled ? results.ipCaptionSePooled : results.ipCaptionSe)
  const tableData = table(
    head,
    names.head.length,
    result.rows.map((row) => ({
      names: names.names(row),
      cells: [count(row.n), count(row.missing), cell(row.mean, row.decimals), cell(row.stdev, row.decimals), cell(row.se, row.decimals), cell(row.lower, row.decimals), cell(row.upper, row.decimals)],
    })),
  )
  const tables = [{ caption, table: tableData, titles: [...names.head.map(() => undefined), t(results.statNTitle), t(results.statNMissingTitle), undefined, t(results.statStDevTitle), t(results.statSEMeanTitle)] }]
  const pooledOf = (variable: string) => result.pooled?.find((p) => p.variable === variable) ?? null
  if (result.pooled) {
    const decimals = (variable: string) => Math.max(0, ...result.rows.filter((row) => row.variable === variable).map((row) => row.decimals))
    tables.push({
      caption: t(results.ipPooledCaption),
      table: table(
        [t(results.graphVariable), t(results.ipPooledStDev), t(results.ipDf)],
        1,
        result.pooled.map((p) => ({ names: [p.variable], cells: [cell(p.stdev, decimals(p.variable)), count(p.df)] })),
      ),
      titles: [undefined, t(results.ipPooledStDevTitle), t(results.ipDfTitle)],
    })
  }

  const graphs: ViewGraph[] = []
  for (const set of graphSets(result.rows, result.groupName)) {
    const values = set.rows.flatMap((row) => [row.lower, row.upper, row.mean, ...(row.values ?? [])]).filter((v): v is number => v !== null)
    if (!values.length) continue
    const variables = [...new Set(set.rows.map((row) => row.variable))]
    const name = set.variable ?? variables.join(', ')
    const title = result.groupName === null ? t(results.ipTitle, { name }) : t(results.ipTitleBy, { name, group: result.groupName })
    const pooled = set.variable !== null ? pooledOf(set.variable) : null
    const subtitle = [ci ? t(results.ipSubtitleCi, { level }) : t(results.ipSubtitleSe), pooled ? t(results.ipSubtitlePooled, { sd: stat(pooled.stdev, set.rows[0].decimals) }) : ''].filter(Boolean).join(' · ')
    const marks: (IntervalMark | null)[] = set.rows.map((row) =>
      row.mean === null
        ? null
        : {
            mean: row.mean,
            lower: row.lower,
            upper: row.upper,
            values: result.showData ? row.values : undefined,
            tip: row.lower === null ? t(results.meanTip, { name: rowName(row), mean: stat(row.mean, row.decimals) }) : t(results.ipTip, { name: rowName(row), mean: stat(row.mean, row.decimals), lower: stat(row.lower, row.decimals), upper: stat(row.upper, row.decimals) }),
            valueTip: (value) => t(results.valueTip, { name: rowName(row), value: data(value, row.decimals) }),
          },
    )
    const parts = set.rows
      .filter((row) => row.lower !== null)
      .map((row) => t(results.ipLabelPart, { name: axisLabel(row), mean: stat(row.mean, row.decimals), lower: stat(row.lower, row.decimals), upper: stat(row.upper, row.decimals) }))
    const drawing = intervalDrawing({
      title,
      subtitle,
      xTitle: result.groupName ?? undefined,
      yTitle: variables.length === 1 ? variables[0] : t(results.graphData),
      label: `${title}. ${parts.join('; ')}.`,
      labels: set.rows.map(axisLabel),
      lo: Math.min(...values),
      hi: Math.max(...values),
      marks,
      decimal: regional.decimal,
    })
    const key = [ci ? t(results.ipKeyCi, { level }) : t(results.ipKeySe), result.showData ? t(results.ipKeyData) : ''].filter(Boolean).join(' ')
    graphs.push({ title, drawing, parts: [], key })
  }

  const explain = graphSets(result.rows, result.groupName).map((set) => {
    const sentences: string[] = []
    for (const row of set.rows.length <= 12 ? set.rows : []) {
      const name = rowName(row)
      const vars = { name, n: String(row.n), mean: stat(row.mean, row.decimals), lower: stat(row.lower, row.decimals), upper: stat(row.upper, row.decimals), level }
      if (row.n === 0) sentences.push(t(results.graphExplainEmpty, { name }))
      else if (row.lower === null) sentences.push(t(results.ipExplainOne, { name, value: data(row.mean, row.decimals) }))
      else sentences.push(t(ci ? results.ipExplainCi : results.ipExplainSe, vars))
      sentences.push(...missingSentence(row.missing, t))
    }
    const pooled = set.variable !== null ? pooledOf(set.variable) : null
    if (pooled && pooled.stdev !== null) sentences.push(t(results.ipExplainPooled, { sd: stat(pooled.stdev, set.rows[0].decimals), df: String(pooled.df) }))
    const present = set.rows.filter((row) => row.mean !== null && row.lower !== null && row.upper !== null)
    if (present.length > 1) {
      const low = present.reduce((a, b) => (b.mean! < a.mean! ? b : a))
      const high = present.reduce((a, b) => (b.mean! > a.mean! ? b : a))
      if (low !== high && low.mean !== high.mean) {
        const vars = { low: axisLabel(low), high: axisLabel(high) }
        if (!ci) sentences.push(t(results.ipExplainCompareSe, vars))
        else sentences.push(t(low.upper! < high.lower! ? results.ipExplainApart : results.ipExplainOverlap, vars))
      }
    }
    return sentences.join(' ')
  })
  if (result.rows.some((row) => row.lower !== null)) explain.push(t(ci ? results.ipExplainRead : results.ipExplainSeRead))

  const glossary = [
    ci ? { term: t(results.glossaryCiTerm), text: t(results.ipGlossaryCi, { level }) } : { term: t(results.ipGlossarySeTerm), text: t(results.ipGlossarySe) },
    { term: t(results.statSEMean), text: t(results.glossarySEMean) },
    ...(result.pooled ? [{ term: t(results.ipPooledStDev), text: t(results.ipGlossaryPooled) }] : []),
  ]
  return { tables, graphs, explain, glossary }
}
