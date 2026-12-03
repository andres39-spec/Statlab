// Graph › Bar chart and Graph › Pie chart as views: the chart, a table of every bar or category, a
// reading in words and a glossary.
import { formatTick } from '../charts/axes'
import { barChartDrawing, type BarSeries } from '../charts/barChart'
import { pieChartDrawing } from '../charts/pieChart'
import { CATEGORY_FILLS, type ColorRole } from '../charts/shapes'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { ADDITIVE_STATS, type BarChartResult, type BarStat, type Pie, type PieChartResult } from './categoryGraphsResult'
import { formatStatistic } from './descriptive'
import { cellsTable } from './runChartView'
import { say, type ResultView, type ViewTable } from './view'

const STAT_NAMES: Record<BarStat, Localized> = {
  sum: results.bcStatSum,
  mean: results.statMean,
  median: results.statMedian,
  minimum: results.statMinimum,
  maximum: results.statMaximum,
  stdev: results.statStDev,
  count: results.bcStatCount,
  missing: results.bcStatMissing,
}

const writePercent = (value: number | null, regional: Regional) => (value === null ? '*' : `${formatTick(value, 1, regional.decimal)}%`)

/** A list of names: "A, B and C". */
function listOf(names: string[], t: ReturnType<typeof say>): string {
  if (names.length <= 1) return names.join('')
  return t(results.bcListAnd, { list: names.slice(0, -1).join(', '), last: names.at(-1)! })
}

// ——— Bar chart ———

