// Every Stat and Graph analysis as a command: the shape of its settings and how to build its run.
// A dialog fills in the settings and runs them through here, so a result keeps the settings it ran
// with (columns by name) and can run again, unchanged, on the worksheet as it is now: when its data
// change, and later from a recipe. Loaded with the dialogs, since it brings every script builder.
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { DISTRIBUTION_IDS } from '../data/distributionIds'
import { capabilityScript, readCapability } from './capability'
import { INDIVIDUAL_METHODS, SUBGROUP_METHODS, type CapabilitySettings } from './capabilityResult'
import { barChartScript, pieChartScript, readBarChart, readPieChart, type BarChartSettings, type PieChartSettings } from './categoryGraphs'
import { ADDITIVE_STATS, BAR_LAYOUTS, BAR_PERCENTS, BAR_SOURCES, BAR_STATS, CATEGORY_ORDERS, PIE_LABELS, PIE_SOURCES } from './categoryGraphsResult'
import { causeEffectScript, readCauseEffect, type CauseEffectSettings } from './causeEffect'
import { chunkyScript, readChunky, type ChunkySettings } from './chunky'
import { familyOf, SIGMA_METHODS, type ControlChartKind, type ControlChartSettings } from './controlChartResult'
import { controlChartScript, readControlChart } from './controlCharts'
import type { SubgroupSpec } from './controlData'
import { descriptiveScript, readDescriptive } from './descriptive'
import { distributionPlotScript, readDistributionPlot, validPlot } from './distributionPlot'
import { PLOT_DISTRIBUTIONS, SHADE_AREAS, type DistributionPlotSettings } from './distributionResult'
import { graphicalSummaryScript, readGraphicalSummary } from './graphicalSummary'
import { groupedScript, histogramScript, readGrouped, readHistogram, readTimeSeries, timeSeriesScript } from './graphs'
import type { GroupedKind } from './graphsResult'
import { NORMALITY_TESTS, normalityScript, readNormality, type NormalityTest } from './normality'
import { paretoScript, readPareto, type ParetoSettings } from './pareto'
import { probabilityPlotScript, readProbabilityPlot, type ProbabilityPlotSettings } from './probabilityPlot'
import { bubbleScript, matrixScript, MAX_MATRIX, readBubble, readMatrix, readScatter, scatterScript, type BubbleSettings, type MatrixSettings, type ScatterSettings } from './relationGraphs'
import { readRunChart, runChartScript, type RunChartSettings } from './runChart'
import { RUST_COMMANDS } from './rustCommands'
import { BAD, bool, choice, column, columns, list, literal, nullable, num, obj, optionalColumn, percent, tagged, text, type ObjShape, type Problem, type Shape } from './shape'
import { columnRef, dataFingerprint, findColumn, type AnalysisSource } from './source'
import { dotplotScript, intervalScript, readDotplot, readInterval } from './spreadGraphs'
import type { IntervalBars } from './spreadGraphsResult'
import type { AnalysisId, AnalysisRun } from './types'

// ---- Settings of the analyses whose script builders take them one by one ----

export interface ColumnsSettings {
  columns: number[]
}
export interface GraphicalSummarySettings {
  columns: number[]
  /** The confidence level of the intervals, as a fraction (0.95). */
  confidence: number
}
export interface NormalitySettings {
  column: number
  test: NormalityTest
}
export interface HistogramSettings {
  columns: number[]
  /** Draw a fitted normal curve. */
  fit: boolean
}
export interface GroupedSettings {
  columns: number[]
  /** A group column, or -1. */
  group: number
  showMean: boolean
}
export interface TimeSeriesSettings {
  columns: number[]
  /** A time stamp column, or -1 for the index 1, 2, 3… */
  stamp: number
  /** All series on one graph. */
  overlay: boolean
}
export interface DotplotSettings {
  columns: number[]
  group: number
}
export interface IntervalPlotSettings {
  columns: number[]
  group: number
  bars: IntervalBars
  /** The confidence level in percent, for confidence intervals. */
  level: number
  pooled: boolean
  showData: boolean
}
export type ChartSettings = Omit<ControlChartSettings, 'kind'>
export type CapabilityCommandSettings = Omit<CapabilitySettings, 'analysis'>

