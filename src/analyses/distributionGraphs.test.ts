// The views and drawings of Graph › Distribution plot and Graph › Probability plot, from results
// built here (their Python is checked in *.python.test.ts).
import { describe, expect, it } from 'vitest'
import type { Shape } from '../charts/shapes'
import { binomialPdf, normalInv, normalPdf } from '../data/distributions'
import type { Regional } from '../data/regional'
import { isDistributionPlotResult, isProbabilityPlotResult, type DistributionPlotResult, type ProbabilityPlotColumn, type ProbabilityPlotResult } from './distributionResult'
import { formatProbability } from './distributionPlotView'
import { TABLE_PERCENTS } from './probabilityPlot'
import { resultView } from './view'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }
const MX_COMMA: Regional = { decimal: ',', dateOrder: 'dmy' }

const parts = (shapes: Shape[], part: string) => shapes.filter((shape) => shape.part === part)
const texts = (shapes: Shape[], part: string) => parts(shapes, part).map((shape) => (shape.kind === 'text' ? shape.text : ''))

function normalCurve(mean = 0, sd = 1) {
  const x = Array.from({ length: 401 }, (_, i) => mean + sd * (-4 + (8 * i) / 400))
  // The cuts are in the grid, as the Python puts them there.
  x.push(mean - 1.96 * sd, mean + 1.96 * sd)
  x.sort((a, b) => a - b)
  return { id: 'normal' as const, values: [mean, sd], discrete: false, x, y: x.map((v) => normalPdf(v, mean, sd)), mean, sd }
}

