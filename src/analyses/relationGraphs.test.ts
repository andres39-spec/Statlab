// The views and drawings of Graph › Scatterplot, Matrix plot and Bubble plot, from results built
// here (their Python is checked against NIST's Norris data and textbook values in
// relationGraphs.python.test.ts).
import { describe, expect, it } from 'vitest'
import { groupStyle, keySizes } from '../charts/scatter'
import type { Shape } from '../charts/shapes'
import type { Regional } from '../data/regional'
import { isBubblePlotResult, isMatrixPlotResult, isScatterplotResult, type BubblePlotResult, type LineFit, type MatrixPlotResult, type ScatterplotResult } from './relationGraphsResult'
import { resultView } from './view'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }
const MX: Regional = { decimal: ',', dateOrder: 'dmy' }

const parts = (shapes: Shape[], part: string) => shapes.filter((shape) => shape.part === part)
const texts = (shapes: Shape[], part: string) => parts(shapes, part).map((shape) => (shape.kind === 'text' ? shape.text : ''))

// y = 0.05 + 1.99x through (1, 2.1), (2, 3.9), (3, 6.2), (4, 7.8), (5, 10.1): Sxx = 10, Sxy = 19.9,
// Syy = 39.708, SSE = 0.107.
const fit: LineFit = { r: 19.9 / Math.sqrt(10 * 39.708), intercept: 0.05, slope: 1.99, s: Math.sqrt(0.107 / 3), rsq: 39.601 / 39.708 }

