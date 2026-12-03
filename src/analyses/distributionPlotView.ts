// Graph › Distribution plot as a view: a table of the distributions' means and standard deviations,
// the shaded area's probability, the graph, a reading in words and a glossary.
import { distributionPlotDrawing } from '../charts/distributionPlot'
import { DISTRIBUTIONS } from '../data/distributionCatalog'
import { formatNumber } from '../data/format'
import type { Regional } from '../data/regional'
import { describeDistribution } from '../i18n/distributionText'
import type { Lang } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import type { DistributionCurve, DistributionPlotResult, DistributionShade } from './distributionResult'
import { say, type ResultView } from './view'

/** A value for labels and sentences, to 5 significant digits. */
export const shortNumber = (value: number, regional: Regional) => formatNumber(Number(value.toPrecision(5)), regional)

/** A probability: 4 decimals, or 3 significant digits below 0.001. */
export function formatProbability(p: number, regional: Regional): string {
  const text = p === 0 || p === 1 ? String(p) : p > 0.99995 ? `>${(0.9999).toFixed(4)}` : p >= 0.001 ? p.toFixed(4) : p.toPrecision(3)
  return regional.decimal === ',' ? text.replace('.', ',') : text
}

const describeCurve = (curve: DistributionCurve, regional: Regional, lang: Lang) =>
  describeDistribution(
    curve.id,
    DISTRIBUTIONS[curve.id].params.map((param) => param.id),
    curve.values,
    lang,
    (value) => formatNumber(value, regional),
  )

/** The shaded pieces as P(…) expressions with their probabilities: one row each, and the total for both tails. */
function shadeRows(shade: DistributionShade, regional: Regional, lang: Lang): [string, number][] {
  const t = say(lang)
  const [a, b] = shade.cuts.map((cut) => shortNumber(cut, regional))
  switch (shade.area) {
    case 'right':
      return [[`P(X ≥ ${a})`, shade.probability]]
    case 'left':
      return [[`P(X ≤ ${a})`, shade.probability]]
    case 'middle':
      return [[`P(${a} ≤ X ≤ ${b})`, shade.probability]]
    case 'both':
      return [
        [`P(X ≤ ${a})`, shade.pieces[0]],
        [`P(X ≥ ${b})`, shade.pieces[1]],
        [t(results.dpBothTails), shade.probability],
      ]
  }
}

