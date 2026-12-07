// Capability results as views. The normal capability analysis: the process data, the within and
// overall indices (with confidence intervals when asked), parts per million out of specification,
// optional benchmark Z values and the capability histogram. The capability summary adds its control
// charts, the latest subgroups, a normal probability plot and the capability plot, stacked in one
// picture whose pieces a report can place on separate pages.
import { formatTick } from '../charts/axes'
import { capabilityHistogram, capabilityPlot, lastSubgroupsPlot } from '../charts/capability'
import { controlChartPanels, type ControlPanel } from '../charts/controlChart'
import { probabilityPlotDrawing } from '../charts/probabilityPlot'
import { stackDrawings, type Drawing } from '../charts/shapes'
import { displayNumber } from '../data/format'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import type { CapabilityResult, IndexName, IntervalName, WithinMethod } from './capabilityResult'
import { drawnPanel } from './controlChartView'
import { formatStatistic } from './descriptive'
import { formatP, pInWords, significant } from './normalityView'
import { numberTable, say, type ResultView, type ViewGraph, type ViewTable } from './view'

type Say = ReturnType<typeof say>

const METHOD: Record<WithinMethod, { unbiased: Localized; biased: Localized }> = {
  pooled: { unbiased: results.capMethodPooled, biased: results.capMethodPooledBiased },
  rbar: { unbiased: results.capMethodRbar, biased: results.capMethodRbar },
  sbar: { unbiased: results.capMethodSbar, biased: results.capMethodSbarBiased },
  'average-mr': { unbiased: results.capMethodAverageMr, biased: results.capMethodAverageMr },
  'median-mr': { unbiased: results.capMethodMedianMr, biased: results.capMethodMedianMr },
  mssd: { unbiased: results.capMethodMssd, biased: results.capMethodMssdBiased },
}

/** The width every piece of the summary shares, so their axes line up when stacked. */
const SUMMARY_WIDTH = 680

const fixed = (value: number | null, decimals: number, regional: Regional) => (value === null ? '*' : formatTick(value, decimals, regional.decimal))
const capitalized = (text: string) => text.charAt(0).toUpperCase() + text.slice(1)

/** The mean and σ within the indices use: the historical values where they were given. */
const meanUsed = (result: CapabilityResult) => result.historical.mean ?? result.mean

function specText(result: CapabilityResult, regional: Regional, t: Say): string {
  const lsl = result.lsl === null ? '' : displayNumber(result.lsl, regional)
  const usl = result.usl === null ? '' : displayNumber(result.usl, regional)
  if (result.lsl !== null && result.usl !== null) return t(results.capSpecBoth, { lsl, usl })
  return result.lsl !== null ? t(results.capSpecLower, { lsl }) : t(results.capSpecUpper, { usl })
}

