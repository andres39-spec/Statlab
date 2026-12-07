// The commands that run in the Rust engine (crates/statlab-engine) rather than Python. During R0 to
// R11 a command joins this list only when its Rust port passes every reference test its Python
// passes and agrees with the Python engine to 12 significant digits on the reference datasets and
// on seeded random ones (*.differential.test.ts; see "Validation plan" in CLAUDE.md). Its Python
// script stays as Show code. The command line and the examples built with the site still run
// Python until R7.
import type { AnalysisId } from './types'

export const RUST_COMMANDS: ReadonlySet<AnalysisId> = new Set<AnalysisId>([
  'graph.bar',
  'graph.boxplot',
  'graph.bubble',
  'graph.distribution',
  'graph.dotplot',
  'graph.histogram',
  'graph.individual-value',
  'graph.interval',
  'graph.matrix',
  'graph.pie',
  'graph.probability',
  'graph.scatterplot',
  'graph.time-series',
  'stat.basic.descriptive',
  'stat.basic.graphical-summary',
  'stat.basic.normality',
  'stat.control-charts.attributes.c',
  'stat.control-charts.attributes.np',
  'stat.control-charts.attributes.p',
  'stat.control-charts.attributes.u',
  'stat.control-charts.individuals.i',
  'stat.control-charts.individuals.i-mr',
  'stat.control-charts.individuals.mr',
  'stat.control-charts.subgroups.r',
  'stat.control-charts.subgroups.s',
  'stat.control-charts.subgroups.xbar',
  'stat.control-charts.subgroups.xbar-r',
  'stat.control-charts.subgroups.xbar-s',
  'stat.quality.capability.normal',
  'stat.quality.capability.summary',
  'stat.quality.cause-effect',
  'stat.quality.chunky-data',
  'stat.quality.pareto',
  'stat.quality.run-chart',
])