describe('distribution plot view', () => {
  const both: DistributionPlotResult = {
    kind: 'distribution-plot',
    curves: [normalCurve()],
    shade: { by: 'x', area: 'both', values: [-1.96, 1.96], cuts: [-1.96, 1.96], probability: 0.0499957902964, pieces: [0.0249978951482, 0.0249978951482] },
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isDistributionPlotResult(both)).toBe(true)
    expect(isDistributionPlotResult({ ...both, shade: { ...both.shade, cuts: [] } })).toBe(false)
    expect(isDistributionPlotResult({ ...both, curves: [{ ...both.curves[0], id: 'cauchy' }] })).toBe(false)
    expect(isDistributionPlotResult({ ...both, curves: [] })).toBe(false)
    // A normal curve saved with its mean alone once drew "standard deviation = NaN" or threw.
    expect(isDistributionPlotResult({ ...both, curves: [{ ...both.curves[0], values: [0] }] })).toBe(false)
    expect(isDistributionPlotResult({ ...both, curves: [{ ...both.curves[0], values: [0, 1, 2] }] })).toBe(false)
  })

  it('shades both tails, labels the cuts and gives each tail’s probability', () => {
    const view = resultView(both, US, 'en')
    expect(view.tables[0].table.rows).toEqual([['Normal, mean = 0, standard deviation = 1', '0', '1']])
    expect(view.tables[1].caption).toBe('Shaded area')
    expect(view.tables[1].table.rows).toEqual([
      ['P(X ≤ -1.96)', '0.0250'],
      ['P(X ≥ 1.96)', '0.0250'],
      ['Both tails', '0.0500'],
    ])
    expect(view.explain[1]).toBe('The shaded area is the probability of a value of -1.96 or less, or of 1.96 or more: 0.0500 in all, 0.0250 in the left tail and 0.0250 in the right.')
    const { shapes, label } = view.graphs[0].drawing
    expect(parts(shapes, 'shaded')).toHaveLength(2)
    expect(parts(shapes, 'cut')).toHaveLength(2)
    expect(texts(shapes, 'cut-label')).toEqual(['-1.96', '1.96'])
    expect(texts(shapes, 'probability')).toEqual(['0.0250', '0.0250'])
    expect(texts(shapes, 'subtitle')).toEqual(['Normal, mean = 0, standard deviation = 1'])
    expect(label).toContain('P(X ≤ -1.96) = 0.0250')
    // The shaded tails lie outside the cuts, under the curve.
    const shaded = parts(shapes, 'shaded') as Extract<Shape, { kind: 'polygon' }>[]
    const cut = parts(shapes, 'cut') as Extract<Shape, { kind: 'line' }>[]
    expect(Math.max(...shaded[0].points.map(([x]) => x))).toBeCloseTo(cut[0].x1, 6)
    expect(Math.min(...shaded[1].points.map(([x]) => x))).toBeCloseTo(cut[1].x1, 6)
  })

  it('names the cut for a probability, and draws counts as bars with the tail highlighted', () => {
    const x = Array.from({ length: 11 }, (_, i) => i)
    const result: DistributionPlotResult = {
      kind: 'distribution-plot',
      curves: [{ id: 'binomial', values: [10, 0.3], discrete: true, x, y: x.map((k) => binomialPdf(k, 10, 0.3)), mean: 3, sd: Math.sqrt(2.1) }],
      shade: { by: 'probability', area: 'right', values: [0.05], cuts: [6], probability: 0.0473489874, pieces: [0.0473489874] },
    }
    const view = resultView(result, US, 'en')
    expect(view.explain[1]).toBe(
      'The right tail with probability 0.0500 starts at 6: P(X ≥ 6) = 0.0473. Counts go in whole steps, so a tail rarely holds exactly the probability asked for: each tail is the largest one that does not exceed its share.',
    )
    const { shapes } = view.graphs[0].drawing
    expect(parts(shapes, 'shaded')).toHaveLength(5)
    expect(parts(shapes, 'bar')).toHaveLength(6)
    expect(parts(shapes, 'bar')[0].tip).toBe('P(X = 0) = 0.0282')
    // The shaded bars are solid, the others lightly filled.
    expect(parts(shapes, 'shaded').every((shape) => shape.kind === 'rect' && shape.fill === 'box')).toBe(true)
    expect(parts(shapes, 'bar').every((shape) => shape.kind === 'rect' && shape.fill === 'boxFill')).toBe(true)
    expect(view.graphs[0].key).toContain('Each bar shows the probability of that value.')
    expect(view.glossary.map((entry) => entry.term)).toEqual(['Probability', 'Tail'])
  })

  it('overlays several distributions with a key, and stars a mean that does not exist', () => {
    const t1 = { id: 't' as const, values: [1], discrete: false, x: [-5, 0, 5], y: [0.012, 0.318, 0.012], mean: null, sd: null }
    const result: DistributionPlotResult = { kind: 'distribution-plot', curves: [normalCurve(), t1], shade: null }
    const view = resultView(result, US, 'en')
    expect(view.tables).toHaveLength(1)
    expect(view.tables[0].table.rows[1]).toEqual(['t, degrees of freedom = 1', '*', '*'])
    expect(view.explain[0]).toContain('The graph overlays 2 distributions')
    expect(view.explain[0]).toContain('A mean or standard deviation shown as * does not exist')
    const { shapes, height } = view.graphs[0].drawing
    expect(parts(shapes, 'legend')).toHaveLength(2)
    expect(height).toBeGreaterThan(380)
    expect(parts(shapes, 'subtitle')).toHaveLength(0)
  })

  it('speaks Spanish with decimal commas', () => {
    const view = resultView({ ...both, shade: { ...both.shade!, area: 'middle', probability: 0.95, pieces: [0.95] } }, MX_COMMA, 'es')
    expect(view.tables[1].table.rows).toEqual([['P(-1,96 ≤ X ≤ 1,96)', '0,9500']])
    expect(view.explain[1]).toBe('El área sombreada es la probabilidad de un valor de -1,96 a 1,96: P(-1,96 ≤ X ≤ 1,96) = 0,9500.')
  })

  it('writes small probabilities with significant digits', () => {
    expect(formatProbability(0.000287, US)).toBe('0.000287')
    expect(formatProbability(2.87e-9, US)).toBe('2.87e-9')
    expect(formatProbability(0.999999, US)).toBe('>0.9999')
    expect(formatProbability(0, US)).toBe('0')
  })
})

/** A column as the Python returns it, for a fitted Weibull or normal. */
function column(name: string, sorted: number[], line: (p: number) => number, params: number[], ad: number, p: ProbabilityPlotColumn['p']): ProbabilityPlotColumn {
  const n = sorted.length
  const linePercents = Array.from({ length: 181 }, (_, i) => 100 * (0.5 + 0.5 * Math.tanh((-4.5 + i * 0.05) * 0.8)))
  return {
    name,
    decimals: 1,
    n,
    missing: 1,
    problem: null,
    params,
    ad,
    p,
    sorted,
    percent: sorted.map((_, i) => (100 * (i + 1 - 0.3)) / (n + 0.4)),
    line: { percent: linePercents, fit: linePercents.map(line), lower: linePercents.map((q) => line(q) * 0.8), upper: linePercents.map((q) => line(q) * 1.25) },
    percentiles: TABLE_PERCENTS.map((percent) => ({ percent, value: line(percent), lower: line(percent) * 0.8, upper: line(percent) * 1.25 })),
  }
}

