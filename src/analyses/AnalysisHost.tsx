import type { ComponentType } from 'react'
import { DescriptiveDialog } from './DescriptiveDialog'
import { GraphicalSummaryDialog } from './GraphicalSummaryDialog'
import { NormalityDialog } from './NormalityDialog'
import type { AnalysisId, AnalysisProps } from './types'

/** The dialog each analysis opens. */
const ANALYSES: Record<AnalysisId, ComponentType<AnalysisProps>> = {
  'stat.basic.descriptive': DescriptiveDialog,
  'stat.basic.graphical-summary': GraphicalSummaryDialog,
  'stat.basic.normality': NormalityDialog,
}

export type { AnalysisId }

/** Shows one analysis dialog. The app loads this module, and the dialogs with it, on first use. */
export function AnalysisHost({ id, ...props }: AnalysisProps & { id: AnalysisId }) {
  const Analysis: ComponentType<AnalysisProps> = ANALYSES[id]
  return <Analysis {...props} />
}
