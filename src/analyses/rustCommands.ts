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
  'graph.dotplot',
  'graph.histogram',
  'graph.individual-value',
  'graph.interval',
  'graph.matrix',
  'graph.pie',
  'graph.scatterplot',
  'graph.time-series',
  'stat.basic.descriptive',
  'stat.basic.graphical-summary',
  'stat.basic.normality',
  'stat.quality.pareto',
])
