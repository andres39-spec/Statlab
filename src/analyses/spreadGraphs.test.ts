// The views and drawings of Graph › Dotplot and Graph › Interval plot, from results built here
// (their Python is checked against NIST and textbook values in spreadGraphs.python.test.ts).
import { describe, expect, it } from 'vitest'
import { dotplotDrawing } from '../charts/dotplot'
import type { Shape } from '../charts/shapes'
import type { Regional } from '../data/regional'
import { isDotplotResult, isIntervalPlotResult, type DotplotResult, type IntervalPlotResult } from './spreadGraphsResult'
import { resultView } from './view'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }
const MX: Regional = { decimal: ',', dateOrder: 'dmy' }

const parts = (shapes: Shape[], part: string) => shapes.filter((shape) => shape.part === part)
const texts = (shapes: Shape[], part: string) => parts(shapes, part).map((shape) => (shape.kind === 'text' ? shape.text : ''))

describe('dotplot view', () => {
  const gap: DotplotResult = {
    kind: 'dotplot',
    groupName: null,
    width: 0.1,
    rows: [{ variable: 'Gap', group: null, decimals: 1, n: 5, missing: 1, mean: 1.38, stdev: 0.164317, minimum: 1.2, median: 1.3, maximum: 1.6, centers: [1.2, 1.3, 1.5, 1.6], counts: [1, 2, 1, 1] }],
  }
  const byShift: DotplotResult = {
    kind: 'dotplot',
    groupName: 'Shift',
    width: 0.1,
    rows: [
      { variable: 'Gap', group: 'A', decimals: 1, n: 3, missing: 0, mean: 1.3, stdev: 0.1, minimum: 1.2, median: 1.3, maximum: 1.4, centers: [1.2, 1.3, 1.4], counts: [1, 1, 1] },
      { variable: 'Gap', group: 'B', decimals: 1, n: 2, missing: 0, mean: 1.55, stdev: 0.0707107, minimum: 1.5, median: 1.55, maximum: 1.6, centers: [1.5, 1.6], counts: [1, 1] },
    ],
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isDotplotResult(gap)).toBe(true)
    expect(isDotplotResult(byShift)).toBe(true)
    expect(isDotplotResult({ ...gap, width: 0 })).toBe(false)
    expect(isDotplotResult({ ...gap, rows: [{ ...gap.rows[0], counts: [1, 2, 1] }] })).toBe(false)
    expect(isDotplotResult({ ...gap, rows: [{ ...gap.rows[0], counts: [1, 0, 1, 1] }] })).toBe(false)
  })

  it('stacks one dot per value at the data’s resolution and says so', () => {
    const view = resultView(gap, US, 'en')
    expect(view.tables[0].table.rows).toEqual([['Gap', '5', '1', '1.380', '0.164', '1.200', '1.300', '1.600']])
    expect(view.explain).toEqual([
      'Gap: 5 values from 1.2 to 1.6, with median 1.300; the tallest stack holds 2 values at 1.3. 1 empty cell was left out.',
      'Dots stack in intervals of 0.1, the finest step the data are recorded to, so each possible value has its own column. Regular columns with empty ones between them come from rounding or a coarse gage, not from the process.',
    ])
    const graph = view.graphs[0]
    expect(graph.title).toBe('Dotplot of Gap')
    expect(graph.key).toBe('Each dot is one value; values in the same interval, 0.1 wide, stack up.')
    const dots = parts(graph.drawing.shapes, 'dot') as Extract<Shape, { kind: 'circle' }>[]
    expect(dots).toHaveLength(5)
    // The two values at 1.3 stack in one column, one above the other.
    const at13 = dots.filter((dot) => dot.tip === 'Gap: 2 values at 1.3')
    expect(at13).toHaveLength(2)
    expect(at13[0].cx).toBe(at13[1].cx)
    expect(at13[0].cy).toBeGreaterThan(at13[1].cy)
    expect(dots[0].tip).toBe('Gap: 1 value at 1.2')
    // One row: no row labels.
    expect(parts(graph.drawing.shapes, 'row-label')).toHaveLength(0)
  })

  it('gives each group a labelled row on one scale, and compares their medians', () => {
    const view = resultView(byShift, US, 'en')
    expect(view.tables[0].table.head.slice(0, 3)).toEqual(['Variable', 'Shift', 'N'])
    expect(view.explain[0]).toBe(
      'Gap, A: 3 values from 1.2 to 1.4, with median 1.300; no two share an interval. Gap, B: 2 values from 1.5 to 1.6, with median 1.550; no two share an interval. The medians run from 1.300 (A) to 1.550 (B).',
    )
    const { shapes, label } = view.graphs[0].drawing
    expect(view.graphs[0].title).toBe('Dotplot of Gap by Shift')
    expect(texts(shapes, 'row-label')).toEqual(['A', 'B'])
    expect(parts(shapes, 'row-line')).toHaveLength(1)
    expect(label).toBe('Dotplot of Gap by Shift. A: 3 values from 1.2 to 1.4; B: 2 values from 1.5 to 1.6.')
  })

  it('lets each dot stand for several values when a stack would not fit', () => {
    const centers = Array.from({ length: 21 }, (_, i) => i)
    const counts = centers.map((c) => (c === 10 ? 200 : 3))
    const { drawing, perDot } = dotplotDrawing({ title: 'T', xTitle: 'X', label: 'L', width: 1, rows: [{ name: 'X', centers, counts, tip: () => '' }], decimal: '.' })
    expect(perDot).toBeGreaterThan(1)
    // The tallest stack fits the plot.
    const dots = parts(drawing.shapes, 'dot') as Extract<Shape, { kind: 'circle' }>[]
    expect(Math.min(...dots.map((dot) => dot.cy - dot.r))).toBeGreaterThan(30)
    const columns = new Map<number, number>()
    for (const dot of dots) columns.set(dot.cx, (columns.get(dot.cx) ?? 0) + 1)
    expect(Math.max(...columns.values())).toBe(Math.ceil(200 / perDot))
    const view = resultView({ kind: 'dotplot', groupName: null, width: 1, rows: [{ variable: 'X', group: null, decimals: 0, n: 260, missing: 0, mean: 10, stdev: 3, minimum: 0, median: 10, maximum: 20, centers, counts }] }, US, 'en')
    expect(view.graphs[0].key).toBe(`Each dot stands for up to ${perDot} values; values in the same interval, 1 wide, stack up.`)
  })

  it('says when the intervals are wider than the data’s resolution, in Spanish too', () => {
    const wide: DotplotResult = { ...gap, width: 0.5, rows: [{ ...gap.rows[0], decimals: 2, centers: [1, 1.5], counts: [2, 3] }] }
    const view = resultView(wide, MX, 'es')
    expect(view.explain[1]).toBe('Los puntos se apilan en intervalos de 0,5, así que valores más cercanos que eso pueden compartir columna.')
    expect(view.graphs[0].title).toBe('Gráfica de puntos de Gap')
    expect(view.glossary.map((entry) => entry.term)).toEqual(['Gráfica de puntos', 'Ancho del intervalo', 'Mediana'])
  })
})

