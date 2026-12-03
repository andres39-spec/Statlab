// The command layer: every analysis keeps its settings with columns by name, and runs them again
// on the worksheet as it is now, finding its columns wherever they moved.
import { describe, expect, it } from 'vitest'
import type { Regional } from '../data/regional'
import type { Column, Worksheet } from '../data/worksheet'
import { analysisRun, COMMANDS, readSettings, rerun, type SettingsOf } from './commands'
import { BAD, column, columns, list, literal, num, nullable, obj, optionalColumn, percent, tagged } from './shape'
import { dataFingerprint, findColumn, readSource } from './source'
import { ANALYSIS_IDS, type AnalysisId } from './types'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }
const day = (d: number) => Date.UTC(2026, 0, d)

const sheet: Worksheet = {
  columns: [
    { name: 'Strength', type: 'numeric', values: [10.2, 10.8, 9.9, 11.1, 10.5, 10.0, 10.9, 11.3, 10.4, 10.6] },
    { name: 'Temp', type: 'numeric', values: [180, 182, 179, 185, 181, 178, 184, 186, 180, 183] },
    { name: 'Mold', type: 'text', values: ['A', 'B', 'A', 'B', 'A', 'B', 'A', 'B', 'A', 'B'] },
    { name: 'Size', type: 'numeric', values: [5, 5, 5, 5, 5, 5, 5, 5, 5, 5] },
    { name: 'Day', type: 'date', values: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(day) },
    { name: 'Defect', type: 'text', values: ['Scratch', 'Dent', 'Scratch', 'Crack', 'Scratch', 'Dent', 'Chip', 'Scratch', 'Dent', 'Crack'] },
    { name: 'Count', type: 'numeric', values: [1, 2, 0, 1, 3, 1, 0, 2, 1, 1] },
  ],
}

const chartSettings = (columnsUsed: number[], subgroup: SettingsOf['stat.control-charts.subgroups.xbar-r']['subgroup']) => ({
  columns: columnsUsed,
  layout: 'column' as const,
  subgroup,
  stage: -1,
  tests: [1, 2],
  sigma: 'rbar' as const,
  historical: { mean: [], sigma: [] },
})
const capabilitySettings: SettingsOf['stat.quality.capability.normal'] = {
  layout: 'column',
  columns: [0],
  subgroup: { kind: 'number', value: 2 },
  lsl: 9,
  usl: 12,
  target: null,
  subgroupMethod: 'pooled',
  individualMethod: 'average-mr',
  unbiased: true,
  historical: { mean: null, sigma: null },
  tolerance: 6,
  confidence: { level: 0.95, sides: 'two' },
  zValues: false,
  tests: [1],
}