/** Each analysis's settings, as its dialog fills them in. */
export interface SettingsOf {
  'stat.basic.descriptive': ColumnsSettings
  'stat.basic.graphical-summary': GraphicalSummarySettings
  'stat.basic.normality': NormalitySettings
  'graph.histogram': HistogramSettings
  'graph.boxplot': GroupedSettings
  'graph.individual-value': GroupedSettings
  'graph.time-series': TimeSeriesSettings
  'graph.probability': ProbabilityPlotSettings
  'graph.distribution': DistributionPlotSettings
  'graph.dotplot': DotplotSettings
  'graph.interval': IntervalPlotSettings
  'graph.scatterplot': ScatterSettings
  'graph.matrix': MatrixSettings
  'graph.bubble': BubbleSettings
  'graph.bar': BarChartSettings
  'graph.pie': PieChartSettings
  'stat.control-charts.subgroups.xbar-r': ChartSettings
  'stat.control-charts.subgroups.xbar-s': ChartSettings
  'stat.control-charts.subgroups.xbar': ChartSettings
  'stat.control-charts.subgroups.r': ChartSettings
  'stat.control-charts.subgroups.s': ChartSettings
  'stat.control-charts.individuals.i-mr': ChartSettings
  'stat.control-charts.individuals.i': ChartSettings
  'stat.control-charts.individuals.mr': ChartSettings
  'stat.control-charts.attributes.p': ChartSettings
  'stat.control-charts.attributes.np': ChartSettings
  'stat.control-charts.attributes.c': ChartSettings
  'stat.control-charts.attributes.u': ChartSettings
  'stat.quality.run-chart': RunChartSettings
  'stat.quality.pareto': ParetoSettings
  'stat.quality.cause-effect': CauseEffectSettings
  'stat.quality.chunky-data': ChunkySettings
  'stat.quality.capability.normal': CapabilityCommandSettings
  'stat.quality.capability.summary': CapabilityCommandSettings
}

export interface Command<S> {
  shape: ObjShape<S>
  /** File name for "Download .py". */
  fileName: string
  /** The run: the Python script and how to read its result, and the Rust engine's input for a command ported to Rust. */
  build: (worksheet: Worksheet, settings: S, regional: Regional) => Pick<AnalysisRun, 'script' | 'read' | 'rust'>
  /**
   * Checks the shape alone cannot make, such as a distribution's parameters or a subgroup size
   * of at least 2: whatever the dialog would not let through, since a recipe can say anything.
   */
  valid?: (settings: S) => boolean
}

// ---- Shared pieces ----

/** The most variables a bar chart summarizes or plots at once, one color each. */
export const MAX_BAR_VARIABLES = 7
/** The most columns a pie chart draws a pie for. */
export const MAX_PIES = 10

/** What a bar chart's settings must hold together: the columns each kind of bar needs, and percents only of values that add up. */
export function validBarChart(s: BarChartSettings): boolean {
  if (s.bars === 'counts' ? s.ys.length > 0 || s.categories.length === 0 : s.ys.length === 0) return false
  if (s.ys.length > 1 && s.categories.length > 1) return false
  const adds = s.bars !== 'function' || ADDITIVE_STATS.includes(s.stat)
  const twoLevels = s.categories.length === 2 || (s.ys.length > 1 && (s.categories.length === 1 || s.bars === 'table'))
  if (s.percent !== 'none' && !adds) return false
  return s.percent !== 'category' || twoLevels
}

const layout = choice(['column', 'rows'])
const subgroup = tagged<SubgroupSpec>('kind', {
  number: obj({ kind: literal('number'), value: num({ min: 0, max: 1e9 }) }),
  column: obj({ kind: literal('column'), column }),
})
const tests: Shape<number[]> = list(num({ min: 1, max: 8, integer: true }), { max: 8 })
const level = num({ min: 1, max: 99.99 })

/** A confidence level as the dialogs take it, in percent. */
const dialogLevel = (value: number) => value >= 50 && value <= 99.9
const wholeAtLeast = (value: number, min: number) => Number.isInteger(value) && value >= min
/** A percent for Other, strictly between 0 and 100, or none. */
const combineOk = (value: number | null) => value === null || (value > 0 && value < 100)