describe('scatterplot view', () => {
  const plain: ScatterplotResult = {
    kind: 'scatterplot',
    groupName: null,
    line: 'linear',
    pairs: [{ y: { name: 'Strength', decimals: 1 }, x: { name: 'Temp', decimals: 0 }, missing: 1, groups: [{ group: null, x: [1, 2, 3, 4, 5], y: [2.1, 3.9, 6.2, 7.8, 10.1], fit }] }],
  }
  const grouped: ScatterplotResult = {
    kind: 'scatterplot',
    groupName: 'Mold',
    line: 'connect',
    pairs: [
      {
        y: { name: 'Strength', decimals: 1 },
        x: { name: 'Temp', decimals: 0 },
        missing: 0,
        groups: [
          { group: 'M1', x: [1, 2, 3], y: [2.1, 3.9, 6.2], fit: { r: 0.99, intercept: 0, slope: 2.05, s: 0.2, rsq: 0.98 } },
          { group: 'M2', x: [5, 4], y: [7.8, 7.8], fit: { r: null, intercept: 7.8, slope: 0, s: null, rsq: null } },
        ],
      },
    ],
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isScatterplotResult(plain)).toBe(true)
    expect(isScatterplotResult(grouped)).toBe(true)
    expect(isScatterplotResult({ ...plain, line: 'quadratic' })).toBe(false)
    expect(isScatterplotResult({ ...plain, pairs: [{ ...plain.pairs[0], groups: [{ ...plain.pairs[0].groups[0], y: [1, 2] }] }] })).toBe(false)
  })

  it('reads the correlation and the least-squares line in words and in the subtitle', () => {
    const view = resultView(plain, US, 'en')
    expect(view.tables[0].caption).toBe('Correlation and least-squares line')
    expect(view.tables[0].table.rows).toEqual([['Strength', 'Temp', '5', '0.999', '0.050000', '1.9900', '0.189', '99.7%']])
    expect(view.explain[0]).toBe(
      '5 points of Strength against Temp. r = 0.999: a very strong positive straight-line relationship. The least-squares line is Strength = 0.05 + 1.99 Temp: on average, Strength changes by 1.99 for each unit increase in Temp. It accounts for 99.7% of the variation in Strength, and the points scatter around it with a standard deviation of 0.189. 1 row was left out for a missing value.',
    )
    const { shapes, label } = view.graphs[0].drawing
    expect(view.graphs[0].title).toBe('Scatterplot of Strength vs Temp')
    expect(texts(shapes, 'subtitle')).toEqual(['Strength = 0.05 + 1.99 Temp · S 0.189 · R-sq 99.7%'])
    expect(parts(shapes, 'point')).toHaveLength(5)
    expect(parts(shapes, 'point')[0].tip).toBe('Temp: 1, Strength: 2.1')
    expect(parts(shapes, 'fit')).toHaveLength(1)
    expect(parts(shapes, 'legend')).toHaveLength(0)
    expect(label).toBe('Scatterplot of Strength vs Temp: 5 points, r = 0.999.')
    expect(view.glossary.map((entry) => entry.term)).toEqual(['r', 'Least-squares line', 'R-sq', 'S'])
  })

  it('marks groups with colors and symbols and joins each group’s points in x order', () => {
    const view = resultView(grouped, US, 'en')
    expect(view.tables[0].caption).toBe('Correlation')
    expect(view.tables[0].table.rows).toEqual([
      ['Strength', 'Temp', 'M1', '3', '0.990'],
      ['Strength', 'Temp', 'M2', '2', '*'],
    ])
    expect(view.explain[0]).toBe(
      '3 points of Strength against Temp for M1. r = 0.990: a very strong positive straight-line relationship. 2 points of Strength against Temp for M2. Their correlation is undefined, since one of the two never changes.',
    )
    const { shapes } = view.graphs[0].drawing
    expect(texts(shapes, 'subtitle')).toEqual([])
    const legend = parts(shapes, 'legend')
    expect(legend).toHaveLength(2)
    expect(legend.map((shape) => (shape.kind === 'circle' || shape.kind === 'polygon' ? shape.fill : null))).toEqual([groupStyle(0).color, groupStyle(1).color])
    const connect = parts(shapes, 'connect') as Extract<Shape, { kind: 'path' }>[]
    expect(connect).toHaveLength(2)
    // M2's points come as x = 5, 4 and are joined from 4 to 5.
    expect(connect[1].points[0][0]).toBeLessThan(connect[1].points[1][0])
    expect(view.graphs[0].key).toBe('Each point is one row of the worksheet. The line joins the points from the smallest x to the largest. Colors and symbols mark the groups of Mold.')
  })

  it('gives the fifth group the first color with a new symbol', () => {
    expect(groupStyle(4)).toEqual({ color: groupStyle(0).color, symbol: 'square' })
    expect(groupStyle(9).symbol).toBe('triangle')
  })

  it('speaks Spanish with decimal commas', () => {
    const view = resultView(plain, MX, 'es')
    expect(view.explain[0]).toContain('La recta de mínimos cuadrados es Strength = 0,05 + 1,99 Temp: en promedio, Strength cambia 1,99 por cada unidad que aumenta Temp.')
    expect(view.graphs[0].title).toBe('Gráfica de dispersión de Strength vs. Temp')
    expect(parts(view.graphs[0].drawing.shapes, 'point')[0].tip).toBe('Temp: 1; Strength: 2,1')
  })
})

