import { describe, expect, it } from 'vitest'
import { capabilityHistogram, capabilityPlot, lastSubgroupsPlot } from '../charts/capability'
import { drawingToSvg, PRINT_PALETTE, type Shape } from '../charts/shapes'
import { DEFAULT_REGIONAL } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { capabilityScript, isCapabilityResult, readCapability, type CapabilityResult, type CapabilitySettings } from './capability'
import { capabilityView } from './capabilityView'
import { isAnalysisResult } from './types'
import { resultView } from './view'

const regional = DEFAULT_REGIONAL
const pins = [8.011, 8.007, 8.012, 7.995, 8.017, 8.01, 8.016, 8.01, 8.009, 8.014, 8.016, 8.009, 8.01, 8.015, 8.005, 7.996, 8.008, 8.001, 7.993, 8.0, 8.003, 7.998, 7.996, 8.006, 8.012, 8.004, 8.001, 8.008, 8.01, 8.003]
const sheet: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [...pins, null] },
    { name: 'Shift', type: 'text', values: pins.map((_, i) => `S${Math.floor(i / 5) + 1}`) },
  ],
}

const settings = (patch: Partial<CapabilitySettings> = {}): CapabilitySettings => ({
  analysis: 'normal',
  layout: 'column',
  columns: [0],
  subgroup: { kind: 'number', value: 5 },
  lsl: 7.97,
  usl: 8.03,
  target: 8,
  subgroupMethod: 'pooled',
  individualMethod: 'average-mr',
  unbiased: true,
  historical: { mean: null, sigma: null },
  tolerance: 6,
  confidence: { level: 0.95, sides: 'two' },
  zValues: true,
  tests: [1],
  ...patch,
})

/** The valve pins as the engine returns them (scripts/references/capability.py, case valve-pins). */
const raw = {
  N: 30,
  'N*': 1,
  subgroups: 6,
  individuals: false,
  mean: 8.0065,
  sigma: { within: 0.005618481126789613, overall: 0.0067197598479255 },
  dof: { within: 24, overall: 29 },
  indices: { Cp: 1.7798404540897537, CPL: 2.16547255247584, CPU: 1.394208355703667, Cpk: 1.394208355703667, Pp: 1.488148419930081, PPL: 1.8105805775815762, PPU: 1.165716262278586, Ppk: 1.165716262278586, Cpm: 1.0789552140380343 },
  intervals: { Cp: [1.2794, 2.2794], Cpk: [0.98215, 1.80627], Pp: [1.10699, 1.86858], Ppk: [0.84287, 1.48856], Cpm: [0.84073, 1.3167] },
  z: { within: { bench: 4.1826, lsl: 6.4964, usl: 4.1826 }, overall: { bench: 3.4971, lsl: 5.4317, usl: 3.4971 } },
  ppm: { observed: { below: 0, above: 0, total: 0 }, within: { below: 0.0000411, above: 14.408, total: 14.408 }, overall: { below: 0.0279, above: 235.13, total: 235.158 } },
  bins: { edges: [7.99, 7.995, 8, 8.005, 8.01, 8.015, 8.02], counts: [2, 4, 4, 7, 8, 5] },
}

function valvePins(patch: Partial<CapabilitySettings> = {}): CapabilityResult {
  const { meta } = capabilityScript(sheet, settings(patch), regional)
  const result = readCapability(raw, meta)
  expect(result).not.toBeNull()
  return result!
}

const parts = (shapes: readonly Shape[], part: string) => shapes.filter((shape) => 'part' in shape && shape.part === part)

