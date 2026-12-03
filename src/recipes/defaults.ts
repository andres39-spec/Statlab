// The settings a recipe step may leave out, as JSON: what each command's dialog starts with. A
// step's settings go over these one field at a time, so an object or a list replaces its
// default as a whole. Columns never have a default, nor does anything no default could guess
// right, such as a subgroup size or what a bar chart's bars show.
import type { SettingsOf } from '../analyses/commands'
import { defaultSigma, DEFAULT_TESTS, type ControlChartKind } from '../analyses/controlChartResult'
import type { Json } from '../analyses/shape'
import type { AnalysisId } from '../analyses/types'

export type Defaults<S> = { readonly [K in keyof S]?: Json }

const single: Json = { kind: 'number', value: 1 }
const tests: Json = [...DEFAULT_TESTS]

/** A control chart's defaults; individuals and C charts take one value per row, so their subgroup size is 1 too. */
function chart(kind: ControlChartKind, sizes: 'given' | 'one'): Defaults<SettingsOf['stat.control-charts.subgroups.xbar-r']> {
  return {
    layout: 'column',
    ...(sizes === 'one' ? { subgroup: single } : {}),
    stage: null,
    tests,
    sigma: defaultSigma(kind),
    historical: { mean: [], sigma: [] },
  }
}

const capability: Defaults<SettingsOf['stat.quality.capability.normal']> = {
  layout: 'column',
  lsl: null,
  usl: null,
  target: null,
  subgroupMethod: 'pooled',
  individualMethod: 'average-mr',
  unbiased: true,
  historical: { mean: null, sigma: null },
  tolerance: 6,
  confidence: null,
  zValues: false,
  tests,
}

export const RECIPE_DEFAULTS: { readonly [I in AnalysisId]: Defaults<SettingsOf[I]> } = {
  'stat.basic.descriptive': {},
  'stat.basic.graphical-summary': { confidence: 95 },
  'stat.basic.normality': { test: 'ad' },
  'graph.histogram': { fit: false },
  'graph.boxplot': { group: null, showMean: false },
  'graph.individual-value': { group: null, showMean: false },
  'graph.time-series': { stamp: null, overlay: false },
  'graph.probability': { distribution: 'normal', level: 95 },
  'graph.distribution': { shade: null },
  'graph.dotplot': { group: null },
  'graph.interval': { group: null, bars: 'ci', level: 95, pooled: false, showData: false },
  'graph.scatterplot': { group: null, line: 'none' },
  'graph.matrix': { group: null, layout: 'full', line: false },
  'graph.bubble': { group: null, label: null },
  'graph.bar': { ys: [], stat: 'mean', layout: 'cluster', percent: 'none', order: 'alphabetical', labels: false },
  'graph.pie': { categories: null, by: null, order: 'decreasing', combine: null, labels: 'percent' },
  'stat.control-charts.subgroups.xbar-r': chart('xbar-r', 'given'),
  'stat.control-charts.subgroups.xbar-s': chart('xbar-s', 'given'),
  'stat.control-charts.subgroups.xbar': chart('xbar', 'given'),
  'stat.control-charts.subgroups.r': chart('r', 'given'),
  'stat.control-charts.subgroups.s': chart('s', 'given'),
  'stat.control-charts.individuals.i-mr': chart('i-mr', 'one'),
  'stat.control-charts.individuals.i': chart('i', 'one'),
  'stat.control-charts.individuals.mr': chart('mr', 'one'),
  'stat.control-charts.attributes.p': chart('p', 'given'),
  'stat.control-charts.attributes.np': chart('np', 'given'),
  'stat.control-charts.attributes.c': chart('c', 'one'),
  'stat.control-charts.attributes.u': chart('u', 'given'),
  'stat.quality.run-chart': { layout: 'column', subgroup: single, plot: 'mean' },
  'stat.quality.pareto': { frequencies: null, by: null, combine: 95 },
  'stat.quality.cause-effect': { dropEmpty: false },
  'stat.quality.chunky-data': { layout: 'column', subgroup: single, increment: null },
  'stat.quality.capability.normal': capability,
  'stat.quality.capability.summary': capability,
}