describe('interval plot view', () => {
  const ci: IntervalPlotResult = {
    kind: 'interval-plot',
    groupName: 'Line',
    bars: 'ci',
    level: 95,
    pooled: null,
    showData: true,
    rows: [
      { variable: 'Torque', group: 'A', decimals: 0, n: 3, missing: 0, mean: 10, stdev: 1, se: 0.57735, df: 2, lower: 7.51586, upper: 12.48414, values: [9, 10, 11] },
      { variable: 'Torque', group: 'B', decimals: 0, n: 3, missing: 0, mean: 16, stdev: 1, se: 0.57735, df: 2, lower: 13.51586, upper: 18.48414, values: [15, 16, 17] },
    ],
  }
  const se: IntervalPlotResult = {
    ...ci,
    bars: 'se',
    level: null,
    showData: false,
    pooled: [{ variable: 'Torque', stdev: 1, df: 4 }],
    rows: ci.rows.map(({ values: _values, ...row }) => ({ ...row, df: 4, lower: row.mean! - 0.57735, upper: row.mean! + 0.57735 })),
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isIntervalPlotResult(ci)).toBe(true)
    expect(isIntervalPlotResult(se)).toBe(true)
    expect(isIntervalPlotResult({ ...ci, level: 100 })).toBe(false)
    expect(isIntervalPlotResult({ ...ci, rows: [{ ...ci.rows[0], values: undefined }] })).toBe(false)
    expect(isIntervalPlotResult({ ...se, pooled: [{ variable: 'Torque', stdev: 1, df: -1 }] })).toBe(false)
  })

  it('draws each mean with its confidence interval and the data, and reads the gap between them', () => {
    const view = resultView(ci, US, 'en')
    expect(view.tables[0].caption).toBe('95% confidence intervals for the mean')
    expect(view.tables[0].table.head).toEqual(['Variable', 'Line', 'N', 'N*', 'Mean', 'StDev', 'SE Mean', 'Lower', 'Upper'])
    expect(view.tables[0].table.rows[0]).toEqual(['Torque', 'A', '3', '0', '10.00', '1.00', '0.58', '7.52', '12.48'])
    expect(view.explain[0]).toBe(
      'Torque, A: mean 10.00, with a 95% confidence interval from 7.52 to 12.48 (N = 3). Torque, B: mean 16.00, with a 95% confidence interval from 13.52 to 18.48 (N = 3). The intervals of A and B, the lowest and highest means, do not overlap, which points to a real difference between those means.',
    )
    const { shapes } = view.graphs[0].drawing
    expect(texts(shapes, 'subtitle')).toEqual(['95% CI for the mean'])
    expect(parts(shapes, 'mean')).toHaveLength(2)
    expect(parts(shapes, 'interval')).toHaveLength(2)
    expect(parts(shapes, 'cap')).toHaveLength(4)
    expect(parts(shapes, 'value')).toHaveLength(6)
    expect(parts(shapes, 'mean')[0].tip).toBe('Torque, A: mean 10.00, interval 7.52 to 12.48')
    expect(view.graphs[0].key).toBe('Dots are the means; bars are 95% confidence intervals for the mean. Light points beside them are the values.')
  })

  it('shows standard error bars with the pooled standard deviation, and warns they are not intervals', () => {
    const view = resultView(se, US, 'en')
    expect(view.tables[0].caption).toBe('Mean ± 1 standard error, with the pooled standard deviation')
    expect(view.tables[1].caption).toBe('Pooled standard deviation')
    expect(view.tables[1].table.rows).toEqual([['Torque', '1.00', '4']])
    expect(view.explain[0]).toContain('The intervals use the groups’ pooled standard deviation, 1.00, on 4 degrees of freedom')
    expect(view.explain[0]).toContain('Standard error bars are not confidence intervals; judge a difference with a test.')
    expect(texts(view.graphs[0].drawing.shapes, 'subtitle')).toEqual(['Mean ± 1 SE · pooled StDev 1.00'])
    expect(parts(view.graphs[0].drawing.shapes, 'value')).toHaveLength(0)
    expect(view.glossary.map((entry) => entry.term)).toEqual(['Standard error bar', 'SE Mean', 'Pooled StDev'])
  })

  it('warns that overlapping intervals prove nothing, in Spanish', () => {
    const overlap = { ...ci, rows: [ci.rows[0], { ...ci.rows[1], mean: 14, lower: 11.51586, upper: 16.48414 }] }
    const view = resultView(overlap, MX, 'es')
    expect(view.explain[0]).toContain('Los intervalos de A y B, la media más baja y la más alta, se traslapan. Eso no prueba que las medias sean iguales: prueba la diferencia.')
    expect(view.tables[0].caption).toBe('Intervalos de confianza de 95 % para la media')
    expect(view.tables[0].table.rows[1]).toEqual(['Torque', 'B', '3', '0', '14,00', '1,00', '0,58', '11,52', '16,48'])
  })
})