describe('capability scripts', () => {
  it('write the data in subgroups, the specification and the options into the Python', () => {
    const { script, meta } = capabilityScript(sheet, settings(), regional)
    expect(script.packages).toEqual(['numpy', 'scipy'])
    expect(script.code).toContain('# Capability analysis (normal), as computed by StatLab')
    expect(script.code).toContain('    [8.011, 8.007, 8.012, 7.995, 8.017],')
    expect(script.code).toContain('    [nan],')
    expect(script.code).toContain('lsl, usl, target = 7.97, 8.03, 8')
    expect(script.code).toContain('confidence, sides = 0.95, "two"')
    expect(script.code).toContain('within_method = "pooled"')
    expect(meta).toMatchObject({ name: 'Diameter', decimals: 3, chart: 'xbar-r', method: 'pooled', labels: null })
    // A normal analysis runs no tests and draws no control charts.
    expect(meta.settings.tests).toEqual([])
    expect(script.code).not.toContain('def chart_of')
  })

  it('choose the summary charts by subgroup size: I-MR for single values, Xbar-S above 8', () => {
    const single = capabilityScript(sheet, settings({ analysis: 'summary', subgroup: { kind: 'number', value: 1 }, individualMethod: 'mssd', confidence: null }), regional)
    expect(single.meta).toMatchObject({ chart: 'i-mr', method: 'mssd' })
    expect(single.script.packages).toEqual(['numpy'])
    expect(single.script.code).toContain('tests = {1: 3}')
    expect(capabilityScript(sheet, settings({ analysis: 'summary', subgroup: { kind: 'number', value: 10 } }), regional).meta.chart).toBe('xbar-s')
    const ids = capabilityScript(sheet, settings({ analysis: 'summary', subgroup: { kind: 'column', column: 1 } }), regional).meta
    expect(ids.labels?.slice(0, 2)).toEqual(['S1', 'S2'])
  })
})

describe('capability results', () => {
  it('keep the settings beside the numbers and pass the project-file check', () => {
    const result = valvePins()
    expect(result).toMatchObject({ kind: 'capability', analysis: 'normal', name: 'Diameter', lsl: 7.97, usl: 8.03, target: 8, method: 'pooled', n: 30, missing: 1, summary: null })
    const copy = JSON.parse(JSON.stringify(result)) as unknown
    expect(isCapabilityResult(copy)).toBe(true)
    expect(isAnalysisResult(copy)).toBe(true)
  })

  it('refuse a result that is not whole', () => {
    const result = valvePins()
    expect(isCapabilityResult({ ...result, lsl: null, usl: null })).toBe(false)
    expect(isCapabilityResult({ ...result, method: 'guess' })).toBe(false)
    expect(isCapabilityResult({ ...result, indices: { ...result.indices, Cpk: '1.4' } })).toBe(false)
    expect(isCapabilityResult({ ...result, confidence: { level: 95, sides: 'two' } })).toBe(false)
    expect(isCapabilityResult({ ...result, bins: { edges: [1, 2], counts: [1, 2] } })).toBe(false)
    expect(isCapabilityResult({ ...result, analysis: 'summary' })).toBe(false)
    const { meta } = capabilityScript(sheet, settings(), regional)
    expect(readCapability({ ...raw, indices: { Cp: 1 } }, meta)).toBeNull()
    expect(readCapability({ ...raw, ppm: { ...raw.ppm, within: null } }, meta)).toBeNull()
  })
})