function tables(result: CapabilityResult, regional: Regional, t: Say): ViewTable[] {
  const data = (value: number | null) => formatStatistic(value, 'Mean', result.decimals, regional)
  const spec = (value: number | null) => ({ shown: value === null ? '*' : displayNumber(value, regional), value })
  const mark = (text: string, given: boolean) => (given && text !== '*' ? t(results.capHistorical, { value: text }) : text)
  const head = [t(results.capItem), t(results.capValue)]
  const processRows = [
    { name: t(results.capLsl), cells: [spec(result.lsl)] },
    { name: t(results.capTarget), cells: [spec(result.target)] },
    { name: t(results.capUsl), cells: [spec(result.usl)] },
    { name: t(results.capSampleMean), cells: [{ shown: data(result.mean), value: result.mean }] },
  ]
  if (result.historical.mean !== null) processRows.push({ name: t(results.capHistoricalMean), cells: [{ shown: data(result.historical.mean), value: result.historical.mean }] })
  processRows.push(
    { name: t(results.capSampleN), cells: [{ shown: String(result.n), value: result.n }] },
    { name: t(results.statNMissing), cells: [{ shown: String(result.missing), value: result.missing }] },
  )
  if (!result.individuals) processRows.push({ name: t(results.capSubgroups), cells: [{ shown: String(result.subgroups), value: result.subgroups }] })
  processRows.push(
    { name: t(results.capStDevOverall), cells: [{ shown: data(result.sigma.overall), value: result.sigma.overall }] },
    { name: t(results.capStDevWithin), cells: [{ shown: mark(data(result.sigma.within), result.historical.sigma !== null), value: result.sigma.within }] },
  )

  // The indices, with their intervals (two-sided, or lower bounds) when asked for.
  const { confidence, intervals } = result
  const level = confidence ? formatTick(confidence.level * 100, confidence.level * 100 === Math.round(confidence.level * 100) ? 0 : 1, regional.decimal) : ''
  const intervalHead = !confidence ? [] : confidence.sides === 'two' ? [t(results.capLower, { level }), t(results.capUpper, { level })] : [t(results.capLowerBound, { level })]
  const indexTable = (names: readonly IndexName[]) =>
    numberTable(
      [t(results.capIndex), t(results.capValue), ...intervalHead],
      names.map((name) => {
        const value = result.indices[name]
        const interval = intervals && name in intervals ? intervals[name as IntervalName] : null
        const ends = intervalHead.length === 0 ? [] : (confidence?.sides === 'two' ? [0, 1] : [0]).map((k) => interval?.[k] ?? null)
        return { name, cells: [value, ...ends].map((v) => ({ shown: fixed(v, 2, regional), value: v })) }
      }),
    )
  const overallNames: IndexName[] = ['Pp', 'PPL', 'PPU', 'Ppk']
  if (result.target !== null) overallNames.push('Cpm')

  const ppm = (value: number | null) => ({ shown: fixed(value, 2, regional), value })
  const ppmRow = (name: Localized, key: 'below' | 'above' | 'total') => ({
    name: t(name),
    cells: [ppm(result.ppm.observed[key]), ppm(result.ppm.overall[key]), ppm(result.ppm.within[key])],
  })
  const out: ViewTable[] = [
    { caption: t(results.capProcessData), table: numberTable(head, processRows) },
    { caption: t(results.capPotential), table: indexTable(['Cp', 'CPL', 'CPU', 'Cpk']) },
    { caption: t(results.capOverallCapability), table: indexTable(overallNames) },
    {
      caption: t(results.capPerformance),
      table: numberTable(
        [t(results.capItem), t(results.capObserved), t(results.capExpectedOverall), t(results.capExpectedWithin)],
        [ppmRow(results.capPpmBelow, 'below'), ppmRow(results.capPpmAbove, 'above'), ppmRow(results.capPpmTotal, 'total')],
      ),
    },
  ]
  if (result.zValues) {
    const z = (value: number | null) => ({ shown: fixed(value, 2, regional), value })
    out.push({
      caption: t(results.capZTable),
      table: numberTable(
        [t(results.capIndex), t(results.capOverall), t(results.capWithin)],
        [
          { name: t(results.capZBench), cells: [z(result.z.overall.bench), z(result.z.within.bench)] },
          { name: t(results.capZLsl), cells: [z(result.z.overall.lsl), z(result.z.within.lsl)] },
          { name: t(results.capZUsl), cells: [z(result.z.overall.usl), z(result.z.within.usl)] },
        ],
      ),
    })
  }
  if (result.summary) {
    const { a2, p } = result.summary.normality
    out.push({
      caption: t(results.capNormality),
      table: {
        head: [t(results.capA2), t(results.normalityPValue)],
        rows: [[fixed(a2, 3, regional), formatP(p, regional)]],
        numeric: [true, true],
        sheet: {
          columns: [
            { name: t(results.capA2), type: 'numeric', values: [a2] },
            // As shown, so a bound stays a bound.
            { name: t(results.normalityPValue), type: 'text', values: [formatP(p, regional)] },
          ],
        },
      },
    })
  }
  return out
}

