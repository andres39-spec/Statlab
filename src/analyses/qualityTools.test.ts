// The quality tools' scripts, result checks, views and drawings, without Python (the numbers are
// checked against references in qualityTools.python.test.ts).
import { describe, expect, it } from 'vitest'
import { textWidth } from '../charts/axes'
import { fishboneDrawing } from '../charts/fishbone'
import { paretoDrawing } from '../charts/pareto'
import { drawingToSvg, PRINT_PALETTE } from '../charts/shapes'
import type { Worksheet } from '../data/worksheet'
import { causeEffectScript } from './causeEffect'
import { chunkyScript } from './chunky'
import { paretoScript } from './pareto'
import { isCauseEffectResult, isChunkyResult, isParetoResult, isRunChartResult, type CauseEffectResult, type ChunkyResult, type ParetoResult, type RunChartResult } from './qualityResult'
import { runChartScript } from './runChart'
import { isAnalysisResult } from './types'
import { resultView } from './view'

const US = { decimal: '.', dateOrder: 'mdy' } as const
const MX = { decimal: ',', dateOrder: 'dmy' } as const

const runResult: RunChartResult = {
  kind: 'run-chart',
  plot: 'mean',
  rows: [
    {
      name: 'Cycle time',
      decimals: 1,
      n: 8,
      missing: 1,
      grouped: false,
      labels: null,
      rows: Array.from({ length: 9 }, (_, i): [number, number] => [i + 1, i + 1]),
      points: [14.2, 13.8, 14.5, null, 14.1, 15.2, 15.0, 15.3, 15.1],
      observations: null,
      median: 14.75,
      about: { runs: 2, expected: 5, above: 4, below: 4, onMedian: 0, longest: 4, first: 0, last: 4, z: -2.29, clustering: 0.011, mixtures: 0.989 },
      updown: { runs: 5, expected: 5, flat: 0, longest: 2, first: 1, last: 2, z: 0, trends: 0.5, oscillation: 0.5 },
    },
  ],
}

const paretoResult: ParetoResult = {
  kind: 'pareto',
  defects: 'Defect',
  frequencies: null,
  by: null,
  combine: 95,
  decimals: 0,
  missingBy: 0,
  groups: [
    {
      name: null,
      total: 100,
      missing: 2,
      bars: [
        { label: 'Scratch', count: 50, percent: 50, cumulative: 50, combined: 0 },
        { label: 'Dent', count: 30, percent: 30, cumulative: 80, combined: 0 },
        { label: 'Burr', count: 10, percent: 10, cumulative: 90, combined: 0 },
        { label: 'Porosity', count: 6, percent: 6, cumulative: 96, combined: 0 },
        { label: null, count: 4, percent: 4, cumulative: 100, combined: 3 },
      ],
    },
  ],
}

const chunkyResult: ChunkyResult = {
  kind: 'chunky',
  rows: [
    {
      name: 'Pin',
      decimals: 2,
      n: 6,
      missing: 0,
      individual: true,
      increment: 0.01,
      given: false,
      distinct: 3,
      sigma: 0.004432,
      labels: null,
      rows: Array.from({ length: 6 }, (_, i): [number, number] => [i + 1, i + 1]),
      ranges: [null, 0.01, 0, 0, 0.01, 0],
      center: [null, 0.005, 0.005, 0.005, 0.005, 0.005],
      ucl: [null, 0.01634, 0.01634, 0.01634, 0.01634, 0.01634],
      lcl: [null, null, null, null, null, null],
      limits: [{ n: 2, ranges: 5, zeros: 3, center: 0.005, ucl: 0.01634, lcl: null, values: 2, verdict: 'severe' }],
    },
  ],
}

const causeResult: CauseEffectResult = {
  kind: 'cause-effect',
  effect: 'Shaft too large',
  branches: [
    { label: 'Personnel', causes: ['Training', 'Fatigue'] },
    { label: 'Machines', causes: ['Worn tool'] },
    { label: 'Methods', causes: [] },
  ],
}