describe('capability view', () => {
  it('shows the process data, both sets of indices with their intervals, PPM and Z', () => {
    const view = resultView(valvePins(), regional, 'en')
    expect(view.tables.map((table) => table.caption)).toEqual([
      'Process data',
      'Potential (within) capability',
      'Overall capability',
      'Performance (parts per million)',
      'Benchmark Z (sigma level)',
    ])
    const [data, within, overall, ppm, z] = view.tables.map((table) => table.table)
    expect(data.rows).toContainEqual(['LSL', '7.97'])
    expect(data.rows).toContainEqual(['Sample mean', '8.00650'])
    expect(data.rows).toContainEqual(['N*', '1'])
    expect(data.rows).toContainEqual(['Subgroups', '6'])
    expect(data.rows).toContainEqual(['StDev (within)', '0.00562'])
    expect(within.head).toEqual(['Index', 'Value', '95% CI lower', '95% CI upper'])
    expect(within.rows).toEqual([
      ['Cp', '1.78', '1.28', '2.28'],
      ['CPL', '2.17', '*', '*'],
      ['CPU', '1.39', '*', '*'],
      ['Cpk', '1.39', '0.98', '1.81'],
    ])
    expect(overall.rows.map((row) => row[0])).toEqual(['Pp', 'PPL', 'PPU', 'Ppk', 'Cpm'])
    expect(overall.rows[3]).toEqual(['Ppk', '1.17', '0.84', '1.49'])
    // Full precision for files.
    expect(within.sheet.columns[1].values[0]).toBe(raw.indices.Cp)
    expect(ppm.head).toEqual(['Item', 'Observed', 'Expected overall', 'Expected within'])
    expect(ppm.rows[2]).toEqual(['PPM total', '0.00', '235.16', '14.41'])
    expect(z.rows[0]).toEqual(['Z.Bench', '3.50', '4.18'])
  })

  it('reads the indices in words: the nearer limit, centering, short against long term, PPM', () => {
    const text = capabilityView(valvePins(), regional, 'en').explain.join('\n')
    expect(text).toContain('Cpk is 1.39: the nearer limit (USL) is 4.18 standard deviations within subgroups from the mean. Ppk, the same with the overall standard deviation, is 1.17.')
    expect(text).toContain('Cp is 1.78, higher than Cpk: the spread would fit better if the process were centered. The mean is 0.00650 from the middle of the tolerance, toward the upper limit')
    expect(text).toContain('Ppk (1.17) is clearly below Cpk (1.39)')
    expect(text).toContain('Ppk is below 1.33')
    expect(text).toContain('With 95% confidence, the process’s Ppk is between 0.84 and 1.49')
    expect(text).toContain('about 235 parts per million would fall outside the specification with the overall standard deviation, and 14.41 with')
    expect(text).toContain('None of the 30 values is outside the specification')
    expect(text).toContain('comes from the pooled standard deviation divided by c4')
    expect(text).toContain('1 empty cell was left out.')
  })

  it('marks historical values, and leaves out what was not asked for', () => {
    const view = capabilityView(valvePins({ historical: { mean: 8, sigma: 0.005 }, confidence: null, zValues: false, target: null, tolerance: 8 }), regional, 'en')
    expect(view.tables.map((table) => table.caption)).toHaveLength(4)
    const data = view.tables[0].table
    expect(data.rows).toContainEqual(['Historical mean', '8.00000'])
    expect(data.rows.find((row) => row[0] === 'StDev (within)')?.[1]).toBe('0.00562 (historical)')
    expect(view.tables[1].table.head).toEqual(['Index', 'Value'])
    expect(view.tables[2].table.rows.map((row) => row[0])).not.toContain('Cpm')
    const text = view.explain.join(' ')
    expect(text).toContain('Where you gave a historical mean or standard deviation')
    expect(text).toContain('a process spread of 8 standard deviations')
    expect(text).not.toContain('comes from')
    expect(view.glossary.map((entry) => entry.term)).not.toContain('Cpm')
  })

  it('writes lower bounds when asked for one-sided intervals', () => {
    const view = capabilityView(valvePins({ confidence: { level: 0.9, sides: 'lower' } }), regional, 'en')
    expect(view.tables[1].table.head).toEqual(['Index', 'Value', '90% lower bound'])
    expect(view.explain.join(' ')).toContain('With 90% confidence, the process’s Ppk is at least 0.84.')
  })

  it('draws the capability histogram with both curves and the specification', () => {
    const view = capabilityView(valvePins(), regional, 'en')
    expect(view.graphs).toHaveLength(1)
    const { drawing } = view.graphs[0]
    expect(drawing.label).toContain('Capability histogram of Diameter: 30 values; specification 7.97 to 8.03')
    expect(parts(drawing.shapes, 'bar')).toHaveLength(6)
    expect(parts(drawing.shapes, 'within')).toHaveLength(1)
    expect(parts(drawing.shapes, 'overall')).toHaveLength(1)
    expect(parts(drawing.shapes, 'spec-label').map((shape) => (shape.kind === 'text' ? shape.text : ''))).toEqual(['LSL', 'Target', 'USL'])
    expect(drawingToSvg(drawing, PRINT_PALETTE)).toContain('<svg')
  })

  it('speaks Spanish', () => {
    const view = capabilityView(valvePins(), { decimal: ',', dateOrder: 'dmy' }, 'es')
    expect(view.tables[0].caption).toBe('Datos del proceso')
    expect(view.tables[0].table.rows).toContainEqual(['LIE', '7,97'])
    expect(view.tables[1].table.rows[0]).toEqual(['Cp', '1,78', '1,28', '2,28'])
    expect(view.explain[0]).toContain('Cpk es 1,39: el límite más cercano (LSE)')
    expect(view.graphs[0].title).toBe('Histograma de capacidad de Diameter')
  })

  it('says why there are no indices for too little data or data without spread', () => {
    const few = valvePins()
    expect(capabilityView({ ...few, n: 1, sigma: { within: null, overall: null } }, regional, 'en').explain).toEqual([
      'Diameter has too few values to estimate the process spread: a capability analysis needs at least 2.',
    ])
    expect(capabilityView({ ...few, sigma: { within: 0, overall: 0 } }, regional, 'en').explain[0]).toContain('do not vary')
  })
})

