// Graph › Probability plot as a view: the fitted parameters and goodness of fit, the fitted
// percentiles with their confidence intervals, one plot per column, a reading and a glossary.
import { formatTick } from '../charts/axes'
import { probabilityPlotDrawing } from '../charts/probabilityPlot'
import type { Regional } from '../data/regional'
import { DISTRIBUTION_NAMES, PARAMETER_LABELS } from '../i18n/distributionText'
import type { Lang, Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { formatStatistic } from './descriptive'
import { formatP, pInWords, significant } from './normalityView'
import type { PlotDistribution, ProbabilityPlotColumn, ProbabilityPlotResult } from './distributionResult'
import { say, type ResultView, type ViewTable } from './view'

/** The parameters' headings, and whether each is in the data's units (else shown to 4 decimals). */
const PARAMETERS: Record<PlotDistribution, { label: Localized; name: Localized; title?: Localized; inUnits: boolean }[]> = {
  normal: [
    { label: results.statMean, name: PARAMETER_LABELS.mean, inUnits: true },
    { label: results.statStDev, name: PARAMETER_LABELS.sd, title: results.statStDevTitle, inUnits: true },
  ],
  lognormal: [
    { label: PARAMETER_LABELS.location, name: PARAMETER_LABELS.location, inUnits: false },
    { label: PARAMETER_LABELS.scale, name: PARAMETER_LABELS.scale, inUnits: false },
  ],
  exponential: [{ label: PARAMETER_LABELS.scale, name: PARAMETER_LABELS.scale, inUnits: true }],
  weibull: [
    { label: PARAMETER_LABELS.shape, name: PARAMETER_LABELS.shape, inUnits: false },
    { label: PARAMETER_LABELS.scale, name: PARAMETER_LABELS.scale, inUnits: true },
  ],
}

/** The name inside a sentence, as in “a fitted normal distribution”. */
const IN_SENTENCE: Record<PlotDistribution, Localized> = {
  normal: results.ppNameNormal,
  lognormal: results.ppNameLognormal,
  exponential: results.ppNameExponential,
  weibull: results.ppNameWeibull,
}

const GLOSSARY: Record<PlotDistribution, Localized> = {
  normal: results.ppGlossaryNormal,
  lognormal: results.ppGlossaryLognormal,
  exponential: results.ppGlossaryExponential,
  weibull: results.ppGlossaryWeibull,
}

export function probabilityPlotView(result: ProbabilityPlotResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const { distribution, level } = result
  const parameters = PARAMETERS[distribution]
  const withP = distribution === 'normal' || distribution === 'lognormal'
  const distributionName = t(DISTRIBUTION_NAMES[distribution])
  const lowerName = t(IN_SENTENCE[distribution])
  const levelText = level === null ? '' : formatTick(level, Number.isInteger(level) ? 0 : 1, regional.decimal)
  const value = (column: ProbabilityPlotColumn, x: number | null) => formatStatistic(x, 'Mean', column.decimals, regional)
  const parameter = (column: ProbabilityPlotColumn, i: number) => {
    const x = column.params[i]
    if (x === undefined) return '*'
    return parameters[i].inUnits ? value(column, x) : formatTick(x, 4, regional.decimal)
  }
  const ad = (column: ProbabilityPlotColumn) => (column.ad === null ? '*' : formatTick(column.ad, 3, regional.decimal))

  // The fits, one row per column.
  const head = [t(results.analysisVariable), t(results.statN), t(results.statNMissing), ...parameters.map((p) => t(p.label)), 'AD', ...(withP ? [t(results.normalityPValue)] : [])]
  const rows = result.columns.map((column) => [
    column.name,
    String(column.n),
    String(column.missing),
    ...parameters.map((_, i) => parameter(column, i)),
    ad(column),
    ...(withP ? [formatP(column.p, regional)] : []),
  ])
  const fits: ViewTable = {
    caption: t(results.ppFitsCaption, { distribution: lowerName }),
    table: {
      head,
      rows,
      numeric: head.map((_, i) => i > 0),
      sheet: {
        columns: [
          { name: head[0], type: 'text', values: result.columns.map((column) => column.name) },
          { name: head[1], type: 'numeric', values: result.columns.map((column) => column.n) },
          { name: head[2], type: 'numeric', values: result.columns.map((column) => column.missing) },
          ...parameters.map((_, i) => ({ name: head[3 + i], type: 'numeric' as const, values: result.columns.map((column) => column.params[i] ?? null) })),
          { name: 'AD', type: 'numeric', values: result.columns.map((column) => column.ad) },
          // As shown, so a bound stays a bound.
          ...(withP ? [{ name: head.at(-1)!, type: 'text' as const, values: rows.map((row) => row.at(-1)!) }] : []),
        ],
      },
    },
    titles: [undefined, t(results.statNTitle), t(results.statNMissingTitle), ...parameters.map((p) => (p.title ? t(p.title) : undefined)), t(results.ppAdTitle), undefined],
  }

  const fitted = result.columns.filter((column) => column.problem === null)
  const percentiles: ViewTable[] = fitted.map((column) => {
    const percentHead = [t(results.ppPercent), t(results.ppPercentile), ...(level === null ? [] : [t(results.ppLower), t(results.ppUpper)])]
    const entries = column.percentiles
    return {
      caption: level === null ? t(results.ppPercentilesCaption, { name: column.name }) : t(results.ppPercentilesLevelCaption, { name: column.name, level: levelText }),
      table: {
        head: percentHead,
        rows: entries.map((entry) => [
          formatTick(entry.percent, 0, regional.decimal),
          value(column, entry.value),
          ...(level === null ? [] : [value(column, entry.lower), value(column, entry.upper)]),
        ]),
        numeric: percentHead.map(() => true),
        sheet: {
          columns: [
            { name: percentHead[0], type: 'numeric', values: entries.map((entry) => entry.percent) },
            { name: percentHead[1], type: 'numeric', values: entries.map((entry) => entry.value) },
            ...(level === null
              ? []
              : [
                  { name: percentHead[2], type: 'numeric' as const, values: entries.map((entry) => entry.lower) },
                  { name: percentHead[3], type: 'numeric' as const, values: entries.map((entry) => entry.upper) },
                ]),
          ],
        },
      },
      titles: [t(results.ppPercentTitle), t(results.ppPercentileTitle)],
    }
  })

  // “mean 410.83 and standard deviation 7.51”
  const list = new Intl.ListFormat(lang, { type: 'conjunction' })
  const parametersText = (column: ProbabilityPlotColumn) => list.format(parameters.map((p, i) => `${t(p.name).toLocaleLowerCase(lang)} ${parameter(column, i)}`))
  const graphs = fitted.map((column) => {
    const p = formatP(column.p, regional)
    const vars = { name: column.name, distribution: lowerName, n: String(column.n), parameters: parametersText(column), ad: ad(column), p }
    const subtitle = [distributionName, parameters.map((q, i) => `${t(q.label)} ${parameter(column, i)}`).join(' · '), `N ${column.n}`, `AD ${ad(column)}`, ...(withP ? [`${t(results.normalityPValue)} ${p}`] : [])].join(' · ')
    const drawing = probabilityPlotDrawing({
      title: t(results.normalityPlotTitle, vars),
      subtitle,
      xTitle: column.name,
      yTitle: t(results.normalityPercent),
      label: t(withP ? results.ppPlotLabelP : results.ppPlotLabel, vars),
      sorted: column.sorted,
      percent: column.percent,
      scale: withP ? 'normal' : 'weibull',
      logX: distribution !== 'normal',
      line: column.line,
      band: level !== null,
      tip: (x, percent) => t(results.normalityPointTip, { value: formatTick(x, column.decimals, regional.decimal), percent: formatTick(percent, 1, regional.decimal) }),
      decimal: regional.decimal,
    })
    const key = level === null ? t(results.ppKey, { distribution: lowerName }) : t(results.ppKeyBand, { distribution: lowerName, level: levelText })
    return { title: t(results.normalityPlotTitle, vars), drawing, parts: [], key }
  })

  const explain = result.columns.map((column) => {
    const vars = { name: column.name, distribution: lowerName, n: String(column.n), parameters: parametersText(column), ad: ad(column) }
    if (column.problem === 'nonpositive') return t(results.ppExplainNonpositive, vars)
    if (column.problem === 'few') return t(results.ppExplainFew, vars)
    const sentences = [t(results.ppExplainFit, vars)]
    if (column.p) {
      const inWords = { ...vars, p: pInWords(column.p, regional, lang) }
      sentences.push(t(significant(column.p) ? results.ppExplainNot : results.ppExplainFits, inWords))
      if (!significant(column.p) && column.n < 20) sentences.push(t(results.ppExplainFewValues))
    } else sentences.push(t(results.ppExplainNoP, vars))
    const at = (percent: number) => column.percentiles.find((entry) => entry.percent === percent)
    const [ten, half] = [at(10), at(50)]
    if (ten && half) sentences.push(t(results.ppExplainPercentiles, { p10: value(column, ten.value), p50: value(column, half.value) }))
    return sentences.join(' ')
  })
  if (fitted.length > 0) explain.push(t(results.ppExplainCompare))

  const glossary = [
    { term: distributionName, text: t(GLOSSARY[distribution]) },
    { term: 'AD', text: t(results.ppGlossaryAd) },
    ...(withP ? [{ term: t(results.normalityPValue), text: t(results.ppGlossaryP, { distribution: lowerName }) }] : []),
    { term: t(results.ppPercentile), text: t(results.ppGlossaryPercentile) },
    ...(level === null ? [] : [{ term: t(results.ppConfidence), text: t(results.ppGlossaryConfidence, { level: levelText }) }]),
    { term: t(results.ppPlottingPosition), text: t(results.ppGlossaryPosition) },
  ]

  return { tables: [fits, ...percentiles], graphs, explain, glossary }
}