/** Settings for every command, as its dialog could fill them in on the sheet above. */
const SAMPLES: { [I in AnalysisId]: SettingsOf[I] } = {
  'stat.basic.descriptive': { columns: [0, 1] },
  'stat.basic.graphical-summary': { columns: [0], confidence: 0.95 },
  'stat.basic.normality': { column: 0, test: 'ad' },
  'graph.histogram': { columns: [0], fit: true },
  'graph.boxplot': { columns: [0], group: 2, showMean: true },
  'graph.individual-value': { columns: [0, 1], group: -1, showMean: false },
  'graph.time-series': { columns: [0, 1], stamp: 4, overlay: false },
  'graph.probability': { columns: [0], distribution: 'weibull', level: 95 },
  'graph.distribution': { distributions: [{ id: 'normal', values: [0, 1] }], shade: { by: 'x', area: 'right', values: [1.5] } },
  'graph.dotplot': { columns: [0], group: 2 },
  'graph.interval': { columns: [0], group: 2, bars: 'ci', level: 95, pooled: true, showData: true },
  'graph.scatterplot': { ys: [0], x: 1, group: 2, line: 'linear' },
  'graph.matrix': { columns: [0, 1, 6], group: -1, layout: 'lower', line: true },
  'graph.bubble': { y: 0, x: 1, size: 6, group: 2, label: 5 },
  'graph.bar': { bars: 'function', ys: [0], stat: 'mean', categories: [2, 5], layout: 'cluster', percent: 'none', order: 'alphabetical', labels: true },
  'graph.pie': { pies: 'table', columns: [6], categories: 5, by: 2, order: 'decreasing', combine: 5, labels: 'both' },
  'stat.control-charts.subgroups.xbar-r': chartSettings([0], { kind: 'number', value: 2 }),
  'stat.control-charts.subgroups.xbar-s': chartSettings([0], { kind: 'number', value: 5 }),
  'stat.control-charts.subgroups.xbar': chartSettings([0], { kind: 'column', column: 2 }),
  'stat.control-charts.subgroups.r': chartSettings([0], { kind: 'number', value: 2 }),
  'stat.control-charts.subgroups.s': chartSettings([0], { kind: 'number', value: 2 }),
  'stat.control-charts.individuals.i-mr': { ...chartSettings([0, 1], { kind: 'number', value: 1 }), stage: 2 },
  'stat.control-charts.individuals.i': chartSettings([0], { kind: 'number', value: 1 }),
  'stat.control-charts.individuals.mr': chartSettings([0], { kind: 'number', value: 1 }),
  'stat.control-charts.attributes.p': { ...chartSettings([6], { kind: 'column', column: 3 }), historical: { mean: [0.2], sigma: [] } },
  'stat.control-charts.attributes.np': chartSettings([6], { kind: 'number', value: 5 }),
  'stat.control-charts.attributes.c': chartSettings([6], { kind: 'number', value: 1 }),
  'stat.control-charts.attributes.u': chartSettings([6], { kind: 'column', column: 3 }),
  'stat.quality.run-chart': { layout: 'column', columns: [0], subgroup: { kind: 'number', value: 1 }, plot: 'mean' },
  'stat.quality.pareto': { defects: 5, frequencies: 6, by: -1, combine: 95 },
  'stat.quality.cause-effect': { effect: 'Cracks', branches: [{ label: '', column: 5 }, { label: 'Machine', column: -1 }], dropEmpty: false },
  'stat.quality.chunky-data': { layout: 'rows', columns: [0, 1], subgroup: { kind: 'number', value: 1 }, increment: null },
  'stat.quality.capability.normal': capabilitySettings,
  'stat.quality.capability.summary': { ...capabilitySettings, confidence: null, tests: [1, 2, 5] },
}

/** The sheet with a new column in front and its columns in another order. */
const moved: Worksheet = { columns: [{ name: 'Notes', type: 'text', values: ['x'] }, ...[...sheet.columns].reverse()] }