function histogram(result: CapabilityResult, regional: Regional, t: Say, width?: number, height?: number): Drawing {
  const edge = (value: number) => {
    const text = String(Number(value.toFixed(Math.min(10, result.decimals + 2))))
    return regional.decimal === ',' ? text.replace('.', ',') : text
  }
  const data = (value: number | null) => formatStatistic(value, 'Mean', result.decimals, regional)
  return capabilityHistogram({
    title: t(results.capHistogramTitle, { name: result.name }),
    yTitle: t(results.frequency),
    label: t(results.capHistogramLabel, {
      name: result.name,
      n: String(result.n),
      spec: specText(result, regional, t),
      mean: data(meanUsed(result)),
      within: data(result.sigma.within),
      overall: data(result.sigma.overall),
      cpk: fixed(result.indices.Cpk, 2, regional),
      ppk: fixed(result.indices.Ppk, 2, regional),
    }),
    bins: result.bins,
    n: result.n,
    mean: meanUsed(result),
    within: result.sigma.within,
    overall: result.sigma.overall,
    lsl: result.lsl,
    usl: result.usl,
    target: result.target,
    names: { lsl: t(results.capLsl), usl: t(results.capUsl), target: t(results.capTarget), within: t(results.capWithin), overall: t(results.capOverall) },
    tip: (low, high, count) => t(results.barTip, { low: edge(low), high: edge(high), count: String(count) }),
    decimal: regional.decimal,
    width,
    height,
  })
}

/** The capability summary's picture, piece by piece, and the readings of its control charts. */
function summaryGraph(result: CapabilityResult, regional: Regional, t: Say): { graph: ViewGraph; readings: string[] } | null {
  const summary = result.summary
  if (!summary || result.n === 0) return null
  const { row } = summary
  const family = summary.chart === 'i-mr' ? 'individuals' : 'subgroups'
  const data = (value: number | null) => formatStatistic(value, 'Mean', result.decimals, regional)
  const title = t(results.capTitleSummary, { name: result.name })
  const panels: ControlPanel[] = []
  const readings: string[] = []
  for (const panel of row.panels) {
    const drawn = drawnPanel(panel, row, family, regional, t)
    panels.push(drawn.panel)
    if (drawn.reading) readings.push(drawn.reading)
  }
  const charts = controlChartPanels({
    title,
    label: '',
    xTitle: t(family === 'individuals' ? results.ccObservation : results.ccSample),
    panels,
    stages: [],
    xLabels: row.labels,
    decimal: regional.decimal,
  })

  const count = summary.last.subgroups.length
  const lastTitle = t(result.individuals ? results.capLastObservations : results.capLastSubgroups, { count: String(count) })
  const pointName = (i: number) => (row.labels ? row.labels[i - 1] || '*' : t(result.individuals ? results.ccPointObservation : results.ccPointSample, { i: String(i) }))
  const center = row.stages[0]?.mean ?? meanUsed(result)
  const last = lastSubgroupsPlot({
    title: lastTitle,
    xTitle: t(family === 'individuals' ? results.ccObservation : results.ccSample),
    yTitle: t(results.capValues),
    label: t(results.capLastLabel, { title: lastTitle, mean: data(center) }),
    first: summary.last.start + 1,
    subgroups: summary.last.subgroups,
    individuals: result.individuals,
    center,
    xLabels: row.labels,
    tip: (i, value) => t(results.capLastTip, { At: capitalized(pointName(i)), value: formatTick(value, result.decimals, regional.decimal) }),
    decimal: regional.decimal,
    width: SUMMARY_WIDTH,
    height: 240,
  })

  const { a2, p } = summary.normality
  const a2Text = fixed(a2, 3, regional)
  const pText = formatP(p, regional)
  const probability = probabilityPlotDrawing({
    title: t(results.normalityPlotTitle, { name: result.name }),
    subtitle: t(results.summarySubtitle, { a2: a2Text, p: pText }),
    xTitle: result.name,
    yTitle: t(results.normalityPercent),
    label: '',
    sorted: summary.sorted,
    percent: summary.percent,
    mean: result.mean,
    stdev: result.sigma.overall,
    tip: (value, percent) => t(results.normalityPointTip, { value: formatTick(value, result.decimals, regional.decimal), percent: formatTick(percent, 1, regional.decimal) }),
    decimal: regional.decimal,
    width: SUMMARY_WIDTH,
    height: 340,
  })

  const half = result.tolerance / 2
  const mean = meanUsed(result)
  const span = (sigma: number | null) => (mean === null || sigma === null ? null : { low: data(mean - half * sigma), high: data(mean + half * sigma) })
  const spanText = (sigma: number | null) => {
    const s = span(sigma)
    return s ? t(results.capSpecBoth, { lsl: s.low, usl: s.high }) : '*'
  }
  const plot = capabilityPlot({
    title: t(results.capPlotTitle),
    label: t(results.capPlotLabel, { within: spanText(result.sigma.within), overall: spanText(result.sigma.overall), spec: specText(result, regional, t) }),
    mean,
    within: result.sigma.within,
    overall: result.sigma.overall,
    half,
    lsl: result.lsl,
    usl: result.usl,
    target: result.target,
    names: { within: t(results.capWithin), overall: t(results.capOverall), specs: t(results.capSpecs) },
    tip: {
      within: t(results.capIntervalTip, { name: t(results.capWithin), low: span(result.sigma.within)?.low ?? '*', high: span(result.sigma.within)?.high ?? '*' }),
      overall: t(results.capIntervalTip, { name: t(results.capOverall), low: span(result.sigma.overall)?.low ?? '*', high: span(result.sigma.overall)?.high ?? '*' }),
      specs: specText(result, regional, t),
    },
    decimal: regional.decimal,
    width: SUMMARY_WIDTH,
  })

  const parts = [...charts, last, histogram(result, regional, t, SUMMARY_WIDTH, 340), probability, plot]
  const label = t(results.capSummaryLabel, {
    name: result.name,
    count: String(count),
    a2: a2Text,
    p: pText,
    cpk: fixed(result.indices.Cpk, 2, regional),
    ppk: fixed(result.indices.Ppk, 2, regional),
  })
  return {
    graph: { title, drawing: stackDrawings(parts, label)!, parts, key: t(results.capSummaryKey, { half: formatTick(half, half % 1 ? 1 : 0, regional.decimal) }) },
    readings,
  }
}

