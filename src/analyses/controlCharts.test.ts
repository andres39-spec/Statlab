import { describe, expect, it } from 'vitest'
import { controlChartPanels } from '../charts/controlChart'
import { drawingToSvg, PRINT_PALETTE } from '../charts/shapes'
import { DEFAULT_REGIONAL } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { controlChartView } from './controlChartView'
import {
  controlChartScript,
  defaultSigma,
  isControlChartResult,
  parseKnown,
  readControlChart,
  stageCount,
  testsFor,
  type ControlChartResult,
  type ControlChartSettings,
} from './controlCharts'
import { resultView } from './view'

const regional = DEFAULT_REGIONAL
const sheet: Worksheet = {
  columns: [
    { name: 'Width', type: 'numeric', values: [10.1, 10.3, 9.9, 10.0, 10.2, 10.4, 9.8, 10.1] },
    { name: 'Phase', type: 'text', values: ['A', 'A', 'A', 'A', 'B', 'B', 'B', 'B'] },
    { name: 'Size', type: 'numeric', values: [50, 50, 60, 60, 50, 50, 60, 60] },
  ],
}
const settings = (patch: Partial<ControlChartSettings>): ControlChartSettings => ({
  kind: 'i-mr',
  columns: [0],
  layout: 'column',
  subgroup: { kind: 'number', value: 2 },
  stage: -1,
  tests: [1, 2],
  sigma: 'rbar',
  historical: { mean: [], sigma: [] },
  ...patch,
})

describe('control chart scripts', () => {
  it('write the data, the tests and the options into the Python', () => {
    const { script, meta } = controlChartScript(sheet, settings({ kind: 'xbar-r', stage: 1, historical: { mean: [10, null], sigma: [] } }), regional)
    expect(script.packages).toEqual(['numpy'])
    expect(script.code).toContain('# Xbar-R chart, as computed by StatLab')
    expect(script.code).toContain('"subgroups": [\n            [10.1, 10.3],')
    expect(script.code).toContain('"stages": [0, 2],')
    expect(script.code).toContain('tests = {1: 3, 2: 9}')
    expect(script.code).toContain('sigma_method = "rbar"')
    expect(script.code).toContain('historical = {"mean": [10, None], "sigma": [None]}')
    expect(script.code).toContain('def range_constants(n')
    expect(meta.charts[0]).toMatchObject({ name: 'Width', points: 4, stages: [{ start: 0, name: 'A' }, { start: 2, name: 'B' }] })
  })

  it('leave out what a chart does not need', () => {
    const c = controlChartScript(sheet, settings({ kind: 'c' }), regional).script.code
    expect(c).not.toContain('range_constants')
    expect(c).not.toContain('"sizes": [')
    expect(c).not.toContain('sigma_method')
    expect(c).toContain('historical = {"mean": [None]}')
    const p = controlChartScript(sheet, settings({ kind: 'p', subgroup: { kind: 'column', column: 2 } }), regional).script.code
    expect(p).toContain('"sizes": [\n        50, 50, 60, 60, 50, 50, 60, 60,\n        ],')
    expect(p).toContain('upper=upper')
  })

  it('use the usual estimate of σ for each chart and run tests 5 to 8 only on Xbar and I charts', () => {
    expect(['xbar-r', 'r', 'xbar-s', 's', 'xbar'].map((kind) => defaultSigma(kind as ControlChartSettings['kind']))).toEqual(['rbar', 'rbar', 'sbar', 'sbar', 'pooled'])
    expect(testsFor('xbar')).toHaveLength(8)
    expect(testsFor('i')).toHaveLength(8)
    expect(testsFor('mr')).toEqual([1, 2, 3, 4])
    expect(testsFor('p')).toEqual([1, 2, 3, 4])
  })
})

describe('known values and stages', () => {
  it('read numbers separated by spaces, with * for a stage to estimate', () => {
    expect(parseKnown('', '.')).toEqual([])
    expect(parseKnown(' 1.5  *  2 ', '.')).toEqual([1.5, null, 2])
    expect(parseKnown('1.5, 2', '.')).toEqual([1.5, 2])
    expect(parseKnown('1,5 2', ',')).toEqual([1.5, 2])
    expect(parseKnown('1,5; 2', ',')).toEqual([1.5, 2])
    expect(parseKnown('one', '.')).toBeNull()
  })

  it('count the stages of the first chart', () => {
    expect(stageCount(sheet, settings({ stage: 1 }), regional)).toBe(2)
    expect(stageCount(sheet, settings({ kind: 'xbar-r', stage: 1, subgroup: { kind: 'number', value: 3 } }), regional)).toBe(2)
    expect(stageCount(sheet, settings({}), regional)).toBe(1)
  })
})