describe('commands', () => {
  it('cover every analysis', () => {
    expect(Object.keys(COMMANDS).sort()).toEqual([...ANALYSIS_IDS].sort())
    expect(Object.keys(SAMPLES).sort()).toEqual([...ANALYSIS_IDS].sort())
  })

  for (const id of ANALYSIS_IDS) {
    it(`${id}: keeps its settings by column name and runs them again wherever the columns moved`, () => {
      const first = analysisRun(id, sheet, SAMPLES[id] as never, US)
      expect(first.fileName).toMatch(/^[a-z_]+\.py$/)
      // The settings name their columns; none is written as a position.
      const json = JSON.stringify(first.source.settings)
      for (const ref of first.source.columns) expect(json).toContain(JSON.stringify(ref))
      expect(readSource(JSON.parse(JSON.stringify(first.source)))).toEqual(first.source)
      // Unchanged data: the same script. Columns moved: still the same script, found by name.
      const same = rerun(id, first.source, sheet, US)
      expect('run' in same && same.run.script.code).toBe(first.script.code)
      const there = rerun(id, first.source, moved, US)
      expect('run' in there && there.run.script.code).toBe(first.script.code)
      expect('run' in there && there.run.source).toEqual(first.source)
    })
  }

  it('names the columns a result needs that the worksheet no longer has', () => {
    const { source } = analysisRun('graph.scatterplot', sheet, SAMPLES['graph.scatterplot'], US)
    expect(source.columns).toEqual(['Strength', 'Temp', 'Mold'])
    const renamed: Worksheet = { columns: sheet.columns.map((c) => (c.name === 'Temp' ? { ...c, name: 'Temperature' } : c.name === 'Mold' ? { ...c, name: '' } : c)) }
    expect(rerun('graph.scatterplot', source, renamed, US)).toEqual({ missing: ['Temp', 'Mold'] })
  })

  it('refuses settings that are not of the command’s shape, whatever the file says', () => {
    const { source } = analysisRun('graph.histogram', sheet, SAMPLES['graph.histogram'], US)
    const bad = (settings: unknown) => rerun('graph.histogram', { ...source, settings: settings as never }, sheet, US)
    expect(bad({ columns: ['Strength'], fit: 'yes' })).toEqual({ invalid: true })
    expect(bad({ columns: [], fit: true })).toEqual({ invalid: true })
    expect(bad({ columns: ['Strength'], fit: true, extra: 1 })).toEqual({ invalid: true })
    expect(bad({ columns: ['Strength'] })).toEqual({ invalid: true })
    expect(bad({ columns: ['Strength'], fit: true })).toHaveProperty('run')
    // A number field cannot smuggle text into the Python.
    const interval = analysisRun('graph.interval', sheet, SAMPLES['graph.interval'], US).source
    expect(rerun('graph.interval', { ...interval, settings: { ...(interval.settings as object), level: '95); import os #' } }, sheet, US)).toEqual({ invalid: true })
    // Checks beyond the shape: a normal distribution needs σ > 0.
    const plot = analysisRun('graph.distribution', sheet, SAMPLES['graph.distribution'], US).source
    expect(rerun('graph.distribution', { ...plot, settings: { distributions: [{ id: 'normal', values: [0, -1] }], shade: null } }, sheet, US)).toEqual({ invalid: true })
    // A bar chart: percents only of values that add up, and counts need a category.
    const bar = analysisRun('graph.bar', sheet, SAMPLES['graph.bar'], US).source
    const barWith = (change: object) => rerun('graph.bar', { ...bar, settings: { ...(bar.settings as object), ...change } }, sheet, US)
    expect(barWith({ percent: 'total' })).toEqual({ invalid: true })
    expect(barWith({ percent: 'total', stat: 'sum' })).toHaveProperty('run')
    expect(barWith({ bars: 'counts' })).toEqual({ invalid: true })
    expect(barWith({ bars: 'counts', ys: [] })).toHaveProperty('run')
    expect(barWith({ ys: ['Strength', 'Temp'] })).toEqual({ invalid: true })
    expect(barWith({ percent: 'category', stat: 'count', categories: ['Mold'] })).toEqual({ invalid: true })
    // A pie of a table needs its column of labels.
    const pie = analysisRun('graph.pie', sheet, SAMPLES['graph.pie'], US).source
    expect(rerun('graph.pie', { ...pie, settings: { ...(pie.settings as object), categories: null } }, sheet, US)).toEqual({ invalid: true })
  })

  it('refuses what the dialogs would not let through, since a recipe can say anything', () => {
    const run = <I extends AnalysisId>(id: I, change: Partial<Record<string, unknown>>) => {
      const { source } = analysisRun(id, sheet, SAMPLES[id] as never, US)
      return rerun(id, { ...source, settings: { ...(source.settings as object), ...change } as never }, sheet, US)
    }
    const ok = expect.objectContaining({ run: expect.anything() })
    // Subgroup charts: subgroups of at least 2 values, and one subgroup per row needs 2 columns or more.
    expect(run('stat.control-charts.subgroups.xbar-r', { subgroup: { kind: 'number', value: 1 } })).toEqual({ invalid: true })
    expect(run('stat.control-charts.subgroups.xbar-r', { subgroup: { kind: 'number', value: 2.5 } })).toEqual({ invalid: true })
    expect(run('stat.control-charts.subgroups.xbar-r', { layout: 'rows' })).toEqual({ invalid: true })
    expect(run('stat.control-charts.subgroups.xbar-r', { layout: 'rows', columns: ['Strength', 'Temp'] })).toEqual(ok)
    // Other charts take their values one per row.
    expect(run('stat.control-charts.individuals.i-mr', { layout: 'rows' })).toEqual({ invalid: true })
    // P and NP charts count whole items; a U chart's sizes may be any positive amount.
    expect(run('stat.control-charts.attributes.np', { subgroup: { kind: 'number', value: 0 } })).toEqual({ invalid: true })
    expect(run('stat.control-charts.attributes.np', { subgroup: { kind: 'number', value: 4.5 } })).toEqual({ invalid: true })
    expect(run('stat.control-charts.attributes.u', { subgroup: { kind: 'number', value: 4.5 } })).toEqual(ok)
    expect(run('stat.control-charts.attributes.u', { subgroup: { kind: 'number', value: 0 } })).toEqual({ invalid: true })
    // Known values: a proportion between 0 and 1, positive counts and standard deviations.
    expect(run('stat.control-charts.attributes.p', { historical: { mean: [1.2], sigma: [] } })).toEqual({ invalid: true })
    expect(run('stat.control-charts.attributes.c', { historical: { mean: [0], sigma: [] } })).toEqual({ invalid: true })
    expect(run('stat.control-charts.subgroups.xbar-r', { historical: { mean: [-3], sigma: [0] } })).toEqual({ invalid: true })
    expect(run('stat.control-charts.subgroups.xbar-r', { historical: { mean: [-3, null], sigma: [null] } })).toEqual(ok)
    // Capability: a specification limit or two in order, one column (or 2 or more as rows), whole subgroup sizes.
    expect(run('stat.quality.capability.normal', { lsl: null, usl: null })).toEqual({ invalid: true })
    expect(run('stat.quality.capability.normal', { lsl: 12, usl: 9 })).toEqual({ invalid: true })
    expect(run('stat.quality.capability.normal', { lsl: null })).toEqual(ok)
    expect(run('stat.quality.capability.normal', { columns: ['Strength', 'Temp'] })).toEqual({ invalid: true })
    expect(run('stat.quality.capability.normal', { layout: 'rows', columns: ['Strength', 'Temp'] })).toEqual(ok)
    expect(run('stat.quality.capability.normal', { subgroup: { kind: 'number', value: 1.5 } })).toEqual({ invalid: true })
    expect(run('stat.quality.capability.normal', { historical: { mean: null, sigma: 0 } })).toEqual({ invalid: true })
    expect(run('stat.quality.capability.normal', { confidence: { level: 30, sides: 'two' } })).toEqual({ invalid: true })
    // Run chart and chunky-data check: whole subgroup sizes; rows need 2 columns or more.
    expect(run('stat.quality.run-chart', { subgroup: { kind: 'number', value: 0.5 } })).toEqual({ invalid: true })
    expect(run('stat.quality.chunky-data', { columns: ['Strength'] })).toEqual({ invalid: true })
    // Percents strictly between 0 and 100 for Other.
    expect(run('stat.quality.pareto', { combine: 100 })).toEqual({ invalid: true })
    expect(run('stat.quality.pareto', { combine: null })).toEqual(ok)
    expect(run('graph.pie', { combine: 100 })).toEqual({ invalid: true })
    // Confidence levels from 50% to 99.9%, as the dialogs take them.
    expect(run('graph.interval', { level: 30 })).toEqual({ invalid: true })
    expect(run('graph.interval', { level: 30, bars: 'se' })).toEqual(ok)
    expect(run('graph.probability', { level: 30 })).toEqual({ invalid: true })
    // A cause-and-effect diagram needs something to draw.
    expect(run('stat.quality.cause-effect', { effect: ' ', branches: [{ label: ' ', column: null }] })).toEqual({ invalid: true })
  })

  it('says everything that is wrong with settings, for a recipe to show', () => {
    expect(readSettings('graph.histogram', { columns: ['Strenght', 'Temp', 'Gone'], fit: 'yes', colour: 1 }, sheet)).toEqual({
      missing: ['Strenght', 'Gone'],
      problems: [
        { path: 'colour', kind: 'unknown' },
        { path: 'fit', kind: 'expected', expected: 'true | false' },
      ],
      invalid: false,
    })
    expect(readSettings('stat.quality.pareto', { defects: 'Defect', frequencies: null, by: null, combine: 100 }, sheet)).toEqual({ missing: [], problems: [], invalid: true })
    expect(readSettings('graph.histogram', { columns: ['strength'], fit: true }, sheet)).toEqual({ settings: { columns: [0], fit: true } })
  })

  it('writes columns without a name as C1, C2…, as results show them', () => {
    const unnamed: Worksheet = { columns: [{ name: '', type: 'numeric', values: [1, 2, 3] }, { name: 'C1', type: 'numeric', values: [4, 5, 6] }] }
    const run = analysisRun('stat.basic.descriptive', unnamed, { columns: [0, 1] }, US)
    // The unnamed C1 cannot take the name another column has.
    expect(run.source.columns[1]).toBe('C1')
    expect(run.source.columns[0]).not.toBe('C1')
    expect(findColumn(unnamed, run.source.columns[0])).toBe(0)
    expect(findColumn(unnamed, 'c1')).toBe(1)
    expect(findColumn({ columns: [{ name: '', type: 'numeric', values: [1] }] }, 'C1')).toBe(0)
  })
})