/** Columns and subgroups as the run chart, chunky-data check and capability dialogs take them: one subgroup per row across 2 columns or more, or whole subgroup sizes. */
function subgroupsOk(s: { layout: 'column' | 'rows'; columns: number[]; subgroup: SubgroupSpec }, oneColumn = false): boolean {
  if (s.layout === 'rows') return s.columns.length >= 2
  if (oneColumn && s.columns.length !== 1) return false
  return s.subgroup.kind === 'column' || wholeAtLeast(s.subgroup.value, 1)
}

/** What the control chart dialog lets through for a chart of this kind. */
function chartValid(kind: ControlChartKind) {
  const family = familyOf(kind)
  return (s: ChartSettings): boolean => {
    if (family !== 'subgroups' && s.layout !== 'column') return false
    if (family === 'subgroups' && s.layout === 'rows' && s.columns.length < 2) return false
    if (s.subgroup.kind === 'number') {
      const size = s.subgroup.value
      if (family === 'subgroups' && s.layout === 'column' && !wholeAtLeast(size, 2)) return false
      if ((kind === 'p' || kind === 'np') && !wholeAtLeast(size, 1)) return false
      if (kind === 'u' && !(size > 0)) return false
    }
    const meanOk = (value: number) => (kind === 'p' || kind === 'np' ? value > 0 && value < 1 : family === 'attributes' ? value > 0 : true)
    return s.historical.mean.every((value) => value === null || meanOk(value)) && s.historical.sigma.every((value) => value === null || value > 0)
  }
}

const grouped = (kind: GroupedKind, fileName: string): Command<GroupedSettings> => ({
  shape: obj({ columns: columns(), group: optionalColumn, showMean: bool }),
  fileName,
  build: (worksheet, s, regional) => {
    const { script, meta, input } = groupedScript(kind, worksheet, s.columns, s.group, s.showMean, regional)
    return { script, read: (value) => readGrouped(value, meta), rust: { command: `graph.${kind}`, input } }
  },
})

const chartShape: ObjShape<ChartSettings> = obj({
  columns: columns(),
  layout,
  subgroup,
  stage: optionalColumn,
  tests,
  sigma: choice(SIGMA_METHODS),
  historical: obj({ mean: list(nullable(num()), { max: 10_000 }), sigma: list(nullable(num({ min: 0 })), { max: 10_000 }) }),
})

const chart = (kind: ControlChartKind, fileName: string): Command<ChartSettings> => ({
  shape: chartShape,
  fileName,
  build: (worksheet, s, regional) => {
    const { script, meta, input } = controlChartScript(worksheet, { kind, ...s }, regional)
    return { script, read: (value) => readControlChart(value, meta), rust: { command: `stat.control-charts.${familyOf(kind)}.${kind}`, input } }
  },
  valid: chartValid(kind),
})

const capabilityShape: ObjShape<CapabilityCommandSettings> = obj({
  layout,
  columns: columns(),
  subgroup,
  lsl: nullable(num()),
  usl: nullable(num()),
  target: nullable(num()),
  subgroupMethod: choice(SUBGROUP_METHODS),
  individualMethod: choice(INDIVIDUAL_METHODS),
  unbiased: bool,
  historical: obj({ mean: nullable(num()), sigma: nullable(num({ min: 0 })) }),
  tolerance: num({ min: 0.01, max: 100 }),
  confidence: nullable(obj({ level: percent({ min: 50, max: 99.9 }), sides: choice(['two', 'lower']) })),
  zValues: bool,
  tests,
})

const capability = (analysis: CapabilitySettings['analysis'], fileName: string): Command<CapabilityCommandSettings> => ({
  shape: capabilityShape,
  fileName,
  build: (worksheet, s, regional) => {
    const { script, meta, input } = capabilityScript(worksheet, { analysis, ...s }, regional)
    return { script, read: (value) => readCapability(value, meta), rust: { command: `stat.quality.capability.${analysis}`, input } }
  },
  valid: (s) =>
    subgroupsOk(s, true) &&
    (s.lsl !== null || s.usl !== null) &&
    (s.lsl === null || s.usl === null || s.lsl < s.usl) &&
    (s.historical.sigma === null || s.historical.sigma > 0),
})