describe('capability graphs', () => {
  it('run a one-sided specification to the edge of the capability plot', () => {
    const drawing = capabilityPlot({
      title: 'Capability plot',
      label: '',
      mean: 10,
      within: 0.1,
      overall: 0.2,
      half: 3,
      lsl: null,
      usl: 11,
      target: null,
      names: { within: 'Within', overall: 'Overall', specs: 'Specs' },
      tip: { within: 'w', overall: 'o', specs: 's' },
      decimal: '.',
    })
    const lines = parts(drawing.shapes, 'interval').filter((shape) => shape.kind === 'line')
    expect(lines).toHaveLength(3)
    const [within, overall, specs] = lines as Extract<Shape, { kind: 'line' }>[]
    // Overall (±0.6) is wider than within (±0.3), both centered on the mean.
    expect(overall.x2 - overall.x1).toBeCloseTo(2 * (within.x2 - within.x1), 6)
    expect(specs.x1).toBeLessThan(overall.x1)
  })

  it('leave out a curve without a spread, and the legend with no curve', () => {
    const drawing = capabilityHistogram({
      title: 'T',
      yTitle: 'Frequency',
      label: '',
      bins: { edges: [1, 2, 3], counts: [2, 1] },
      n: 3,
      mean: 1.5,
      within: null,
      overall: 0,
      lsl: 0,
      usl: null,
      target: null,
      names: { lsl: 'LSL', usl: 'USL', target: 'Target', within: 'Within', overall: 'Overall' },
      tip: () => '',
      decimal: '.',
    })
    expect(parts(drawing.shapes, 'within')).toHaveLength(0)
    expect(parts(drawing.shapes, 'overall')).toHaveLength(0)
    expect(parts(drawing.shapes, 'legend')).toHaveLength(0)
    expect(parts(drawing.shapes, 'spec-label')).toHaveLength(1)
  })

  it('join the latest single values by a line, broken where one is missing', () => {
    const drawing = lastSubgroupsPlot({
      title: 'Last 5 observations',
      xTitle: 'Observation',
      yTitle: 'Values',
      label: '',
      first: 6,
      subgroups: [[1], [2], [], [3], [4]],
      individuals: true,
      center: 2.5,
      tip: (i, value) => `${i}: ${value}`,
      decimal: '.',
    })
    expect(parts(drawing.shapes, 'series')).toHaveLength(2)
    const points = parts(drawing.shapes, 'point')
    expect(points).toHaveLength(4)
    expect(points[0].kind === 'circle' && points[0].tip).toBe('6: 1')
    expect(parts(drawing.shapes, 'center')).toHaveLength(1)
  })
})