function readings(result: CapabilityResult, regional: Regional, lang: Lang): string[] {
  const t = say(lang)
  const data = (value: number | null) => formatStatistic(value, 'Mean', result.decimals, regional)
  const index = (value: number | null) => fixed(value, 2, regional)
  const { Cp: cp, CPL: cpl, CPU: cpu, Cpk: cpk, Ppk: ppk } = result.indices
  const out: string[] = []
  if (result.n < 2 || result.sigma.overall === null) return [t(results.capExplainNoData, { name: result.name })]
  if (result.sigma.overall === 0) return [t(results.capExplainNoSpread, { name: result.name })]

  // The indices: how far the nearer limit is, centering, and short against long term.
  const indices: string[] = []
  if (cpk !== null) {
    const lower = cpl !== null && (cpu === null || cpl <= cpu)
    indices.push(t(results.capExplainCpk, { cpk: index(cpk), limit: t(lower ? results.capLsl : results.capUsl), z: fixed(cpk * (result.tolerance / 2), 2, regional), ppk: index(ppk) }))
  } else indices.push(t(results.capExplainNoWithin))
  const mean = meanUsed(result)
  if (result.lsl === null || result.usl === null) indices.push(t(results.capExplainOneSided))
  else if (cp !== null && cpk !== null && mean !== null) {
    const middle = (result.lsl + result.usl) / 2
    if (cp - cpk <= Math.max(0.05, 0.1 * cp)) indices.push(t(results.capExplainCentered, { cp: index(cp) }))
    else indices.push(t(results.capExplainOffCenter, { cp: index(cp), offset: data(Math.abs(mean - middle)), side: t(mean > middle ? results.capSideUsl : results.capSideLsl) }))
  }
  if (cpk !== null && ppk !== null && result.historical.sigma === null) {
    if (ppk < 0.9 * cpk) indices.push(t(results.capExplainShifts, { ppk: index(ppk), cpk: index(cpk) }))
    else if (Math.abs(ppk - cpk) <= 0.1 * cpk) indices.push(t(results.capExplainStable, { ppk: index(ppk), cpk: index(cpk) }))
  }
  if (ppk !== null) indices.push(t(ppk >= 1.33 ? results.capExplainGood : results.capExplainBelow, { minimum: fixed(1.33, 2, regional), critical: fixed(1.67, 2, regional) }))
  const interval = result.intervals?.Ppk
  if (result.confidence && interval && interval[0] !== null) {
    const level = formatTick(result.confidence.level * 100, result.confidence.level * 100 === Math.round(result.confidence.level * 100) ? 0 : 1, regional.decimal)
    if (result.confidence.sides === 'two' && interval[1] !== null) indices.push(t(results.capExplainInterval, { level, low: index(interval[0]), high: index(interval[1]) }))
    else indices.push(t(results.capExplainBound, { level, low: index(interval[0]) }))
  }
  out.push(indices.join(' '))

  // Parts per million: from the normal curve, and counted in the data.
  const ppm: string[] = []
  const ppmText = (value: number | null) => (value === null ? '*' : formatTick(value, value >= 100 ? 0 : 2, regional.decimal))
  if (result.ppm.overall.total !== null) ppm.push(t(results.capExplainPpm, { overall: ppmText(result.ppm.overall.total), within: ppmText(result.ppm.within.total) }))
  const outside = Math.round(((result.ppm.observed.total ?? 0) * result.n) / 1e6)
  const n = String(result.n)
  if (outside === 0) ppm.push(t(results.capExplainObservedNone, { n }))
  else if (outside === 1) ppm.push(t(results.capExplainObservedOne, { n, ppm: ppmText(result.ppm.observed.total) }))
  else ppm.push(t(results.capExplainObserved, { count: String(outside), n, ppm: ppmText(result.ppm.observed.total) }))
  out.push(ppm.join(' '))

  // How the numbers were worked out.
  const how: string[] = []
  if (result.historical.sigma === null && result.sigma.within !== null) {
    const method = METHOD[result.method]
    how.push(t(results.capExplainMethod, { sigma: data(result.sigma.within), method: t(result.unbiased ? method.unbiased : method.biased, { d2: fixed(1.128, 3, regional), d4: fixed(0.954, 3, regional) }) }))
  }
  if (result.historical.mean !== null || result.historical.sigma !== null) how.push(t(results.capExplainHistorical))
  if (result.tolerance !== 6) how.push(t(results.capExplainTolerance, { k: formatTick(result.tolerance, result.tolerance % 1 ? 2 : 0, regional.decimal) }))
  if (result.missing === 1) how.push(t(results.explainMissingOne))
  else if (result.missing > 1) how.push(t(results.explainMissing, { missing: String(result.missing) }))
  if (result.summary?.normality.p) {
    const p = result.summary.normality.p
    how.push(t(significant(p) ? results.capExplainNotNormal : results.capExplainNormal, { p: pInWords(p, regional, lang) }))
  } else if (!result.summary) how.push(t(results.capExplainAssumptions))
  if (how.length) out.push(how.join(' '))
  return out
}