describe('quality tool results', () => {
  it('pass the project-file check when whole, and only then', () => {
    for (const result of [runResult, paretoResult, chunkyResult, causeResult]) expect(isAnalysisResult(JSON.parse(JSON.stringify(result)))).toBe(true)
    expect(isRunChartResult({ ...runResult, rows: [{ ...runResult.rows[0], points: [1, 2] }] })).toBe(false)
    expect(isRunChartResult({ ...runResult, rows: [{ ...runResult.rows[0], about: { ...runResult.rows[0].about, first: 99 } }] })).toBe(false)
    expect(isRunChartResult({ ...runResult, plot: 'mode' })).toBe(false)
    expect(isParetoResult({ ...paretoResult, combine: 120 })).toBe(false)
    expect(isParetoResult({ ...paretoResult, groups: [{ ...paretoResult.groups[0], bars: [{ label: 3, count: 1, percent: 1, cumulative: 1, combined: 0 }] }] })).toBe(false)
    expect(isChunkyResult({ ...chunkyResult, rows: [{ ...chunkyResult.rows[0], limits: [{ ...chunkyResult.rows[0].limits[0], verdict: 'fine' }] }] })).toBe(false)
    expect(isChunkyResult({ ...chunkyResult, rows: [{ ...chunkyResult.rows[0], ranges: [0.01] }] })).toBe(false)
    expect(isCauseEffectResult({ ...causeResult, branches: [{ label: 'A', causes: [1] }] })).toBe(false)
  })
})

describe('quality tool scripts', () => {
  const sheet: Worksheet = {
    columns: [
      { name: 'Diameter', type: 'numeric', values: [10.01, 10.02, null, 10.0] },
      { name: 'Defect', type: 'text', values: ['Dent', '  ', 'Burr "big"', null] },
      { name: 'Cost', type: 'numeric', values: [1.5, 2, null, 4] },
      { name: 'When', type: 'date', values: [Date.UTC(2026, 11, 3), null, null, null] },
    ],
  }

  it('write single values or subgroups, and the plotted statistic', () => {
    const single = runChartScript(sheet, { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, plot: 'median' }, US)
    expect(single.script.code).toContain('"values": [\n        10.01, 10.02, nan, 10,')
    expect(single.script.code).toContain('plot = "median"')
    expect(single.meta.charts[0]).toMatchObject({ name: 'Diameter', grouped: false, observations: null, labels: null })
    const groups = runChartScript(sheet, { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 2 }, plot: 'mean' }, US)
    expect(groups.script.code).toContain('            [10.01, 10.02],\n            [nan, 10],')
    expect(groups.meta.charts[0].observations).toEqual([
      [10.01, 10.02],
      [null, 10],
    ])
  })

  it('write categories as the worksheet shows them, blank cells as None', () => {
    const { script, meta } = paretoScript(sheet, { defects: 1, frequencies: 2, by: 3, combine: 90 }, MX)
    expect(script.code).toContain('defects = [\n    "Dent", None, "Burr \\"big\\"", None,\n]')
    expect(script.code).toContain('frequencies = [\n    1.5, 2, nan, 4,\n]')
    expect(script.code).toContain('groups = [\n    "03/12/2026", None, None, None,\n]')
    expect(script.code).toContain('combine = 90')
    expect(meta).toEqual({ defects: 'Defect', frequencies: 'Cost', by: 'When', combine: 90, decimals: 1 })
    expect(paretoScript(sheet, { defects: 1, frequencies: -1, by: -1, combine: null }, US).script.code).toContain('frequencies = None\n')
  })

  it('pass the increment only when it is a positive number', () => {
    expect(chunkyScript(sheet, { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, increment: 0.005 }, US).script.code).toContain('increment = 0.005\n')
    const found = chunkyScript(sheet, { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, increment: -1 }, US)
    expect(found.script.code).toContain('increment = None\n')
    expect(found.meta).toEqual({ given: false, checks: [{ name: 'Diameter', decimals: 2, individual: true, labels: null, rows: [[1, 1], [2, 2], [3, 3], [4, 4]] }] })
  })

  it('name a branch after its column when it has no name, and drop branches with neither', () => {
    const { script } = causeEffectScript(sheet, { effect: 'Oversize', branches: [{ label: '', column: 1 }, { label: '  ', column: -1 }, { label: 'Methods', column: -1 }], dropEmpty: true }, US)
    expect(script.code).toContain('    ("Defect", [\n        "Dent", "  ", "Burr \\"big\\"", None,\n    ]),\n    ("Methods", []),')
    expect(script.code).toContain('drop_empty = True')
    expect(script.packages).toEqual([])
  })
})