/** An I-MR result as the script returns it: 8 points, point 4 above the I chart's limit. */
const python = {
  Width: {
    N: 8,
    'N*': 0,
    sizes: null,
    stages: [{ start: 0, mean: 10, sigma: 0.1 }],
    panels: {
      i: { values: [10, 10.1, 9.9, 10.5, 10, 10.1, 9.9, 10], center: Array(8).fill(10), ucl: Array(8).fill(10.3), lcl: Array(8).fill(9.7), tests: { 1: [3], 2: [] } },
      mr: { values: [null, 0.1, 0.2, 0.6, 0.5, 0.1, 0.2, 0.1], center: [null, ...Array(7).fill(0.1128)], ucl: [null, ...Array(7).fill(0.3686)], lcl: [null, ...Array(7).fill(0)], tests: { 1: [3, 4], 2: [] } },
    },
  },
}

function result(): ControlChartResult {
  const { meta } = controlChartScript(sheet, settings({}), regional)
  return readControlChart(python, meta)!
}

describe('reading control chart results', () => {
  it('keeps what the script returns, with each chosen test the chart runs', () => {
    const read = result()
    expect(read.kind).toBe('control-chart')
    expect(read.rows[0].panels.map((panel) => panel.statistic)).toEqual(['i', 'mr'])
    expect(read.rows[0].panels[1].tests).toEqual([
      { test: 1, points: [3, 4] },
      { test: 2, points: [] },
    ])
    expect(isControlChartResult(JSON.parse(JSON.stringify(read)))).toBe(true)
  })

  it('refuses results that do not fit the data', () => {
    const { meta } = controlChartScript(sheet, settings({}), regional)
    const short = structuredClone(python)
    short.Width.panels.i.values.pop()
    expect(readControlChart(short, meta)).toBeNull()
    const outside = structuredClone(python)
    outside.Width.panels.i.tests[1] = [8]
    expect(readControlChart(outside, meta)).toBeNull()
    const tampered = { ...result(), chart: 'zone' }
    expect(isControlChartResult(tampered)).toBe(false)
    const badStage = structuredClone(result())
    badStage.rows[0].stages[0].start = 99
    expect(isControlChartResult(badStage)).toBe(false)
  })
})

describe('control chart view', () => {
  it('shows the estimates, the limits and the failing points, and says which points fail', () => {
    const view = resultView(result(), regional, 'en')
    expect(view.tables.map((table) => table.caption)).toEqual(['Estimates', 'Control limits', 'Tests for special causes'])
    expect(view.tables[0].table.rows).toEqual([['Width', 'All', '8', '10.000', '0.100']])
    expect(view.tables[1].table.rows[0]).toEqual(['Width', 'I chart', 'All', '9.700', '10.000', '10.300'])
    expect(view.tables[2].table.rows[0]).toEqual(['Width', 'I chart', 'Test 1', '1 point more than 3 standard deviations from the center line', '4'])
    expect(view.tables[2].table.rows[1][4]).toBe('none')
    expect(view.explain[0]).toBe(
      'On the I chart of Width, 1 point fails a test for special causes: observation 4 (test 1). It is a sign that something was different at that time; find out what.',
    )
    expect(view.explain[1]).toContain('On the MR chart of Width, 2 points fail tests for special causes: observation 4 (test 1), observation 5 (test 1).')
    expect(view.explain.at(-1)).toContain('not from the specification')
    expect(view.glossary.map((entry) => entry.term)).toContain('Moving range')
  })

  it('draws both panels with labelled limits and the failing points in red', () => {
    const view = controlChartView(result(), regional, 'en')
    const [graph] = view.graphs
    expect(graph.title).toBe('I-MR chart of Width')
    expect(graph.parts).toHaveLength(2)
    const svg = drawingToSvg(graph.drawing, PRINT_PALETTE)
    expect(svg).toContain('>UCL=10.300<')
    expect(svg).toContain('>LCL=9.700<')
    expect(svg).toContain('>CL=10.000<')
    expect(svg.match(/data-part="alarm"/g)).toHaveLength(3)
    expect(svg).toContain('Observation 4 (row 4): 10.500. Fails test 1')
  })

  it('speaks Spanish, with its names for the limits', () => {
    const view = controlChartView(result(), { decimal: ',', dateOrder: 'dmy' }, 'es')
    const svg = drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE)
    expect(svg).toContain('>LCS=10,300<')
    expect(svg).toContain('>LCI=9,700<')
    expect(view.tables[1].table.head).toEqual(['Variable', 'Gráfica', 'Etapa', 'LCI', 'Línea central', 'LCS'])
    expect(view.explain[0]).toContain('En la gráfica I de Width, 1 punto falla una prueba de causas especiales: observación 4 (la prueba 1).')
  })

  it('says the process looks stable when nothing fails', () => {
    const calm = structuredClone(python)
    calm.Width.panels.i.tests[1] = []
    calm.Width.panels.mr.tests[1] = []
    const { meta } = controlChartScript(sheet, settings({}), regional)
    const view = controlChartView(readControlChart(calm, meta)!, regional, 'en')
    expect(view.explain[0]).toBe(
      'No point of the I chart of Width fails tests 1 and 2: over these 8 points the variation looks like common causes only, which is what "in statistical control" means.',
    )
  })
})

