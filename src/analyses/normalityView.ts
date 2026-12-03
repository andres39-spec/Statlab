// The normality test as a view: one table row, the probability plot, the reading and a glossary.
import { probabilityPlotDrawing } from '../charts/probabilityPlot'
import { formatTick } from '../charts/axes'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { ui } from '../i18n/strings'
import { formatStatistic } from './descriptive'
import type { NormalityResult, NormalityTest, PValue } from './normality'
import { say, type ResultView } from './view'

/** The statistic's short name, as the table heads it. */
export const TEST_SYMBOL: Record<NormalityTest, string> = { ad: 'AD', rj: 'RJ', ks: 'KS' }
export const TEST_NAME: Record<NormalityTest, Localized> = { ad: results.normalityAd, rj: results.normalityRj, ks: results.normalityKs }
const GLOSSARY: Record<NormalityTest, Localized> = { ad: results.glossaryAd, rj: results.glossaryRj, ks: results.glossaryKs }

/** A p-value to three decimals, or its bound: 0.313, <0.005, >0.100. */
export function formatP(p: PValue | null, regional: Regional): string {
  if (!p) return '*'
  return `${p.bound ?? ''}${formatTick(p.value, 3, regional.decimal)}`
}

/** A p-value for a sentence: 0.313, or "less than 0.005" for a bound. */
export function pInWords(p: PValue, regional: Regional, lang: Lang): string {
  const value = formatTick(p.value, 3, regional.decimal)
  return p.bound ? say(lang)(p.bound === '<' ? results.pLessThan : results.pMoreThan, { p: value }) : value
}

/** Whether a p-value is below 0.05: the usual sign the data are not normal. */
export const significant = (p: PValue) => (p.bound === '<' ? p.value <= 0.05 : p.bound === '>' ? false : p.value < 0.05)

export function normalityView(result: NormalityResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const stat = (value: number | null) => formatStatistic(value, 'Mean', result.decimals, regional)
  const symbol = TEST_SYMBOL[result.test]
  const statistic = result.statistic === null ? '*' : formatTick(result.statistic, 3, regional.decimal)
  const p = formatP(result.p, regional)
  const head = [t(ui.normalityVariable), t(results.statN), t(results.statNMissing), t(results.statMean), t(results.statStDev), symbol, t(results.normalityPValue)]
  const table = {
    head,
    rows: [[result.name, String(result.n), String(result.missing), stat(result.mean), stat(result.stdev), statistic, p]],
    numeric: head.map((_, i) => i > 0),
    sheet: {
      columns: [
        { name: head[0], type: 'text' as const, values: [result.name] },
        { name: head[1], type: 'numeric' as const, values: [result.n] },
        { name: head[2], type: 'numeric' as const, values: [result.missing] },
        { name: head[3], type: 'numeric' as const, values: [result.mean] },
        { name: head[4], type: 'numeric' as const, values: [result.stdev] },
        { name: head[5], type: 'numeric' as const, values: [result.statistic] },
        // As shown, so a bound stays a bound.
        { name: head[6], type: 'text' as const, values: [p] },
      ],
    },
  }

  const vars = { name: result.name, n: String(result.n), mean: stat(result.mean), stdev: stat(result.stdev), test: t(TEST_NAME[result.test]), statistic, p }
  const label = t(results.normalityPlotLabel, { ...vars, test: symbol })
  const drawing = probabilityPlotDrawing({
    title: t(results.normalityPlotTitle, vars),
    subtitle: `${t(results.normalityPlotSubtitle, vars)} · ${symbol} ${statistic} · ${t(results.normalityPValue)} ${p}`,
    xTitle: result.name,
    yTitle: t(results.normalityPercent),
    label,
    sorted: result.sorted,
    percent: result.percent,
    mean: result.mean,
    stdev: result.stdev,
    tip: (value, percent) => t(results.normalityPointTip, { value: formatTick(value, result.decimals, regional.decimal), percent: formatTick(percent, 1, regional.decimal) }),
    decimal: regional.decimal,
  })

  const sentences: string[] = []
  if (result.n < 3) sentences.push(t(results.normalityExplainTooFew, vars))
  else if (result.statistic === null || !result.p) sentences.push(t(results.normalityExplainSame, vars))
  else {
    sentences.push(t(results.normalityExplainWhat, { ...vars, test: t(TEST_NAME[result.test]).replace(/ \(.*\)$/, '') }))
    const inWords = { p: pInWords(result.p, regional, lang) }
    if (significant(result.p)) {
      sentences.push(t(results.normalityExplainNot, inWords))
      if (result.n > 500) sentences.push(t(results.normalityExplainLarge))
    } else {
      sentences.push(t(results.normalityExplainFits, inWords))
      if (result.n < 20) sentences.push(t(results.normalityExplainFew))
    }
    sentences.push(t(results.normalityExplainCapability))
  }

  return {
    tables: [{ table, titles: [undefined, t(results.statNTitle), t(results.statNMissingTitle), undefined, t(results.statStDevTitle), t(TEST_NAME[result.test]), undefined] }],
    graphs: [{ title: t(results.normalityPlotTitle, vars), drawing, parts: [], key: t(results.normalityPlotKey) }],
    explain: [sentences.join(' ')],
    glossary: [
      { term: symbol, text: t(GLOSSARY[result.test]) },
      { term: t(results.normalityPValue), text: t(results.glossaryPValue) },
    ],
  }
}
