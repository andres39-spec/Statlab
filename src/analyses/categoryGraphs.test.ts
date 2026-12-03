// The views and drawings of Graph › Bar chart and Graph › Pie chart, from results built here (their
// Python is checked against Freedman, Pisani and Purves's Berkeley table, Montgomery's etch rates
// and the Learn articles' examples in categoryGraphs.python.test.ts).
import { describe, expect, it } from 'vitest'
import { CATEGORY_FILLS, type Shape } from '../charts/shapes'
import type { Regional } from '../data/regional'
import { isBarChartResult, isPieChartResult, type BarChartResult, type PieChartResult } from './categoryGraphsResult'
import { resultView } from './view'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }
const MX: Regional = { decimal: ',', dateOrder: 'dmy' }

const parts = (shapes: Shape[], part: string) => shapes.filter((shape) => shape.part === part)
const texts = (shapes: Shape[], part: string) => parts(shapes, part).map((shape) => (shape.kind === 'text' ? shape.text : ''))
const fills = (shapes: Shape[], part: string) => parts(shapes, part).map((shape) => ('fill' in shape ? shape.fill : null))

const base = { kind: 'bar-chart', layout: 'cluster', percent: 'none', order: 'alphabetical', labels: true, decimals: 0, inner: null, percents: null, n: null, missing: 0 } as const