describe('run chart view', () => {
  it('reads the runs in words and shows both tests', () => {
    const view = resultView(runResult, US, 'en')
    expect(view.tables.map((table) => table.caption)).toEqual(['Runs about the median', 'Runs up or down'])
    expect(view.tables[0].table.rows[0]).toEqual(['Cycle time', '8', '14.750', '2', '5.000', '4', '0.011', '0.989'])
    expect(view.explain.join(' ')).toContain('fewer runs about the median than chance would give (2, where about 5.0 are expected; p = 0.011 for clustering)')
    expect(view.explain.join(' ')).toContain('The longest run about the median has 4 points, from observation 1 to observation 5.')
    expect(view.explain.join(' ')).toContain('no sign of trends or oscillation')
    expect(view.explain.join(' ')).toContain('With fewer than 10 points')
    expect(view.graphs[0].title).toBe('Run chart of Cycle time')
    const svg = drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE)
    expect(svg).toContain('Median=14.750')
    expect(svg.match(/data-part="point"/g)).toHaveLength(8)
  })

  it('draws each subgroup’s values behind its point, and speaks Spanish', () => {
    const grouped: RunChartResult = {
      ...runResult,
      rows: [{ ...runResult.rows[0], grouped: true, observations: runResult.rows[0].points.map((value) => (value === null ? [] : [value - 0.1, value + 0.1])) }],
    }
    const view = resultView(grouped, MX, 'es')
    expect(drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE).match(/data-part="observation"/g)).toHaveLength(16)
    expect(view.graphs[0].title).toBe('Gráfica de corridas de Cycle time')
    expect(view.explain.join(' ')).toContain('p = 0,011 para agrupamiento')
    expect(view.explain.join(' ')).toContain('Cada punto es la media de un subgrupo.')
    expect(view.explain.join(' ')).not.toMatch(/\{\w+\}/)
  })
})

describe('Pareto view', () => {
  it('names the vital few and what Other holds', () => {
    const view = resultView(paretoResult, US, 'en')
    expect(view.tables[0].table.rows.at(-1)).toEqual(['Other (3 categories)', '4', '4.0%', '100.0%'])
    const text = view.explain.join(' ')
    expect(text).toContain('7 categories, 100 in all. The largest, Scratch, accounts for 50.0% of the total.')
    expect(text).toContain('The first 2 of the 7 categories (Scratch, Dent) account for 80.0% of the total')
    expect(text).toContain('Other combines the 3 smallest categories (4.0% of the total), after the cumulative percent passed 95%.')
    expect(text).toContain('2 rows without a category')
    const svg = drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE)
    expect(svg.match(/data-part="bar"/g)).toHaveLength(4)
    expect(svg.match(/data-part="other"/g)).toHaveLength(1)
    expect(svg).toContain('>100%<')
  })

  it('says when no few categories stand out, and titles each By group', () => {
    const flat: ParetoResult = {
      ...paretoResult,
      by: 'Shift',
      groups: [{ name: 'A', total: 50, missing: 0, bars: ['P', 'Q', 'R', 'S', 'T'].map((label, k) => ({ label, count: 10, percent: 20, cumulative: 20 * (k + 1), combined: 0 })) }],
    }
    const view = resultView(flat, MX, 'es')
    expect(view.graphs[0].title).toBe('Diagrama de Pareto de Defect, Shift = A')
    expect(view.explain.join(' ')).toContain('Se necesitan 4 de las 5 categorías para llegar al 80% del total')
  })

  it('writes long category names upward', () => {
    const bars = Array.from({ length: 8 }, (_, k) => ({ label: `A rather long defect name ${k}`, count: 8 - k, cumulative: null, other: false, tip: '', cumulativeTip: '' }))
    const drawing = paretoDrawing({ title: 'T', label: 'L', yTitle: 'Count', percentTitle: 'Percent', bars, total: 0, decimal: '.' })
    const ticks = drawing.shapes.filter((shape) => shape.part === 'x-tick')
    expect(ticks).toHaveLength(8)
    expect(ticks.every((shape) => shape.kind === 'text' && shape.rotate === -90)).toBe(true)
    expect(drawing.height).toBeGreaterThan(380)
    // The names fit between the axis and the foot of the drawing.
    const axis = Math.max(...drawing.shapes.flatMap((shape) => (shape.kind === 'rect' ? [shape.y + shape.h] : [])))
    for (const tick of ticks) {
      if (tick.kind !== 'text') continue
      expect(tick.y).toBeGreaterThan(axis)
      expect(tick.y + textWidth(tick.text, tick.size ?? 12)).toBeLessThanOrEqual(drawing.height)
    }
    // No percent axis without a total.
    expect(drawing.shapes.some((shape) => shape.part === 'percent-tick')).toBe(false)
  })
})