export function barChartView(result: BarChartResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { bars, stat } = result
  const percents = result.percents
  const integer = bars === 'counts' || stat === 'count' || stat === 'missing'
  /** A bar's value as the table and the labels write it. */
  const writeValue = (value: number | null) => {
    if (value === null) return '*'
    if (integer) return formatTick(value, 0, regional.decimal)
    if (stat === 'mean' || stat === 'median' || stat === 'stdev') return formatStatistic(value, 'Mean', result.decimals, regional)
    return formatTick(value, result.decimals, regional.decimal)
  }
  const shown = (o: number, i: number) => (percents ? percents[o][i] : result.values[o][i])
  const writeShown = (o: number, i: number) => (percents ? writePercent(percents[o][i], regional) : writeValue(result.values[o][i]))

  // Names: what a bar measures, the axis and the legend.
  const statName = stat ? t(STAT_NAMES[stat]) : ''
  const singleY = result.yNames.length === 1 ? result.yNames[0] : null
  const measure =
    bars === 'counts' ? t(results.bcStatCount) : bars === 'function' ? (singleY ? t(results.bcOf, { stat: statName, name: singleY }) : statName) : (singleY ?? t(results.bcValue))
  const what = bars === 'counts' ? result.categoryNames.join(', ') : bars === 'function' ? (singleY ? measure : t(results.bcOf, { stat: statName, name: result.yNames.join(', ') })) : result.yNames.join(', ')
  const title = bars !== 'counts' && result.categoryNames.length ? t(results.bcTitleBy, { what, by: result.categoryNames.join(', ') }) : t(results.bcTitle, { what })
  const severalYs = result.yNames.length > 1
  const outerName = result.categoryNames[0] ?? (bars === 'table' ? t(results.bcRow) : t(results.graphVariable))
  const innerName = result.inner === null ? null : severalYs ? t(results.graphVariable) : result.categoryNames[1]
  const valueHead = bars === 'counts' ? t(results.bcStatCount) : bars === 'function' ? statName : t(results.bcValue)
  const percentHead = result.percent === 'category' ? t(results.bcPercentWithin, { name: outerName }) : t(results.bcPercentHead)
  const barName = (o: number, i: number) => (result.inner === null ? result.outer[o] : `${result.outer[o]}, ${result.inner[i]}`)

  // The table: a row per bar.
  const head = [outerName, ...(innerName !== null ? [innerName] : []), valueHead, ...(percents ? [percentHead] : []), ...(result.n ? [t(results.statN)] : [])]
  const rows = result.outer.flatMap((outer, o) =>
    (result.inner ?? [null]).map((inner, i) => ({
      cells: [outer, ...(inner !== null ? [inner] : []), writeValue(result.values[o][i]), ...(percents ? [writePercent(percents[o][i], regional)] : []), ...(result.n ? [String(result.n[o][i])] : [])],
      values: [null, ...(inner !== null ? [null] : []), result.values[o][i], ...(percents ? [percents[o][i]] : []), ...(result.n ? [result.n[o][i]] : [])],
    })),
  )
  const labelColumns = innerName !== null ? 2 : 1
  const tables: ViewTable[] = [
    {
      table: cellsTable(head, rows, head.map((_, i) => i >= labelColumns)),
      titles: head.map((_, i) => (result.n && i === head.length - 1 ? t(results.bcNTitle) : undefined)),
    },
  ]

  // The reading.
  const explain: string[] = []
  const present = result.outer.flatMap((_, o) => (result.inner ?? [null]).map((_, i) => ({ o, i, value: shown(o, i) }))).filter((bar): bar is { o: number; i: number; value: number } => bar.value !== null)
  if (present.length === 0) explain.push(t(results.bcExplainEmpty))
  else {
    if (bars === 'counts') {
      const total = result.values.reduce((sum, row) => sum + row.reduce<number>((s, v) => s + (v ?? 0), 0), 0)
      explain.push(t(results.bcExplainCounts, { n: String(total), k: String(result.outer.length), name: result.categoryNames[0] }))
    }
    if (stacked(result) && result.percent !== 'category') {
      // Stacks: their heights are the categories' totals.
      const stacks = result.outer.flatMap((name, o) => {
        const row = result.inner!.map((_, i) => shown(o, i)).filter((v): v is number => v !== null)
        return row.length ? [{ name, value: row.reduce((sum, v) => sum + v, 0) }] : []
      })
      const write = (value: number) => (percents ? writePercent(value, regional) : writeValue(value))
      const top = stacks.reduce((a, b) => (b.value > a.value ? b : a))
      const bottom = stacks.reduce((a, b) => (b.value < a.value ? b : a))
      if (stacks.length > 1 && top.value !== bottom.value)
        explain.push(t(results.bcExplainStackRange, { top: top.name, topValue: write(top.value), bottom: bottom.name, bottomValue: write(bottom.value) }))
    } else {
      const top = present.reduce((a, b) => (b.value > a.value ? b : a))
      const bottom = present.reduce((a, b) => (b.value < a.value ? b : a))
      // Percents within a category compare shares, whatever the bars' heights.
      const range = result.percent === 'category' ? results.bcExplainShareRange : results.bcExplainRange
      if (present.length > 1 && top.value !== bottom.value)
        explain.push(t(range, { top: barName(top.o, top.i), topValue: writeShown(top.o, top.i), bottom: barName(bottom.o, bottom.i), bottomValue: writeShown(bottom.o, bottom.i) }))
      else if (present.length > 1) explain.push(t(results.bcExplainEqual, { value: writeShown(top.o, top.i) }))
    }
    if (result.percent === 'category' && result.inner !== null) explain.push(t(results.bcExplainWithin, { name: outerName, inner: innerName ?? '' }))
    if (result.percent === 'total') explain.push(t(results.bcExplainTotal))
    if (stat !== null && !ADDITIVE_STATS.includes(stat)) explain.push(t(results.bcExplainSpread))
    if (result.layout === 'stack' && result.inner !== null && stat !== null && !ADDITIVE_STATS.includes(stat)) explain.push(t(results.bcExplainStackedStat))
    if (result.n?.some((row) => row.some((n) => n > 0 && n < 3))) explain.push(t(results.bcExplainFew))
  }
  if (result.missing === 1) explain.push(t(results.bcExplainMissingOne))
  else if (result.missing > 1) explain.push(t(results.bcExplainMissing, { n: String(result.missing) }))

  // The chart, when every series can have a color of its own.
  const graphs: ResultView['graphs'] = []
  const tooMany = result.inner !== null && result.inner.length > CATEGORY_FILLS.length
  if (tooMany) explain.push(t(results.bcExplainTooMany, { name: innerName ?? '', k: String(result.inner!.length), max: String(CATEGORY_FILLS.length) }))
  else if (present.length > 0) {
    const series: BarSeries[] | null = result.inner?.map((name, i) => ({ name, color: CATEGORY_FILLS[i] })) ?? null
    const stacked = result.layout === 'stack' && series !== null
    const subtitle = result.percent === 'total' ? t(results.bcSubtitleTotal) : result.percent === 'category' ? t(results.bcSubtitleWithin, { name: outerName }) : undefined
    const tips = result.outer.map((_, o) =>
      (result.inner ?? [null]).map((_, i) => {
        const parts = [percents ? `${writePercent(percents[o][i], regional)} (${writeValue(result.values[o][i])})` : writeValue(result.values[o][i])]
        if (result.n) parts.push(t(results.bcTipN, { n: String(result.n[o][i]) }))
        return `${barName(o, i)}: ${parts.join(', ')}`
      }),
    )
    const parts = present.slice(0, 12).map((bar) => `${barName(bar.o, bar.i)} ${writeShown(bar.o, bar.i)}`)
    graphs.push({
      title,
      drawing: barChartDrawing({
        title,
        subtitle,
        label: `${title}. ${parts.join('; ')}${present.length > 12 ? '…' : '.'}`,
        xTitle: result.categoryNames[0] ?? (bars === 'table' ? t(results.bcRow) : undefined),
        yTitle: percents ? t(results.bcPercentHead) : measure,
        categories: result.outer,
        series,
        legendTitle: innerName ?? undefined,
        stacked,
        values: result.outer.map((_, o) => (result.inner ?? [null]).map((_, i) => shown(o, i))),
        tips,
        texts: result.labels ? result.outer.map((_, o) => (result.inner ?? [null]).map((_, i) => (shown(o, i) === null ? null : writeShown(o, i)))) : null,
        integer: integer && !percents,
        decimal: regional.decimal,
      }),
      parts: [],
      key: series ? t(stacked ? results.bcKeyStack : results.bcKeyCluster, { name: innerName ?? '' }) : undefined,
    })
  }

  const glossary = [{ term: t(results.bcGlossaryTerm), text: t(results.bcGlossary) }]
  if (result.inner !== null) glossary.push({ term: t(stacked(result) ? results.bcGlossaryStackTerm : results.bcGlossaryClusterTerm), text: t(stacked(result) ? results.bcGlossaryStack : results.bcGlossaryCluster) })
  if (result.percent === 'category') glossary.push({ term: t(results.bcGlossaryWithinTerm), text: t(results.bcGlossaryWithin) })
  return { tables, graphs, explain, glossary }
}