describe('bar chart view', () => {
  const counts: BarChartResult = {
    ...base,
    bars: 'counts',
    stat: null,
    yNames: [],
    categoryNames: ['Defect'],
    order: 'decreasing',
    outer: ['Scratch', 'Dent', 'Burr'],
    values: [[12], [7], [3]],
    missing: 1,
  }
  // Montgomery, Design and Analysis of Experiments, 8th ed., Table 3.1: the etch rate's average at each RF power.
  const etch: BarChartResult = {
    ...base,
    bars: 'function',
    stat: 'mean',
    yNames: ['Etch rate'],
    categoryNames: ['Power'],
    outer: ['160', '180', '200', '220'],
    values: [[551.2], [587.4], [625.4], [707]],
    n: [[5], [5], [5], [5]],
  }
  // Freedman, Pisani and Purves, Statistics, ch. 2 §4: 3,738 of 8,442 men and 1,494 of 4,321 women admitted.
  const admissions: BarChartResult = {
    ...base,
    bars: 'counts',
    stat: null,
    yNames: [],
    categoryNames: ['Sex', 'Decision'],
    layout: 'stack',
    percent: 'category',
    outer: ['Men', 'Women'],
    inner: ['Admitted', 'Rejected'],
    values: [
      [3738, 4704],
      [1494, 2827],
    ],
    percents: [
      [(3738 / 8442) * 100, (4704 / 8442) * 100],
      [(1494 / 4321) * 100, (2827 / 4321) * 100],
    ],
  }

  it('passes the project-file check when whole, and only then', () => {
    for (const result of [counts, etch, admissions]) expect(isBarChartResult(result)).toBe(true)
    expect(isBarChartResult({ ...counts, values: [[12], [7]] })).toBe(false)
    expect(isBarChartResult({ ...etch, n: [[5], [5], [5], [-1]] })).toBe(false)
    expect(isBarChartResult({ ...admissions, percents: [[44, 56]] })).toBe(false)
    expect(isBarChartResult({ ...counts, layout: 'overlap' })).toBe(false)
  })

  it('counts the rows of each category and names the tallest and shortest bars', () => {
    const view = resultView(counts, US, 'en')
    expect(view.tables[0].table.head).toEqual(['Defect', 'Count'])
    expect(view.tables[0].table.rows).toEqual([
      ['Scratch', '12'],
      ['Dent', '7'],
      ['Burr', '3'],
    ])
    expect(view.explain).toEqual(['The chart counts 22 rows in 3 categories of Defect.', 'The tallest bar is Scratch, at 12; the shortest is Burr, at 3.', '1 row without a category was left out.'])
    const { shapes, label } = view.graphs[0].drawing
    expect(view.graphs[0].title).toBe('Bar chart of Defect')
    // One series: outlined bars in the box colors, no legend, the value above each bar.
    expect(fills(shapes, 'bar')).toEqual(['boxFill', 'boxFill', 'boxFill'])
    expect(parts(shapes, 'legend')).toHaveLength(0)
    expect(texts(shapes, 'bar-value')).toEqual(['12', '7', '3'])
    expect(parts(shapes, 'bar')[0].tip).toBe('Scratch: 12')
    expect(label).toBe('Bar chart of Defect. Scratch 12; Dent 7; Burr 3.')
    // Bars stand on zero, in the order given, the tallest the tallest.
    const bars = parts(shapes, 'bar').map((shape) => (shape.kind === 'rect' ? shape : null)!)
    expect(bars.map((bar) => bar.y + bar.h)).toEqual([bars[0].y + bars[0].h, bars[0].y + bars[0].h, bars[0].y + bars[0].h])
    expect(bars[0].h / bars[2].h).toBeCloseTo(12 / 3, 6)
    expect(bars[0].x).toBeLessThan(bars[1].x)
    expect(view.glossary.map((entry) => entry.term)).toEqual(['bar chart'])
  })

  it('shows a statistic of a variable with the number of values behind each bar', () => {
    const view = resultView(etch, US, 'en')
    expect(view.graphs[0].title).toBe('Bar chart of Mean of Etch rate by Power')
    expect(view.tables[0].table.head).toEqual(['Power', 'Mean', 'N'])
    expect(view.tables[0].table.rows[3]).toEqual(['220', '707.00', '5'])
    expect(view.explain[0]).toBe('The tallest bar is 220, at 707.00; the shortest is 160, at 551.20.')
    // A mean's bar hides the spread of the values behind it.
    expect(view.explain[1]).toMatch(/spread/)
    expect(parts(view.graphs[0].drawing.shapes, 'bar')[0].tip).toBe('160: 551.20, from 5 values')
    expect(texts(view.graphs[0].drawing.shapes, 'y-title')).toEqual(['Mean of Etch rate'])
    // In Spanish, with a decimal comma.
    const es = resultView(etch, MX, 'es')
    expect(es.graphs[0].title).toBe('Gráfica de barras de Media de Etch rate por Power')
    expect(es.tables[0].table.rows[0]).toEqual(['160', '551,20', '5'])
  })

  it('stacks a second category with colors and a legend, as percents within each bar', () => {
    const view = resultView(admissions, US, 'en')
    expect(view.tables[0].table.head).toEqual(['Sex', 'Decision', 'Count', 'Percent within Sex'])
    expect(view.tables[0].table.rows).toEqual([
      ['Men', 'Admitted', '3738', '44.3%'],
      ['Men', 'Rejected', '4704', '55.7%'],
      ['Women', 'Admitted', '1494', '34.6%'],
      ['Women', 'Rejected', '2827', '65.4%'],
    ])
    expect(view.explain[0]).toBe('The chart counts 12763 rows in 2 categories of Sex.')
    expect(view.explain[1]).toBe('The largest share is Women, Rejected, at 65.4%; the smallest is Women, Admitted, at 34.6%.')
    const { shapes } = view.graphs[0].drawing
    expect(texts(shapes, 'subtitle')).toEqual(['Percent within each Sex'])
    // Each series keeps its color in every bar, in the fixed order; the legend names them.
    expect(fills(shapes, 'bar')).toEqual([CATEGORY_FILLS[0], CATEGORY_FILLS[1], CATEGORY_FILLS[0], CATEGORY_FILLS[1]])
    expect(fills(shapes, 'legend')).toEqual([CATEGORY_FILLS[0], CATEGORY_FILLS[1]])
    expect(texts(shapes, 'legend-title')).toEqual(['Decision'])
    // Every stack reaches 100%: the two segments of a bar meet, with a 2-pixel gap between them.
    const bars = parts(shapes, 'bar').map((shape) => (shape.kind === 'rect' ? shape : null)!)
    const [admitted, rejected] = [bars[0], bars[1]]
    expect(admitted.y - (rejected.y + rejected.h)).toBeCloseTo(2, 6)
    expect(texts(shapes, 'bar-value')).toEqual(['44.3%', '55.7%', '34.6%', '65.4%'])
    expect(parts(shapes, 'bar')[0].tip).toBe('Men, Admitted: 44.3% (3738)')
    expect(view.graphs[0].key).toBe('Each stacked bar is a category’s total, split by Decision.')
    expect(view.glossary.map((entry) => entry.term)).toEqual(['bar chart', 'stacked bars', 'percent within a category'])
  })

  it('reads stacks by their totals', () => {
    const view = resultView({ ...admissions, percent: 'none', percents: null }, US, 'en')
    expect(view.explain[1]).toBe('The tallest stack is Men, at 8442; the shortest is Women, at 4321.')
    const bars = parts(view.graphs[0].drawing.shapes, 'bar').map((shape) => (shape.kind === 'rect' ? shape : null)!)
    // Each stack's height is its total: the men's is 8442 / 4321 times the women's (less the gaps).
    const height = (a: (typeof bars)[number], b: (typeof bars)[number]) => a.y + a.h - b.y + 2
    expect(height(bars[0], bars[1]) / height(bars[2], bars[3])).toBeCloseTo(8442 / 4321, 6)
  })

  it('draws no chart when a second category has more values than there are colors', () => {
    const inner = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H']
    const result: BarChartResult = { ...admissions, layout: 'cluster', percent: 'none', inner, values: [inner.map(() => 1), inner.map(() => 2)], percents: null }
    const view = resultView(result, US, 'en')
    expect(view.graphs).toHaveLength(0)
    expect(view.tables[0].table.rows).toHaveLength(16)
    expect(view.explain.at(-1)).toMatch(/Decision has 8 values/)
  })

  it('says so when there is nothing to draw', () => {
    const view = resultView({ ...counts, outer: [], values: [], missing: 4 }, US, 'en')
    expect(view.graphs).toHaveLength(0)
    expect(view.explain).toEqual(['There are no bars to draw: no row has a value for every category variable.', '4 rows without a category were left out.'])
  })

  it('draws negative values below a zero line', () => {
    const result: BarChartResult = { ...base, bars: 'table', stat: null, yNames: ['Change'], categoryNames: ['Line'], outer: ['L1', 'L2'], values: [[4], [-2]] }
    const { shapes } = resultView(result, US, 'en').graphs[0].drawing
    expect(parts(shapes, 'zero')).toHaveLength(1)
    const [up, down] = parts(shapes, 'bar').map((shape) => (shape.kind === 'rect' ? shape : null)!)
    expect(up.y + up.h).toBeCloseTo(down.y, 6)
  })
})