/** Every command, keyed by its menu id. */
export const COMMANDS: { [I in AnalysisId]: Command<SettingsOf[I]> } = {
  'stat.basic.descriptive': {
    shape: obj({ columns: columns() }),
    fileName: 'descriptive_statistics.py',
    build: (worksheet, s) => {
      const { script, variables, input } = descriptiveScript(worksheet, s.columns)
      return { script, read: (value) => readDescriptive(value, variables), rust: { command: 'stat.basic.descriptive', input } }
    },
  },
  'stat.basic.graphical-summary': {
    shape: obj({ columns: columns(), confidence: percent({ min: 1, max: 99.99 }) }),
    fileName: 'graphical_summary.py',
    build: (worksheet, s) => {
      const { script, meta, input } = graphicalSummaryScript(worksheet, s.columns, s.confidence)
      return { script, read: (value) => readGraphicalSummary(value, meta), rust: { command: 'stat.basic.graphical-summary', input } }
    },
  },
  'stat.basic.normality': {
    shape: obj({ column, test: choice(NORMALITY_TESTS) }),
    fileName: 'normality_test.py',
    build: (worksheet, s) => {
      const { script, meta, input } = normalityScript(worksheet, s.column, s.test)
      return { script, read: (value) => readNormality(value, meta), rust: { command: 'stat.basic.normality', input } }
    },
  },
  'graph.histogram': {
    shape: obj({ columns: columns(), fit: bool }),
    fileName: 'histogram.py',
    build: (worksheet, s) => {
      const { script, meta, input } = histogramScript(worksheet, s.columns, s.fit)
      return { script, read: (value) => readHistogram(value, meta), rust: { command: 'graph.histogram', input } }
    },
  },
  'graph.boxplot': grouped('boxplot', 'boxplot.py'),
  'graph.individual-value': grouped('individual-value', 'individual_value_plot.py'),
  'graph.time-series': {
    shape: obj({ columns: columns(), stamp: optionalColumn, overlay: bool }),
    fileName: 'time_series_plot.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = timeSeriesScript(worksheet, s.columns, s.stamp, s.overlay, regional)
      return { script, read: (value) => readTimeSeries(value, meta), rust: { command: 'graph.time-series', input } }
    },
  },
  'graph.probability': {
    shape: obj({ columns: columns(), distribution: choice(PLOT_DISTRIBUTIONS), level: nullable(num({ min: 50, max: 99.9 })) }),
    fileName: 'probability_plot.py',
    build: (worksheet, s) => {
      const { script, meta, input } = probabilityPlotScript(worksheet, s)
      return { script, read: (value) => readProbabilityPlot(value, meta), rust: { command: 'graph.probability', input } }
    },
  },
  'graph.distribution': {
    shape: obj({
      distributions: list(obj({ id: choice(DISTRIBUTION_IDS), values: list(num(), { max: 3 }) }), { min: 1, max: 4 }),
      shade: nullable(obj({ by: choice(['x', 'probability']), area: choice(SHADE_AREAS), values: list(num(), { min: 1, max: 2 }) })),
    }),
    fileName: 'distribution_plot.py',
    build: (_worksheet, s) => {
      const { script, meta, input } = distributionPlotScript(s)
      return { script, read: (value) => readDistributionPlot(value, meta), rust: { command: 'graph.distribution', input } }
    },
    valid: validPlot,
  },
  'graph.dotplot': {
    shape: obj({ columns: columns(), group: optionalColumn }),
    fileName: 'dotplot.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = dotplotScript(worksheet, s.columns, s.group, regional)
      return { script, read: (value) => readDotplot(value, meta), rust: { command: 'graph.dotplot', input } }
    },
  },
  'graph.interval': {
    shape: obj({ columns: columns(), group: optionalColumn, bars: choice(['ci', 'se']), level, pooled: bool, showData: bool }),
    fileName: 'interval_plot.py',
    build: (worksheet, { columns: chosen, group, ...settings }, regional) => {
      const { script, meta, input } = intervalScript(worksheet, chosen, group, settings, regional)
      return { script, read: (value) => readInterval(value, meta), rust: { command: 'graph.interval', input } }
    },
    valid: (s) => s.bars === 'se' || dialogLevel(s.level),
  },
  'graph.scatterplot': {
    shape: obj({ ys: columns(), x: column, group: optionalColumn, line: choice(['none', 'linear', 'connect']) }),
    fileName: 'scatterplot.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = scatterScript(worksheet, s, regional)
      return { script, read: (value) => readScatter(value, meta), rust: { command: 'graph.scatterplot', input } }
    },
  },
  'graph.matrix': {
    shape: obj({ columns: columns(2, MAX_MATRIX), group: optionalColumn, layout: choice(['full', 'lower']), line: bool }),
    fileName: 'matrix_plot.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = matrixScript(worksheet, s, regional)
      return { script, read: (value) => readMatrix(value, meta), rust: { command: 'graph.matrix', input } }
    },
  },
  'graph.bubble': {
    shape: obj({ y: column, x: column, size: column, group: optionalColumn, label: optionalColumn }),
    fileName: 'bubble_plot.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = bubbleScript(worksheet, s, regional)
      return { script, read: (value) => readBubble(value, meta), rust: { command: 'graph.bubble', input } }
    },
  },
  'graph.bar': {
    shape: obj({
      bars: choice(BAR_SOURCES),
      ys: list(column, { max: MAX_BAR_VARIABLES }),
      stat: choice(BAR_STATS),
      categories: list(column, { max: 2 }),
      layout: choice(BAR_LAYOUTS),
      percent: choice(BAR_PERCENTS),
      order: choice(CATEGORY_ORDERS),
      labels: bool,
    }),
    fileName: 'bar_chart.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = barChartScript(worksheet, s, regional)
      return { script, read: (value) => readBarChart(value, meta), rust: { command: 'graph.bar', input } }
    },
    valid: validBarChart,
  },
  'graph.pie': {
    shape: obj({
      pies: choice(PIE_SOURCES),
      columns: columns(1, MAX_PIES),
      categories: optionalColumn,
      by: optionalColumn,
      order: choice(CATEGORY_ORDERS),
      combine: nullable(num({ min: 0.01, max: 100 })),
      labels: choice(PIE_LABELS),
    }),
    fileName: 'pie_chart.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = pieChartScript(worksheet, s, regional)
      return { script, read: (value) => readPieChart(value, meta), rust: { command: 'graph.pie', input } }
    },
    valid: (s) => (s.pies === 'table') === (s.categories >= 0) && combineOk(s.combine),
  },
  'stat.control-charts.subgroups.xbar-r': chart('xbar-r', 'xbar_r_chart.py'),
  'stat.control-charts.subgroups.xbar-s': chart('xbar-s', 'xbar_s_chart.py'),
  'stat.control-charts.subgroups.xbar': chart('xbar', 'xbar_chart.py'),
  'stat.control-charts.subgroups.r': chart('r', 'r_chart.py'),
  'stat.control-charts.subgroups.s': chart('s', 's_chart.py'),
  'stat.control-charts.individuals.i-mr': chart('i-mr', 'i_mr_chart.py'),
  'stat.control-charts.individuals.i': chart('i', 'individuals_chart.py'),
  'stat.control-charts.individuals.mr': chart('mr', 'moving_range_chart.py'),
  'stat.control-charts.attributes.p': chart('p', 'p_chart.py'),
  'stat.control-charts.attributes.np': chart('np', 'np_chart.py'),
  'stat.control-charts.attributes.c': chart('c', 'c_chart.py'),
  'stat.control-charts.attributes.u': chart('u', 'u_chart.py'),
  'stat.quality.run-chart': {
    shape: obj({ layout, columns: columns(), subgroup, plot: choice(['mean', 'median']) }),
    fileName: 'run_chart.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = runChartScript(worksheet, s, regional)
      return { script, read: (value) => readRunChart(value, meta), rust: { command: 'stat.quality.run-chart', input } }
    },
    valid: (s) => subgroupsOk(s),
  },
  'stat.quality.pareto': {
    shape: obj({ defects: column, frequencies: optionalColumn, by: optionalColumn, combine: nullable(num({ min: 0, max: 100 })) }),
    fileName: 'pareto_chart.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = paretoScript(worksheet, s, regional)
      return { script, read: (value) => readPareto(value, meta), rust: { command: 'stat.quality.pareto', input } }
    },
    valid: (s) => combineOk(s.combine),
  },
  'stat.quality.cause-effect': {
    shape: obj({ effect: text(500), branches: list(obj({ label: text(200), column: optionalColumn }), { max: 20 }), dropEmpty: bool }),
    fileName: 'cause_and_effect.py',
    build: (worksheet, s, regional) => {
      const { script, input } = causeEffectScript(worksheet, s, regional)
      return { script, read: readCauseEffect, rust: { command: 'stat.quality.cause-effect', input } }
    },
    valid: (s) => s.effect.trim() !== '' || s.branches.some((branch) => branch.label.trim() !== '' || branch.column >= 0),
  },
  'stat.quality.chunky-data': {
    shape: obj({ layout, columns: columns(), subgroup, increment: nullable(num({ min: 1e-12 })) }),
    fileName: 'chunky_data_check.py',
    build: (worksheet, s, regional) => {
      const { script, meta, input } = chunkyScript(worksheet, s, regional)
      return { script, read: (value) => readChunky(value, meta), rust: { command: 'stat.quality.chunky-data', input } }
    },
    valid: (s) => subgroupsOk(s),
  },
  'stat.quality.capability.normal': capability('normal', 'capability_analysis.py'),
  'stat.quality.capability.summary': capability('summary', 'capability_summary.py'),
}

