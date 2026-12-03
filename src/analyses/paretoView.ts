// Pareto charts as views: a chart and a table per group, and a reading that names the vital few.
import { formatTick } from '../charts/axes'
import { paretoDrawing } from '../charts/pareto'
import type { Regional } from '../data/regional'
import type { Lang } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import type { ParetoGroup, ParetoResult } from './qualityResult'
import { cellsTable } from './runChartView'
import { say, type ResultView } from './view'

/** The share of the total that the bars reach before one of them passes this percent. */
const VITAL = 80

export function paretoView(result: ParetoResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const writeCount = (value: number) => formatTick(value, Number.isInteger(value) ? 0 : Math.max(result.decimals, 1), regional.decimal)
  const writePercent = (value: number | null) => (value === null ? '*' : `${formatTick(value, 1, regional.decimal)}%`)
  const graphs: ResultView['graphs'] = []
  const tables: ResultView['tables'] = []
  const explain: string[] = []
  const labelOf = (bar: ParetoGroup['bars'][number]) => bar.label ?? t(results.paOther)
  const listSeparator = regional.decimal === ',' ? '; ' : ', '
  let other = false

  for (const group of result.groups) {
    const title = group.name === null ? t(results.paTitle, { name: result.defects }) : t(results.paTitleBy, { name: result.defects, by: result.by ?? '', group: group.name })
    const categories = group.bars.reduce((sum, bar) => sum + (bar.label === null ? bar.combined : 1), 0)
    if (group.bars.length === 0) {
      explain.push(group.name === null ? t(results.paExplainEmpty) : `${group.name}: ${t(results.paExplainEmpty)}`)
      continue
    }
    const top = group.bars[0]
    if (group.total > 0) {
      const counted = categories === 1 ? t(results.paCategoriesOne) : t(results.paCategoriesMany, { k: String(categories) })
      const vars = { categories: counted, total: writeCount(group.total), top: labelOf(top), percent: writePercent(top.percent), group: group.name ?? '' }
      explain.push(t(group.name === null ? results.paExplainTotal : results.paExplainTotalBy, vars))
      // The vital few: the bars needed to reach 80% of the total.
      const reach = group.bars.findIndex((bar) => (bar.cumulative ?? 0) >= VITAL - 1e-9)
      const m = reach + 1
      if (reach >= 0 && group.bars[reach].label !== null && categories > 2) {
        if (m <= Math.max(1, Math.ceil(categories * 0.4)))
          explain.push(t(results.paExplainVital, { m: String(m), k: String(categories), names: group.bars.slice(0, m).map(labelOf).join(listSeparator), percent: writePercent(group.bars[reach].cumulative) }))
        else explain.push(t(results.paExplainFlat, { m: String(m), k: String(categories) }))
      }
    } else explain.push(t(results.paExplainZero))
    const combined = group.bars.find((bar) => bar.label === null)
    if (combined && result.combine !== null) {
      other = true
      explain.push(t(results.paExplainOther, { count: String(combined.combined), percent: writePercent(combined.percent), combine: formatTick(result.combine, Number.isInteger(result.combine) ? 0 : 1, regional.decimal) }))
    }
    if (group.missing === 1) explain.push(t(results.paExplainMissingOne))
    else if (group.missing > 1) explain.push(t(results.paExplainMissing, { n: String(group.missing) }))

    const bars = group.bars.map((bar) => ({
      label: labelOf(bar),
      count: bar.count,
      cumulative: bar.cumulative,
      other: bar.label === null,
      tip: t(results.paTip, { label: bar.label === null ? t(results.paOtherTip, { count: String(bar.combined) }) : bar.label, count: writeCount(bar.count), percent: writePercent(bar.percent) }),
      cumulativeTip: t(results.paCumulativeTip, { label: labelOf(bar), percent: writePercent(bar.cumulative) }),
    }))
    graphs.push({
      title,
      drawing: paretoDrawing({
        title,
        label: t(results.paLabel, { title, k: String(bars.length), total: writeCount(group.total), top: labelOf(top), percent: writePercent(top.percent) }),
        yTitle: result.frequencies ?? t(results.paCount),
        percentTitle: t(results.paPercent),
        bars,
        total: group.total,
        decimal: regional.decimal,
      }),
      parts: [],
      key: [t(results.paKey), combined ? t(results.paKeyOther) : ''].filter(Boolean).join(' '),
    })
    const head = [t(results.paCategory), result.frequencies ?? t(results.paCount), t(results.paPercent), t(results.paCumulative)]
    tables.push({
      caption: group.name === null ? undefined : title,
      table: cellsTable(
        head,
        group.bars.map((bar) => ({
          cells: [bar.label === null ? t(results.paOtherTip, { count: String(bar.combined) }) : bar.label, writeCount(bar.count), writePercent(bar.percent), writePercent(bar.cumulative)],
          values: [null, bar.count, bar.percent, bar.cumulative],
        })),
        [false, true, true, true],
      ),
      titles: [undefined, undefined, undefined, t(results.paCumulativeTitle)],
    })
  }
  if (result.missingBy > 0) explain.push(t(results.paExplainMissingBy, { n: String(result.missingBy), by: result.by ?? '' }))

  const glossary = [
    { term: t(results.paGlossaryParetoTerm), text: t(results.paGlossaryPareto) },
    { term: t(results.paCumulativeTitle).toLowerCase(), text: t(results.paGlossaryCumulative) },
  ]
  if (other) glossary.push({ term: t(results.paOther), text: t(results.paGlossaryOther) })
  return { tables, graphs, explain, glossary }
}