describe('probability plot view', () => {
  const weibullLine = (p: number) => 100 * (-Math.log1p(-p / 100)) ** (1 / 2)
  const weibull: ProbabilityPlotResult = {
    kind: 'probability-plot',
    distribution: 'weibull',
    level: 95,
    columns: [
      column('Hours', [12, 30, 45, 60, 80, 95, 110, 140, 170, 230], weibullLine, [2.0, 100], 0.214, null),
      { ...column('Bad', [0, 3, 5], weibullLine, [], 0, null), problem: 'nonpositive', params: [], ad: null, line: null, percentiles: [] },
    ],
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isProbabilityPlotResult(weibull)).toBe(true)
    expect(isProbabilityPlotResult({ ...weibull, distribution: 'gamma' })).toBe(false)
    expect(isProbabilityPlotResult({ ...weibull, columns: [{ ...weibull.columns[0], params: [2] }] })).toBe(false)
  })

  it('tabulates a Weibull fit without a p-value, on log axes with the confidence band', () => {
    const view = resultView(weibull, US, 'en')
    const [fits, percentiles] = view.tables
    expect(fits.caption).toBe('Fitted Weibull distribution')
    expect(fits.table.head).toEqual(['Variable', 'N', 'N*', 'Shape', 'Scale', 'AD'])
    expect(fits.table.rows).toEqual([
      ['Hours', '10', '1', '2.0000', '100.000', '0.214'],
      ['Bad', '3', '1', '*', '*', '*'],
    ])
    expect(percentiles.caption).toBe('Fitted percentiles of Hours, with 95% confidence intervals')
    expect(percentiles.table.head).toEqual(['Percent', 'Percentile', 'Lower', 'Upper'])
    expect(percentiles.table.rows[2]).toEqual(['10', '32.459', '25.967', '40.574'])
    expect(view.tables).toHaveLength(2)
    expect(view.graphs).toHaveLength(1)
    const { shapes } = view.graphs[0].drawing
    expect(parts(shapes, 'point')).toHaveLength(10)
    expect(parts(shapes, 'fit').length).toBeGreaterThan(0)
    expect(parts(shapes, 'lower').length).toBeGreaterThan(0)
    expect(parts(shapes, 'upper').length).toBeGreaterThan(0)
    // Values on a log scale: 1-2-5 ticks; percents on the Weibull scale.
    expect(texts(shapes, 'x-tick')).toEqual(expect.arrayContaining(['10', '20', '50', '100', '200']))
    expect(texts(shapes, 'y-tick')).toEqual(expect.arrayContaining(['1', '10', '50', '90', '99']))
    // Every line stays inside the plot.
    for (const shape of shapes) if (shape.kind === 'path') for (const [x] of shape.points) expect(x).toBeGreaterThanOrEqual(0)
    expect(view.explain[0]).toContain('For the 10 values of Hours, the fitted Weibull distribution has shape 2.0000 and scale 100.000.')
    expect(view.explain[0]).toContain('StatLab gives the Anderson-Darling statistic (0.214) without a p-value')
    expect(view.explain[0]).toContain('By the fit, 10% of values fall below 32.459 and half below 83.255')
    expect(view.explain[1]).toBe(
      'Bad has values at or below 0, which a Weibull distribution cannot produce, so it was not fitted. Try the normal distribution, or shift the values above 0 with Calc › Calculator.',
    )
    expect(view.glossary.map((entry) => entry.term)).toEqual(['Weibull', 'AD', 'Percentile', 'Confidence interval', 'Plotting position'])
  })

  it('gives the normal’s p-value, and leaves the band out without a confidence level', () => {
    const normalLine = (p: number) => 410.8 + 7.51 * normalInv(p / 100)!
    const result: ProbabilityPlotResult = {
      kind: 'probability-plot',
      distribution: 'normal',
      level: null,
      columns: [column('Tensile', [398, 400, 406, 406, 409, 409, 414, 414, 415, 417, 420, 422], normalLine, [410.8, 7.51], 0.198, { value: 0.858, bound: null })],
    }
    const view = resultView(result, US, 'es')
    expect(view.tables[0].caption).toBe('Distribución normal ajustada')
    expect(view.tables[0].table.head).toEqual(['Variable', 'N', 'N*', 'Media', 'Desv. est.', 'AD', 'Valor p'])
    expect(view.tables[0].table.rows[0].at(-1)).toBe('0.858')
    expect(view.tables[1].table.head).toEqual(['Porcentaje', 'Percentil'])
    const { shapes } = view.graphs[0].drawing
    expect(parts(shapes, 'lower')).toHaveLength(0)
    expect(parts(shapes, 'fit').length).toBe(1)
    expect(view.explain[0]).toContain('El valor p de Anderson-Darling es 0.858, mayor que 0,05')
    expect(view.explain[0]).toContain('Con menos de 20 valores')
  })
})