/** The command that draws a control chart of this kind. */
export const chartId = (kind: ControlChartKind) => `stat.control-charts.${familyOf(kind)}.${kind}` as Extract<AnalysisId, `stat.control-charts.${string}`>

/** The run of an analysis with these settings on this worksheet, with what it needs to run again. */
export function analysisRun<I extends AnalysisId>(id: I, worksheet: Worksheet, settings: SettingsOf[I], regional: Regional): AnalysisRun {
  const command: Command<SettingsOf[I]> = COMMANDS[id]
  const refs: string[] = []
  const json = command.shape.write(settings, (index) => {
    const ref = columnRef(worksheet, index)
    if (!refs.includes(ref)) refs.push(ref)
    return ref
  })
  const fingerprint = dataFingerprint(worksheet, refs)
  const source: AnalysisSource = { settings: json, columns: refs, data: 'data' in fingerprint ? fingerprint.data : '' }
  const { rust, ...built } = command.build(worksheet, settings, regional)
  return { ...built, ...(rust && RUST_COMMANDS.has(id) ? { rust } : {}), fileName: command.fileName, source }
}

/**
 * Settings read from JSON against the worksheet as it is now, columns found by name; or all that is
 * wrong with them: the columns the worksheet lacks, where the JSON is not of the command's shape,
 * and whether, though of its shape, they break the command's other rules (`invalid`).
 */