describe('chunky-data view', () => {
  it('gives the verdict, the zero ranges and the rule, and draws the possible values', () => {
    const view = resultView(chunkyResult, US, 'en')
    const text = view.explain.join(' ')
    expect(text).toContain('Pin was recorded in steps of 0.01: 3 different values among 6.')
    expect(text).toContain('the range can take only 2 values: the data are severely chunky')
    expect(text).toContain('3 of the 5 ranges are zero.')
    expect(text).toContain('The rule (Wheeler)')
    expect(view.tables[1].table.rows[0]).toEqual(['Pin', 'moving ranges', '5', '3', '*', '0.0163', '2', 'severely chunky'])
    const svg = drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE)
    expect(svg.match(/data-part="level"/g)).toHaveLength(2)
    expect(svg).not.toContain('data-part="grid"')
    expect(view.graphs[0].title).toBe('Moving range chart of Pin with the possible ranges')
  })

  it('says when every value is equal, and speaks Spanish', () => {
    const constant: ChunkyResult = { rows: [{ ...chunkyResult.rows[0], increment: null, distinct: 1, ranges: [null, 0, 0, 0, 0, 0], limits: [{ ...chunkyResult.rows[0].limits[0], values: 1, ucl: 0, zeros: 5 }] }], kind: 'chunky' }
    expect(resultView(constant, US, 'en').explain[0]).toContain('All 6 values of Pin are equal')
    const es = resultView(chunkyResult, MX, 'es')
    expect(es.explain.join(' ')).toContain('Pin se registró en pasos de 0,01')
    expect(es.explain.join(' ')).not.toMatch(/\{\w+\}/)
  })
})

describe('cause-and-effect view', () => {
  it('counts the causes, names the empty branches and lists them all in a table', () => {
    const view = resultView(causeResult, US, 'en')
    expect(view.explain[0]).toBe('The diagram lists 3 possible causes of Shaft too large on 3 branches. The branch with the most is Personnel (2).')
    expect(view.explain[1]).toBe('No causes yet under: Methods.')
    expect(view.tables[0].table.rows).toEqual([
      ['Personnel', '2', 'Training, Fatigue'],
      ['Machines', '1', 'Worn tool'],
      ['Methods', '0', '(none yet)'],
    ])
    const svg = drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE)
    expect(svg.match(/data-part="branch"/g)).toHaveLength(3)
    expect(svg.match(/data-part="cause"/g)).toHaveLength(3)
    expect(svg).toContain('Shaft too large')
  })

  it('writes up to 12 causes on a branch and counts the rest', () => {
    const causes = Array.from({ length: 15 }, (_, k) => `Cause ${k + 1}`)
    const drawing = fishboneDrawing({ title: 'T', label: 'L', effect: '', placeholder: 'Effect', branches: [{ label: 'Methods', causes }], more: (count) => `+${count} more` })
    expect(drawing.shapes.filter((shape) => shape.part === 'cause')).toHaveLength(12)
    const more = drawing.shapes.find((shape) => shape.part === 'cause-more')
    expect(more).toMatchObject({ text: '+3 more', tip: 'Cause 13; Cause 14; Cause 15' })
    expect(drawing.shapes.find((shape) => shape.part === 'effect-text')).toMatchObject({ text: 'Effect', color: 'muted' })
  })
})
