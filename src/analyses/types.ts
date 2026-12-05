import type { Range, Worksheet } from '../data/worksheet'
import type { Regional } from '../data/regional'
import type { Engine } from '../engine/engine'
import type { PythonOutcome, PythonScript, RustCall } from '../engine/protocol'
import { isCapabilityResult, type CapabilityResult } from './capabilityResult'
import { isBarChartResult, isPieChartResult, type BarChartResult, type PieChartResult } from './categoryGraphsResult'
import { isControlChartResult, type ControlChartResult } from './controlChartResult'
import { isDescriptiveResult, type DescriptiveResult } from './descriptive'
import { isGraphicalSummaryResult, type GraphicalSummaryResult } from './graphicalSummary'
import { isGroupedResult, isHistogramResult, isTimeSeriesResult, type GroupedResult, type HistogramResult, type TimeSeriesResult } from './graphsResult'
import { isDistributionPlotResult, isProbabilityPlotResult, type DistributionPlotResult, type ProbabilityPlotResult } from './distributionResult'
import { isNormalityResult, type NormalityResult } from './normality'
import { isBubblePlotResult, isMatrixPlotResult, isScatterplotResult, type BubblePlotResult, type MatrixPlotResult, type ScatterplotResult } from './relationGraphsResult'
import { isDotplotResult, isIntervalPlotResult, type DotplotResult, type IntervalPlotResult } from './spreadGraphsResult'
import type { AnalysisSource } from './source'
import { isCauseEffectResult, isChunkyResult, isParetoResult, isRunChartResult, type CauseEffectResult, type ChunkyResult, type ParetoResult, type RunChartResult } from './qualityResult'

/** The Stat and Graph commands that run an analysis (AnalysisHost has their dialogs). */
export const ANALYSIS_IDS = [
  'stat.basic.descriptive',
  'stat.basic.graphical-summary',
  'stat.basic.normality',
  'graph.histogram',
  'graph.boxplot',
  'graph.individual-value',
  'graph.time-series',
  'graph.probability',
  'graph.distribution',
  'graph.dotplot',
  'graph.interval',
  'graph.scatterplot',
  'graph.matrix',
  'graph.bubble',
  'graph.bar',
  'graph.pie',
  'stat.control-charts.subgroups.xbar-r',
  'stat.control-charts.subgroups.xbar-s',
  'stat.control-charts.subgroups.xbar',
  'stat.control-charts.subgroups.r',
  'stat.control-charts.subgroups.s',
  'stat.control-charts.individuals.i-mr',
  'stat.control-charts.individuals.i',
  'stat.control-charts.individuals.mr',
  'stat.control-charts.attributes.p',
  'stat.control-charts.attributes.np',
  'stat.control-charts.attributes.c',
  'stat.control-charts.attributes.u',
  'stat.quality.run-chart',
  'stat.quality.pareto',
  'stat.quality.cause-effect',
  'stat.quality.chunky-data',
  'stat.quality.capability.normal',
  'stat.quality.capability.summary',
] as const
export type AnalysisId = (typeof ANALYSIS_IDS)[number]
export const isAnalysisId = (value: unknown): value is AnalysisId => (ANALYSIS_IDS as readonly unknown[]).includes(value)

/** What an analysis gives back, ready to show. */
export type AnalysisResult =
  | DescriptiveResult
  | GraphicalSummaryResult
  | NormalityResult
  | HistogramResult
  | GroupedResult
  | TimeSeriesResult
  | ControlChartResult
  | CapabilityResult
  | RunChartResult
  | ParetoResult
  | CauseEffectResult
  | ChunkyResult
  | ProbabilityPlotResult
  | DistributionPlotResult
  | DotplotResult
  | IntervalPlotResult
  | ScatterplotResult
  | MatrixPlotResult
  | BubblePlotResult
  | BarChartResult
  | PieChartResult

/** A result read back from a project file: checked in full, since the file may come from anyone. */
export const isAnalysisResult = (value: unknown): value is AnalysisResult =>
  isDescriptiveResult(value) || isGraphicalSummaryResult(value) || isNormalityResult(value) || isHistogramResult(value) || isGroupedResult(value) || isTimeSeriesResult(value) || isControlChartResult(value) ||
  isCapabilityResult(value) ||
  isRunChartResult(value) ||
  isParetoResult(value) ||
  isCauseEffectResult(value) ||
  isChunkyResult(value) ||
  isProbabilityPlotResult(value) ||
  isDistributionPlotResult(value) ||
  isDotplotResult(value) ||
  isIntervalPlotResult(value) ||
  isScatterplotResult(value) ||
  isMatrixPlotResult(value) ||
  isBubblePlotResult(value) ||
  isBarChartResult(value) ||
  isPieChartResult(value)

/** An analysis to run: its Python, and how to read what the Python returns. */
export interface AnalysisRun {
  /** The Python that computes the result, which Show code shows whichever engine runs it. */
  script: PythonScript
  /**
   * The same run for the Rust engine, when this command runs in Rust (RUST_COMMANDS in
   * rustCommands.ts): the browser's engine then runs this instead of the script.
   */
  rust?: RustCall
  /** File name for "Download .py". */
  fileName: string
  /** The result, or null if the value is not what the script returns. */
  read: (value: unknown) => AnalysisResult | null
  /** The settings it ran with and a fingerprint of its data, to run it again when the data change. */
  source: AnalysisSource
}

export type AnalysisStatus =
  | { state: 'running' }
  | { state: 'done'; result: AnalysisResult }
  /** `interrupted`: the project was saved while the analysis was still running. */
  | { state: 'failed'; reason: 'start' | 'python' | 'result' | 'interrupted'; message: string }

/** Run an analysis in the engine its command uses: Rust once it has moved there, Python until then. */
export function runIn(engine: Pick<Engine, 'run' | 'runRust'>, run: Pick<AnalysisRun, 'script' | 'rust'>): Promise<PythonOutcome> {
  return run.rust ? engine.runRust(run.rust) : engine.run(run.script)
}

/** How a run that finished stands: done with its result, or failed if the script returned something else. */
export function finishedStatus(run: Pick<AnalysisRun, 'read'>, value: unknown): AnalysisStatus {
  const result = run.read(value)
  return result ? { state: 'done', result } : { state: 'failed', reason: 'result', message: '' }
}

/** What every analysis dialog receives. */
export interface AnalysisProps {
  title: string
  worksheet: Worksheet
  regional: Regional
  /** The worksheet selection when the dialog was opened, to start from. */
  selection: Range
  onRun: (run: AnalysisRun) => void
  onClose: () => void
}