export type Reading<S> = { settings: S } | { missing: string[]; problems: Problem[]; invalid: boolean }

export function readSettings<I extends AnalysisId>(id: I, json: unknown, worksheet: Worksheet): Reading<SettingsOf[I]> {
  const command = COMMANDS[id] as Command<SettingsOf[I]>
  const missing: string[] = []
  const problems: Problem[] = []
  const find = (ref: string) => {
    const index = findColumn(worksheet, ref)
    if (index < 0 && !missing.includes(ref)) missing.push(ref)
    return index
  }
  const settings = command.shape.read(json, find, (problem) => problems.push(problem))
  if (settings === BAD || missing.length > 0) return { missing, problems, invalid: false }
  if (command.valid && !command.valid(settings)) return { missing, problems, invalid: true }
  return { settings }
}

export type Rerun = { run: AnalysisRun } | { missing: string[] } | { invalid: true }

/**
 * The run of a result's saved settings on the worksheet as it is now: its columns found by name.
 * Missing columns are named; settings that are not of the command's shape are invalid.
 */
export function rerun(id: AnalysisId, source: AnalysisSource, worksheet: Worksheet, regional: Regional): Rerun {
  const reading = readSettings(id, source.settings, worksheet)
  if ('settings' in reading) return { run: analysisRun(id, worksheet, reading.settings as never, regional) }
  return reading.missing.length > 0 ? { missing: reading.missing } : { invalid: true }
}