describe('matrix plot view', () => {
  const values = { A: [1, 2, 3, 4, 5], B: [2.1, 3.9, 6.2, 7.8, 10.1], C: [5, 3, 4, 1, null] }
  const matrix: MatrixPlotResult = {
    kind: 'matrix-plot',
    layout: 'full',
    line: false,
    groupName: null,
    groupNames: [],
    groups: null,
    variables: [
      { name: 'A', decimals: 0, values: values.A },
      { name: 'B', decimals: 1, values: values.B },
      { name: 'C', decimals: 0, values: values.C },
    ],
    r: [
      [1, 0.999, -0.8],
      [0.999, 1, -0.79],
      [-0.8, -0.79, 1],
    ],
    n: [
      [5, 5, 4],
      [5, 5, 4],
      [4, 4, 4],
    ],
    fits: null,
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isMatrixPlotResult(matrix)).toBe(true)
    expect(isMatrixPlotResult({ ...matrix, r: matrix.r.slice(1) })).toBe(false)
    expect(isMatrixPlotResult({ ...matrix, groups: [0, 0, 1, 1, 1], groupNames: ['x'] })).toBe(false)
    expect(isMatrixPlotResult({ ...matrix, line: true, fits: [[null, [fit], [fit]], [[fit], null, [fit]], [[fit], [fit], null]] })).toBe(true)
  })

  it('tabulates the correlations below the diagonal and names the closest pair in column order', () => {
    const view = resultView(matrix, US, 'en')
    expect(view.tables[0].caption).toBe('Pearson correlations (rows with both values)')
    expect(view.tables[0].table.head).toEqual(['', 'A', 'B'])
    expect(view.tables[0].table.rows).toEqual([
      ['B', '0.999', ''],
      ['C', '-0.800', '-0.790'],
    ])
    // C has a missing value, so the pairs have different counts and get their own table.
    expect(view.tables[1].table.rows).toEqual([
      ['B', '5', ''],
      ['C', '4', '4'],
    ])
    expect(view.explain[0]).toBe(
      'A and B are the most closely related pair. r = 0.999: a very strong positive straight-line relationship. Other pairs with |r| of 0.5 or more: A – C (r = -0.80), B – C (r = -0.79).',
    )
  })

  it('draws a panel for every pair both ways, or each pair once', () => {
    const full = resultView(matrix, US, 'en').graphs[0].drawing
    expect(parts(full.shapes, 'panel')).toHaveLength(6)
    expect(texts(full.shapes, 'name')).toEqual(['A', 'B', 'C'])
    // C's missing value leaves 4 points in its panels; the others have 5.
    expect(parts(full.shapes, 'point')).toHaveLength(5 + 4 + 5 + 4 + 4 + 4)
    expect(full.label).toBe('Matrix plot of A, B, C: 3 variables in 6 panels.')
    const lower = resultView({ ...matrix, layout: 'lower' }, US, 'en').graphs[0].drawing
    expect(parts(lower.shapes, 'panel')).toHaveLength(3)
    expect(lower.label).toBe('Matrix plot of A, B, C: 3 variables in 3 panels.')
    // In the lower layout, the top row and the right column hold no panels and get no ticks.
    const point = parts(lower.shapes, 'point')[0]
    expect(point.tip).toBe('B: 2.1, A: 1')
  })

  it('colors the points and lines by group and draws one line per group', () => {
    // Level lines at each group's mean of the row variable, so every line lies inside its panel.
    const level = (intercept: number): LineFit => ({ r: 0, intercept, slope: 0, s: 1, rsq: 0 })
    const means = [
      [2, 4.5],
      [4.0667, 8.95],
      [4, 1],
    ]
    const groupedFits = (i: number, j: number) => (i === j ? null : means[i].map(level))
    const grouped: MatrixPlotResult = {
      ...matrix,
      line: true,
      groupName: 'Shift',
      groupNames: ['Day', 'Night'],
      groups: [0, 0, 0, 1, 1],
      fits: [0, 1, 2].map((i) => [0, 1, 2].map((j) => groupedFits(i, j))),
    }
    const view = resultView(grouped, US, 'en')
    const { shapes } = view.graphs[0].drawing
    expect(parts(shapes, 'legend')).toHaveLength(2)
    // Both groups in the A–B panels; only Day in C's, as Night has a single complete pair there.
    expect(parts(shapes, 'fit')).toHaveLength(2 * 2 + 4 * 1)
    expect(new Set(parts(shapes, 'fit').map((shape) => shape.kind === 'line' && shape.color))).toEqual(new Set([groupStyle(0).color, groupStyle(1).color]))
    expect(view.graphs[0].title).toBe('Matrix plot of A, B, C by Shift')
    expect(view.graphs[0].key).toContain('Lines are least-squares lines. Colors and symbols mark the groups of Shift.')
  })
})