const stacked = (result: BarChartResult) => result.layout === 'stack' && result.inner !== null

// ——— Pie chart ———

/** Each category's color, the same in every pie: in the order they first get a slice, then neutral. */
function sliceColors(charts: readonly Pie[]): Map<string, ColorRole> {
  const colors = new Map<string, ColorRole>()
  for (const pie of charts)
    for (const slice of pie.slices) if (slice.label !== null && !colors.has(slice.label)) colors.set(slice.label, CATEGORY_FILLS[colors.size] ?? 'muted')
  return colors
}

export function pieChartView(result: PieChartResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const table = result.pies === 'table'
  const writeCount = (value: number) => formatTick(value, Number.isInteger(value) ? 0 : Math.max(1, result.decimals), regional.decimal)
  const colors = sliceColors(result.charts)
  const tables: ViewTable[] = []
  const graphs: ResultView['graphs'] = []
  const explain: string[] = []
  const several = result.charts.length > 1
  let other = false

  for (const pie of result.charts) {
    const name = pie.group === null ? pie.variable : t(results.pcNameBy, { name: pie.variable, by: result.byName ?? '', group: pie.group })
    const title = t(results.pcTitle, { name })
    const sentences: string[] = []
    const valueHead = table ? pie.variable : t(results.bcStatCount)
    tables.push({
      caption: several ? title : undefined,
      table: cellsTable(
        [table ? (result.categoryName ?? t(results.paCategory)) : pie.variable, valueHead, t(results.bcPercentHead)],
        pie.categories.map((c) => ({ cells: [c.label, writeCount(c.count), writePercent(c.percent, regional)], values: [null, c.count, c.percent] })),
        [false, true, true],
      ),
    })

    const slices = pie.slices.filter((slice) => slice.count > 0)
    if (slices.length === 0 || pie.total <= 0) sentences.push(t(results.pcExplainEmpty))
    else {
      const labelOf = (slice: (typeof slices)[number]) => slice.label ?? t(results.paOther)
      const named = slices.filter((slice) => slice.label !== null)
      const top = named.length ? named.reduce((a, b) => (b.count > a.count ? b : a)) : slices[0]
      sentences.push(t(top.percent !== null && top.percent > 50 ? results.pcExplainHalf : results.pcExplainTop, { top: labelOf(top), percent: writePercent(top.percent, regional), total: writeCount(pie.total) }))
      if (named.length >= 3) {
        const [a, b] = [...named].sort((x, y) => y.count - x.count)
        sentences.push(t(results.pcExplainTwo, { a: a.label!, b: b.label!, percent: writePercent(((a.count + b.count) / pie.total) * 100, regional) }))
      }
      const combined = slices.find((slice) => slice.label === null)
      if (combined) {
        other = true
        const inside = pie.categories.filter((c) => c.count > 0 && !named.some((slice) => slice.label === c.label)).map((c) => c.label)
        sentences.push(
          inside.length <= 5
            ? t(results.pcExplainOther, { names: listOf(inside, t), percent: writePercent(combined.percent, regional) })
            : t(results.pcExplainOtherMany, { k: String(combined.combined), percent: writePercent(combined.percent, regional) }),
        )
      }
      if (slices.length > 6) sentences.push(t(results.pcExplainMany, { k: String(slices.length) }))

      const text = (count: number, percent: number | null) =>
        result.labels === 'count' ? writeCount(count) : result.labels === 'both' ? `${writeCount(count)} (${writePercent(percent, regional)})` : writePercent(percent, regional)
      graphs.push({
        title,
        drawing: pieChartDrawing({
          title,
          subtitle: t(results.pcSubtitle, { total: writeCount(pie.total) }),
          label: `${title}. ${slices.map((slice) => `${labelOf(slice)} ${writePercent(slice.percent, regional)}`).join('; ')}.`,
          slices: slices.map((slice) => ({
            name: slice.label ?? t(results.paOtherTip, { count: String(slice.combined) }),
            value: slice.count,
            color: slice.label === null ? 'muted' : (colors.get(slice.label) ?? 'muted'),
            text: text(slice.count, slice.percent),
            tip: t(results.paTip, { label: slice.label ?? t(results.paOtherTip, { count: String(slice.combined) }), count: writeCount(slice.count), percent: writePercent(slice.percent, regional) }),
          })),
        }),
        parts: [],
        key: combined ? t(results.pcKeyOther) : undefined,
      })
    }
    if (pie.missing === 1) sentences.push(t(results.bcExplainMissingOne))
    else if (pie.missing > 1) sentences.push(t(table ? results.pcExplainMissingValues : results.bcExplainMissing, { n: String(pie.missing) }))
    explain.push(several ? `${name}: ${sentences.join(' ')}` : sentences.join(' '))
  }
  if (result.missingBy > 0) explain.push(t(results.paExplainMissingBy, { n: String(result.missingBy), by: result.byName ?? '' }))
  if (several && graphs.length > 1) explain.push(t(results.pcExplainCompare))

  const glossary = [{ term: t(results.pcGlossaryTerm), text: t(results.pcGlossary) }]
  if (other) glossary.push({ term: t(results.paOther), text: t(results.pcGlossaryOther, { max: String(CATEGORY_FILLS.length) }) })
  return { tables, graphs, explain, glossary }
}
