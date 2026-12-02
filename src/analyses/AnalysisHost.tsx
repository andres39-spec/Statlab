import type { ComponentType } from 'react'
import type { CommandId } from '../app/menus'
import { DescriptiveDialog } from './DescriptiveDialog'
import type { AnalysisProps } from './types'

/** The Stat and Graph commands that open an analysis dialog, and the dialog each opens. */
const ANALYSES = {
  'stat.basic.descriptive': DescriptiveDialog,
} satisfies Partial<Record<CommandId, ComponentType<AnalysisProps>>>

export type AnalysisId = keyof typeof ANALYSES

/** Shows one analysis dialog. The app loads this module, and the dialogs with it, on first use. */
export function AnalysisHost({ id, ...props }: AnalysisProps & { id: AnalysisId }) {
  const Analysis: ComponentType<AnalysisProps> = ANALYSES[id]
  return <Analysis {...props} />
}