export function distributionPlotView(result: DistributionPlotResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const names = result.curves.map((curve) => describeCurve(curve, regional, lang))
  const moment = (value: number | null) => (value === null ? '*' : formatNumber(Number(value.toPrecision(6)), regional))
  const head = [t(results.dpDistribution), t(results.statMean), t(results.statStDev)]
  const tables: ResultView['tables'] = [
    {
      table: {
        head,
        rows: result.curves.map((curve, i) => [names[i], moment(curve.mean), moment(curve.sd)]),
        numeric: [false, true, true],
        sheet: {
          columns: [
            { name: head[0], type: 'text', values: names },
            { name: head[1], type: 'numeric', values: result.curves.map((curve) => curve.mean) },
            { name: head[2], type: 'numeric', values: result.curves.map((curve) => curve.sd) },
          ],
        },
      },
      titles: [undefined, undefined, t(results.statStDevTitle)],
    },
  ]

  const { shade } = result
  const first = result.curves[0]
  const rows = shade ? shadeRows(shade, regional, lang) : []
  if (shade) {
    const shadeHead = [t(results.dpArea), t(results.dpProbability)]
    tables.push({
      caption: t(results.dpShadedCaption),
      table: {
        head: shadeHead,
        rows: rows.map(([area, p]) => [area, formatProbability(p, regional)]),
        numeric: [false, true],
        sheet: {
          columns: [
            { name: shadeHead[0], type: 'text', values: rows.map(([area]) => area) },
            { name: shadeHead[1], type: 'numeric', values: rows.map(([, p]) => p) },
          ],
        },
      },
    })
  }

  const allDiscrete = result.curves.every((curve) => curve.discrete)
  const noneDiscrete = result.curves.every((curve) => !curve.discrete)
  const yTitle = t(allDiscrete ? results.dpProbability : noneDiscrete ? results.dpDensity : results.dpDensityOrProbability)
  const shadeText = shade ? rows.filter((_, i) => shade.area !== 'both' || i < 2).map(([area, p]) => `${area} = ${formatProbability(p, regional)}`) : []
  const label = [t(results.dpPlotLabel, { names: names.join('; ') }), ...shadeText].join('. ')
  const drawing = distributionPlotDrawing({
    title: t(results.dpPlotTitle),
    subtitle: result.curves.length === 1 ? names[0] : undefined,
    label,
    xTitle: 'X',
    yTitle,
    curves: result.curves.map((curve, i) => ({
      name: names[i],
      discrete: curve.discrete,
      x: curve.x,
      y: curve.y,
      tip: (x, y) => (curve.discrete ? `P(X = ${formatNumber(x, regional)}) = ${formatProbability(y, regional)}` : names[i]),
    })),
    shade: shade
      ? {
          area: shade.area,
          cuts: shade.cuts,
          pieces: shade.area === 'both' ? shade.pieces.map((p) => formatProbability(p, regional)) : [formatProbability(shade.probability, regional)],
          cutLabels: shade.cuts.map((cut) => shortNumber(cut, regional)),
        }
      : undefined,
    decimal: regional.decimal,
  })

  const sentences: string[] = []
  if (result.curves.length > 1) sentences.push(t(results.dpExplainMany, { n: String(result.curves.length) }))
  result.curves.forEach((curve, i) => {
    if (curve.id !== 'normal' && curve.mean !== null && curve.sd !== null) sentences.push(t(results.dpExplainMoments, { name: names[i], mean: moment(curve.mean), sd: moment(curve.sd) }))
  })
  if (result.curves.some((curve) => curve.mean === null || curve.sd === null)) sentences.push(t(results.dpExplainNoMoments))
  if (result.curves.length === 1) sentences.push(t(first.discrete ? results.dpExplainBars : results.dpExplainCurve))
  const paragraphs = [sentences.join(' ')]

  if (shade) {
    const [a, b] = shade.cuts.map((cut) => shortNumber(cut, regional))
    const vars = { a, b: b ?? a, p: formatProbability(shade.probability, regional), p1: formatProbability(shade.pieces[0] ?? 0, regional), p2: formatProbability(shade.pieces[1] ?? 0, regional) }
    const target = shade.by === 'probability' ? formatProbability(shade.values[0], regional) : ''
    const byX = { right: results.dpShadeRight, left: results.dpShadeLeft, both: results.dpShadeBoth, middle: results.dpShadeMiddle }
    const byP = { right: results.dpCutRight, left: results.dpCutLeft, both: results.dpCutBoth, middle: results.dpCutMiddle }
    const words = [t((shade.by === 'x' ? byX : byP)[shade.area], { ...vars, target })]
    if (shade.by === 'probability' && first.discrete) words.push(t(results.dpCutDiscrete, { target }))
    paragraphs.push(words.join(' '))
  }

  const glossary = [
    noneDiscrete ? null : { term: t(results.dpProbability), text: t(results.dpGlossaryProbability) },
    allDiscrete ? null : { term: t(results.dpDensity), text: t(results.dpGlossaryDensity) },
    shade ? { term: t(results.dpTail), text: t(results.dpGlossaryTail) } : null,
  ].filter((entry) => entry !== null)

  return {
    tables,
    graphs: [{ title: t(results.dpPlotTitle), drawing, parts: [], key: [t(allDiscrete ? results.dpKeyBars : noneDiscrete ? results.dpKeyCurve : results.dpKeyMixed), ...(shade ? [t(results.dpKeyShade)] : [])].join(' ') }],
    explain: paragraphs,
    glossary,
  }
}
