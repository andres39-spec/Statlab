import { useState } from 'react'
import { useI18n } from '../i18n/context'
import { dialogs } from '../i18n/dialogStrings'
import { ColumnList, Empty, ToolDialog } from '../tools/ToolDialog'
import { descriptiveScript, readDescriptive } from './descriptive'
import type { AnalysisProps } from './types'

/** Stat › Basic Statistics › Descriptive statistics: pick numeric columns, get the conventional default statistics. */
export function DescriptiveDialog({ title, worksheet, selection, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = worksheet.columns.flatMap((column, index) => (column.type === 'numeric' && column.values.length > 0 ? [index] : []))
  const selected = numeric.filter((index) => index >= selection.left && index <= selection.right)
  const [chosen, setChosen] = useState<number[]>(selected.length > 0 ? selected : numeric.length === 1 ? numeric : [])

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0}
      onSubmit={() => {
        const { script, variables } = descriptiveScript(worksheet, chosen)
        onRun({ script, fileName: 'descriptive_statistics.py', read: (value) => readDescriptive(value, variables) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <ColumnList label={t(dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
      )}
    </ToolDialog>
  )
}