describe('data fingerprints', () => {
  const refs = ['Strength', 'Mold']
  const base = dataFingerprint(sheet, refs)
  const change = (index: number, update: (column: Column) => Column): Worksheet => ({ columns: sheet.columns.map((c, i) => (i === index ? update(c) : c)) })

  it('change with any value, type or trailing missing value of the columns used', () => {
    expect(base).toEqual({ data: expect.stringMatching(/^[0-9a-f]{16}$/) })
    expect(dataFingerprint(change(0, (c) => ({ ...c, values: c.values.map((v, i) => (i === 3 ? 11.10000001 : v)) })), refs)).not.toEqual(base)
    expect(dataFingerprint(change(0, (c) => ({ ...c, values: [...c.values, null] })), refs)).not.toEqual(base)
    expect(dataFingerprint(change(2, (c) => ({ ...c, type: 'numeric', values: c.values.map(() => null) })), refs)).not.toEqual(base)
    expect(dataFingerprint(change(2, (c) => ({ ...c, values: c.values.map((v) => (v === 'A' ? 'B' : 'A')) })), refs)).not.toEqual(base)
  })

  it('stay put when other columns change or the columns move', () => {
    expect(dataFingerprint(change(1, (c) => ({ ...c, values: [] })), refs)).toEqual(base)
    expect(dataFingerprint(moved, refs)).toEqual(base)
    expect(dataFingerprint(sheet, ['Strength', 'Gone'])).toEqual({ missing: ['Gone'] })
  })

  it('are checked when read back from a file', () => {
    const source = { settings: { columns: ['Strength'] }, columns: ['Strength'], data: '0123456789abcdef' }
    expect(readSource(source)).toEqual(source)
    expect(readSource({ ...source, data: 'xyz' })).toBeNull()
    expect(readSource({ ...source, columns: [3] })).toBeNull()
    expect(readSource({ ...source, settings: { level: Infinity } })).toBeNull()
    let deep: unknown = 1
    for (let i = 0; i < 20; i++) deep = [deep]
    expect(readSource({ ...source, settings: deep })).toBeNull()
  })
})