describe('pie chart view', () => {
  // The Learn article's scrap costs: 41,400 USD, short shots 43.5%, the three smallest 10.6% as Other.
  const scrap: PieChartResult = {
    kind: 'pie-chart',
    pies: 'table',
    categoryName: 'Defect',
    byName: null,
    order: 'decreasing',
    combine: 5,
    labels: 'percent',
    decimals: 0,
    missingBy: 0,
    charts: [
      {
        variable: 'Scrap cost',
        group: null,
        total: 41400,
        missing: 0,
        categories: [
          ['Short shots', 18000],
          ['Flash', 9600],
          ['Sink marks', 6200],
          ['Contamination', 3200],
          ['Warp', 1900],
          ['Burn marks', 1500],
          ['Color streaks', 1000],
        ].map(([label, count]) => ({ label: label as string, count: count as number, percent: ((count as number) / 41400) * 100 })),
        slices: [
          { label: 'Short shots', count: 18000, percent: (18000 / 41400) * 100, combined: 0 },
          { label: 'Flash', count: 9600, percent: (9600 / 41400) * 100, combined: 0 },
          { label: 'Sink marks', count: 6200, percent: (6200 / 41400) * 100, combined: 0 },
          { label: 'Contamination', count: 3200, percent: (3200 / 41400) * 100, combined: 0 },
          { label: null, count: 4400, percent: (4400 / 41400) * 100, combined: 3 },
        ],
      },
    ],
  }
  const pie = (group: string, counts: [string, number][]) => {
    const total = counts.reduce((sum, [, count]) => sum + count, 0)
    const categories = counts.map(([label, count]) => ({ label, count, percent: (count / total) * 100 }))
    return { variable: 'Major', group, total, missing: 0, categories, slices: categories.map((c) => ({ ...c, combined: 0 })) }
  }
  // Freedman, Pisani and Purves's applicants to the six majors, by sex.
  const bySex: PieChartResult = {
    ...scrap,
    pies: 'counts',
    categoryName: null,
    byName: 'Sex',
    order: 'alphabetical',
    combine: null,
    labels: 'both',
    missingBy: 2,
    charts: [
      pie('Men', [['A', 825], ['B', 560], ['C', 325], ['D', 417], ['E', 191], ['F', 373]]),
      pie('Women', [['C', 593], ['D', 375], ['E', 393], ['F', 341], ['G', 25]]),
    ],
  }

  it('passes the project-file check when whole, and only then', () => {
    expect(isPieChartResult(scrap)).toBe(true)
    expect(isPieChartResult(bySex)).toBe(true)
    expect(isPieChartResult({ ...scrap, combine: 0 })).toBe(false)
    expect(isPieChartResult({ ...scrap, charts: [{ ...scrap.charts[0], slices: [{ label: 'A', count: -1, percent: 1, combined: 0 }] }] })).toBe(false)
  })

  it('names the largest slices and what Other combines', () => {
    const view = resultView(scrap, US, 'en')
    expect(view.tables[0].table.head).toEqual(['Defect', 'Scrap cost', 'Percent'])
    expect(view.tables[0].table.rows[0]).toEqual(['Short shots', '18000', '43.5%'])
    expect(view.tables[0].table.rows).toHaveLength(7)
    expect(view.explain).toEqual([
      'Short shots is the largest slice, 43.5% of the total of 41400. Together, Short shots and Flash make up 66.7%. Other combines Warp, Burn marks and Color streaks: 10.6% together.',
    ])
    const { shapes, label } = view.graphs[0].drawing
    expect(view.graphs[0].title).toBe('Pie chart of Scrap cost')
    expect(texts(shapes, 'subtitle')).toEqual(['Total 41400'])
    // Categories in the fixed color order; Other in neutral grey.
    expect(fills(shapes, 'slice')).toEqual([...CATEGORY_FILLS.slice(0, 4), 'muted'])
    expect(texts(shapes, 'slice-label')).toContain('Short shots 43.5%')
    expect(texts(shapes, 'slice-label')).toContain('Other (3 categories) 10.6%')
    expect(parts(shapes, 'leader')).toHaveLength(5)
    expect(label).toBe('Pie chart of Scrap cost. Short shots 43.5%; Flash 23.2%; Sink marks 15.0%; Contamination 7.7%; Other 10.6%.')
    expect(view.graphs[0].key).toBe('The grey slice, Other, combines the smallest categories.')
    expect(view.glossary.map((entry) => entry.term)).toEqual(['pie chart', 'Other'])
  })

  it('draws slices from 12 o’clock clockwise, each angle in proportion to its share', () => {
    const { shapes } = resultView(scrap, US, 'en').graphs[0].drawing
    const polygons = parts(shapes, 'slice').map((shape) => (shape.kind === 'polygon' ? shape.points : []))
    const [cx, cy] = polygons[0][0]
    const angle = ([x, y]: [number, number]) => (Math.atan2(x - cx, cy - y) + 2 * Math.PI) % (2 * Math.PI)
    // The first slice starts straight up and ends at 43.5% of the turn.
    expect(angle(polygons[0][1])).toBeCloseTo(0, 6)
    expect(angle(polygons[0].at(-1)!) / (2 * Math.PI)).toBeCloseTo(18000 / 41400, 6)
    // The last ends where the first began.
    expect(angle(polygons[4].at(-1)!) / (2 * Math.PI) % 1).toBeCloseTo(0, 6)
    // Labels never overlap: on each side they are a line apart.
    const labels = parts(shapes, 'slice-label').map((shape) => (shape.kind === 'text' ? shape : null)!)
    for (const anchor of ['start', 'end']) {
      const ys = labels.filter((l) => l.anchor === anchor).map((l) => l.y).sort((a, b) => a - b)
      for (let i = 1; i < ys.length; i++) expect(ys[i] - ys[i - 1]).toBeGreaterThanOrEqual(12 * 1.25 - 1e-9)
    }
  })

  it('gives a category the same color in every pie, and labels counts and percents', () => {
    const view = resultView(bySex, US, 'en')
    expect(view.graphs.map((g) => g.title)).toEqual(['Pie chart of Major, Sex = Men', 'Pie chart of Major, Sex = Women'])
    expect(view.tables.map((t) => t.caption)).toEqual(['Pie chart of Major, Sex = Men', 'Pie chart of Major, Sex = Women'])
    const [men, women] = view.graphs.map((g) => g.drawing.shapes)
    expect(fills(men, 'slice')).toEqual(CATEGORY_FILLS.slice(0, 6))
    // C to F keep the colors they have among the men; G, new, takes the next one.
    expect(fills(women, 'slice')).toEqual([...CATEGORY_FILLS.slice(2, 6), CATEGORY_FILLS[6]])
    expect(texts(men, 'slice-label')).toContain('A 825 (30.7%)')
    expect(view.explain[0]).toBe('Major, Sex = Men: A is the largest slice, 30.7% of the total of 2691. Together, A and B make up 51.5%.')
    expect(view.explain[1]).toMatch(/^Major, Sex = Women: C is the largest slice, 34\.3% of the total of 1727\./)
    expect(view.explain.slice(2)).toEqual(['2 rows without a value of Sex were left out.', expect.stringMatching(/compare/i)])
  })

  it('says when one category is more than half, in Spanish with a decimal comma', () => {
    const result: PieChartResult = { ...bySex, byName: null, missingBy: 0, charts: [{ ...pie('A', [['Sí', 3], ['No', 1]]), group: null, variable: 'Respuesta' }] }
    const view = resultView(result, MX, 'es')
    expect(view.explain[0]).toBe('Sí por sí sola es más de la mitad del total de 4: 75,0%.')
    expect(texts(view.graphs[0].drawing.shapes, 'slice-label')).toContain('Sí 3 (75,0%)')
  })

  it('draws one category as a whole circle, and nothing for an empty pie', () => {
    const one: PieChartResult = { ...bySex, byName: null, missingBy: 0, charts: [{ ...pie('A', [['Pass', 12]]), group: null }] }
    const { shapes } = resultView(one, US, 'en').graphs[0].drawing
    expect(parts(shapes, 'slice').map((shape) => shape.kind)).toEqual(['circle'])
    const empty: PieChartResult = { ...one, charts: [{ ...one.charts[0], total: 0, categories: [], slices: [], missing: 3 }] }
    const view = resultView(empty, US, 'en')
    expect(view.graphs).toHaveLength(0)
    expect(view.explain).toEqual(['There is nothing to draw: no row has a category and a value above zero. 3 rows without a category were left out.'])
  })
})
