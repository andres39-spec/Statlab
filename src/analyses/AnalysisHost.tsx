import { useMemo, type ComponentType } from 'react'
import { formulaLink } from '../app/formulaLinks'
import { learnLink } from '../app/learnLinks'
import { useI18n } from '../i18n/context'
import { DialogHelpContext } from '../tools/dialogHelp'
import { CapabilityNormalDialog, CapabilitySummaryDialog } from './CapabilityDialogs'
import { BarChartDialog, PieChartDialog } from './CategoryGraphDialogs'
import { CDialog, IDialog, IMRDialog, MRDialog, NPDialog, PDialog, RDialog, SDialog, UDialog, XbarDialog, XbarRDialog, XbarSDialog } from './ControlChartDialogs'
import { DescriptiveDialog } from './DescriptiveDialog'
import { DistributionPlotDialog, ProbabilityPlotDialog } from './DistributionGraphDialogs'
import { BoxplotDialog, DotplotDialog, HistogramDialog, IndividualValueDialog, IntervalPlotDialog, TimeSeriesDialog } from './GraphDialogs'
import { GraphicalSummaryDialog } from './GraphicalSummaryDialog'
import { NormalityDialog } from './NormalityDialog'
import { BubblePlotDialog, MatrixPlotDialog, ScatterplotDialog } from './RelationGraphDialogs'
import { CauseEffectDialog, ChunkyDialog, ParetoDialog, RunChartDialog } from './QualityToolDialogs'
import type { AnalysisId, AnalysisProps } from './types'

/** The dialog each analysis opens. */
const ANALYSES: Record<AnalysisId, ComponentType<AnalysisProps>> = {
  'stat.basic.descriptive': DescriptiveDialog,
  'stat.basic.graphical-summary': GraphicalSummaryDialog,
  'stat.basic.normality': NormalityDialog,
  'graph.histogram': HistogramDialog,
  'graph.boxplot': BoxplotDialog,
  'graph.individual-value': IndividualValueDialog,
  'graph.time-series': TimeSeriesDialog,
  'graph.probability': ProbabilityPlotDialog,
  'graph.distribution': DistributionPlotDialog,
  'graph.dotplot': DotplotDialog,
  'graph.interval': IntervalPlotDialog,
  'graph.scatterplot': ScatterplotDialog,
  'graph.matrix': MatrixPlotDialog,
  'graph.bubble': BubblePlotDialog,
  'graph.bar': BarChartDialog,
  'graph.pie': PieChartDialog,
  'stat.control-charts.subgroups.xbar-r': XbarRDialog,
  'stat.control-charts.subgroups.xbar-s': XbarSDialog,
  'stat.control-charts.subgroups.xbar': XbarDialog,
  'stat.control-charts.subgroups.r': RDialog,
  'stat.control-charts.subgroups.s': SDialog,
  'stat.control-charts.individuals.i-mr': IMRDialog,
  'stat.control-charts.individuals.i': IDialog,
  'stat.control-charts.individuals.mr': MRDialog,
  'stat.control-charts.attributes.p': PDialog,
  'stat.control-charts.attributes.np': NPDialog,
  'stat.control-charts.attributes.c': CDialog,
  'stat.control-charts.attributes.u': UDialog,
  'stat.quality.run-chart': RunChartDialog,
  'stat.quality.pareto': ParetoDialog,
  'stat.quality.cause-effect': CauseEffectDialog,
  'stat.quality.chunky-data': ChunkyDialog,
  'stat.quality.capability.normal': CapabilityNormalDialog,
  'stat.quality.capability.summary': CapabilitySummaryDialog,
}

export type { AnalysisId }

/** Shows one analysis dialog, with links to learn about it. The app loads this module, and the dialogs with it, on first use. */
export function AnalysisHost({ id, ...props }: AnalysisProps & { id: AnalysisId }) {
  const { lang } = useI18n()
  const Analysis: ComponentType<AnalysisProps> = ANALYSES[id]
  const help = useMemo(() => ({ learn: learnLink(id, lang), formulas: formulaLink(id, lang) }), [id, lang])
  return (
    <DialogHelpContext.Provider value={help}>
      <Analysis {...props} />
    </DialogHelpContext.Provider>
  )
}