describe('control chart drawing', () => {
  it('steps the limits where they change, and separates the stages', () => {
    const [drawing] = controlChartPanels({
      title: 'P chart',
      label: 'P chart',
      xTitle: 'Sample',
      panels: [
        {
          yTitle: 'Proportion',
          values: [0.1, 0.2, 0.15, 0.3],
          center: [0.2, 0.2, 0.25, 0.25],
          ucl: [0.4, 0.45, 0.5, 0.5],
          lcl: [0, 0, 0.01, 0.01],
          failures: [[], [], [], []],
          labels: { ucl: 'UCL=0.5', center: 'CL=0.25', lcl: 'LCL=0.01' },
          tip: () => '',
        },
      ],
      stages: [
        { start: 0, name: 'Before' },
        { start: 2, name: 'After' },
      ],
      xLabels: null,
      decimal: '.',
    })
    const ucl = drawing.shapes.filter((shape) => shape.part === 'ucl')
    // One path per stage; the first steps once (0.4 to 0.45), the second is flat.
    expect(ucl).toHaveLength(2)
    expect(ucl[0].kind === 'path' && ucl[0].points).toHaveLength(4)
    expect(ucl[1].kind === 'path' && ucl[1].points).toHaveLength(2)
    expect(drawing.shapes.filter((shape) => shape.part === 'stage')).toHaveLength(1)
    expect(drawing.shapes.filter((shape) => shape.part === 'stage-name').map((shape) => shape.kind === 'text' && shape.text)).toEqual(['Before', 'After'])
  })

  it('lines up stacked panels on one time axis, naming the stages once', () => {
    const panel = (values: number[], label: string) => ({
      yTitle: 'Value',
      values,
      center: values.map(() => values[0]),
      ucl: values.map(() => Math.max(...values)),
      lcl: values.map(() => Math.min(...values)),
      failures: values.map(() => []),
      labels: { ucl: label, center: null, lcl: null },
      tip: () => '',
    })
    const drawings = controlChartPanels({
      title: 'Xbar-R chart',
      label: 'Xbar-R chart',
      xTitle: 'Sample',
      // Long tick labels on top, short ones below; a long limit label below, a short one on top.
      panels: [panel([20.0312, 20.0456, 20.0123], 'UCL=20.05'), panel([0.1, 0.2, 0.3], 'UCL=0.300000000')],
      stages: [
        { start: 0, name: 'Before' },
        { start: 2, name: 'After' },
      ],
      xLabels: null,
      decimal: '.',
    })
    const edges = drawings.map((drawing) => {
      const [y, x] = drawing.shapes.filter((shape) => shape.part === 'axis')
      return [y.kind === 'line' && y.x1, x.kind === 'line' && x.x2]
    })
    expect(edges[1]).toEqual(edges[0])
    const separators = drawings.map((drawing) => drawing.shapes.find((shape) => shape.part === 'stage'))
    expect(separators[0]?.kind === 'line' && separators[0].x1).toBe(separators[1]?.kind === 'line' && separators[1].x1)
    expect(drawings.map((drawing) => drawing.shapes.filter((shape) => shape.part === 'stage-name').length)).toEqual([2, 0])
  })
})