export function capabilityView(result: CapabilityResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const graphs: ViewGraph[] = []
  const explain: string[] = []
  if (result.analysis === 'summary') {
    const summary = summaryGraph(result, regional, t)
    if (summary) {
      graphs.push(summary.graph)
      explain.push([t(results.capExplainChartsFirst), ...summary.readings].join(' '))
    }
  } else if (result.n > 0) {
    const title = t(results.capHistogramTitle, { name: result.name })
    graphs.push({ title, drawing: histogram(result, regional, t), parts: [], key: t(results.capHistogramKey) })
  }
  explain.push(...readings(result, regional, lang))

  const glossary: ResultView['glossary'] = [
    { term: 'Cp', text: t(results.capGlossaryCp) },
    { term: 'Cpk', text: t(results.capGlossaryCpk) },
    { term: 'Pp, Ppk', text: t(results.capGlossaryPp) },
  ]
  if (result.target !== null) glossary.push({ term: 'Cpm', text: t(results.capGlossaryCpm) })
  glossary.push(
    { term: 'PPM', text: t(results.capGlossaryPpm) },
    { term: t(results.capStDevWithin), text: t(results.capGlossaryWithin) },
    { term: t(results.capStDevOverall), text: t(results.capGlossaryOverall) },
  )
  if (result.zValues) glossary.push({ term: t(results.capZBench), text: t(results.capGlossaryZ) })
  if (result.confidence) glossary.push({ term: t(results.glossaryCiTerm), text: t(results.capGlossaryCi) })
  if (result.summary) {
    glossary.push({ term: t(results.ccGlossaryLimitsTerm), text: t(results.ccGlossaryLimits) }, { term: 'A²', text: t(results.glossaryAd) })
  }
  return { tables: tables(result, regional, t), graphs, explain, glossary }
}