describe('shapes', () => {
  const find = (name: string) => ['A', 'B'].indexOf(name)
  const name = (index: number) => ['A', 'B'][index]

  it('read back what they write', () => {
    const shape = obj<{ x: number; ys: number[]; g: number; level: number; k: { kind: 'n'; n: number } | { kind: 'c'; c: number }; m: number | null }>({
      x: column,
      ys: columns(),
      g: optionalColumn,
      level: percent(),
      k: tagged('kind', { n: obj({ kind: literal('n'), n: num() }), c: obj({ kind: literal('c'), c: column }) }),
      m: nullable(num({ min: 0 })),
    })
    const value = { x: 1, ys: [0, 1], g: -1, level: 0.95, k: { kind: 'c' as const, c: 0 }, m: null }
    const json = shape.write(value, name)
    expect(json).toEqual({ x: 'B', ys: ['A', 'B'], g: null, level: 95, k: { kind: 'c', c: 'A' }, m: null })
    expect(shape.read(json, find)).toEqual(value)
    expect(shape.read({ ...(json as object), m: -1 }, find)).toBe(BAD)
    expect(shape.read({ ...(json as object), k: { kind: 'z' } }, find)).toBe(BAD)
    expect(list(num(), { max: 2 }).read([1, 2, 3], find)).toBe(BAD)
  })
})