describe('bubble plot view', () => {
  const stats = (name: string, decimals: number, mean: number, stdev: number, minimum: number, maximum: number) => ({ name, decimals, mean, stdev, minimum, maximum })
  const bubbles: BubblePlotResult = {
    kind: 'bubble-plot',
    y: stats('Scrap', 1, 3, 1, 2, 4),
    x: stats('Speed', 0, 20, 10, 10, 30),
    size: stats('Cost', 0, 200, 100, 100, 300),
    groupName: null,
    groupNames: [],
    labelName: 'Press',
    points: [
      { x: 10, y: 2, size: 100, group: null, label: 'P1' },
      { x: 20, y: 3, size: 200, group: null, label: 'P2' },
      { x: 30, y: 4, size: 300, group: null, label: 'P3' },
    ],
    missing: 1,
    negative: 1,
    r: 1,
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isBubblePlotResult(bubbles)).toBe(true)
    expect(isBubblePlotResult({ ...bubbles, points: [{ ...bubbles.points[0], group: 0 }] })).toBe(false)
    expect(isBubblePlotResult({ ...bubbles, negative: -1 })).toBe(false)
  })

  it('makes each bubble’s area, not its radius, proportional to the size', () => {
    const view = resultView(bubbles, US, 'en')
    const circles = parts(view.graphs[0].drawing.shapes, 'bubble') as Extract<Shape, { kind: 'circle' }>[]
    expect(circles).toHaveLength(3)
    // Drawn largest first, so the small ones stay visible on top.
    expect(circles.map((c) => c.tip)).toEqual(['Speed: 30, Scrap: 4.0, Cost: 300 (P3)', 'Speed: 20, Scrap: 3.0, Cost: 200 (P2)', 'Speed: 10, Scrap: 2.0, Cost: 100 (P1)'])
    expect((circles[0].r / circles[2].r) ** 2).toBeCloseTo(3, 10)
    expect(texts(view.graphs[0].drawing.shapes, 'bubble-label')).toEqual(['P3', 'P2', 'P1'])
    expect(texts(view.graphs[0].drawing.shapes, 'subtitle')).toEqual(['Bubble area proportional to Cost'])
    // The size key's circles match bubbles of their sizes.
    const key = parts(view.graphs[0].drawing.shapes, 'size-key').filter((shape): shape is Extract<Shape, { kind: 'circle' }> => shape.kind === 'circle')
    expect(key.map((c) => c.r)).toEqual(circles.map((c) => c.r))
    expect(keySizes(300)).toEqual([300, 200, 100])
  })

  it('says which bubbles are largest and what was left out', () => {
    const view = resultView(bubbles, US, 'en')
    expect(view.tables[0].caption).toBe('The plotted bubbles')
    expect(view.tables[0].table.rows.map((row) => row[0])).toEqual(['Speed', 'Scrap', 'Cost'])
    expect(view.explain[0]).toBe(
      '3 bubbles. For Speed and Scrap, r = 1.000: a very strong positive straight-line relationship. The largest bubble is P3 (Cost 300) and the smallest P1 (Cost 100). 1 row was left out for a missing value. 1 row with a negative size was left out: an area cannot be negative.',
    )
    const unnamed = resultView({ ...bubbles, labelName: null, points: bubbles.points.map((p) => ({ ...p, label: null })) }, MX, 'es')
    expect(unnamed.explain[0]).toContain('La burbuja más grande es la burbuja en (30; 4,0) (Cost 300)')
  })

  it('colors bubbles by group with circles in the legend', () => {
    const grouped = { ...bubbles, groupName: 'Plant', groupNames: ['North', 'South'], points: bubbles.points.map((p, i) => ({ ...p, group: i < 2 ? 0 : 1 })) }
    const { shapes } = resultView(grouped, US, 'en').graphs[0].drawing
    expect(parts(shapes, 'legend').every((shape) => shape.kind === 'circle')).toBe(true)
    expect(new Set(parts(shapes, 'bubble').map((shape) => shape.kind === 'circle' && shape.color))).toEqual(new Set([groupStyle(0).color, groupStyle(1).color]))
  })
})
