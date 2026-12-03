import { useState } from 'react'
import { useI18n } from '../i18n/context'
import { dialogs } from '../i18n/dialogStrings'
import { ColumnList, Empty, Field, ToolDialog } from '../tools/ToolDialog'
import { CONFIDENCE_LEVELS, graphicalSummaryScript, readGraphicalSummary } from './graphicalSummary'
import type { AnalysisProps } from './types'

/** Stat › Basic Statistics › Graphical summary: numeric columns and the confidence level of the intervals. */
export function GraphicalSummaryDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = worksheet.columns.flatMap((column, index) => (column.type === 'numeric' && column.values.length > 0 ? [index] : []))
  const selected = numeric.filter((index) => index >= selection.left && index <= selection.right)
  const [chosen, setChosen] = useState<number[]>(selected.length > 0 ? selected : numeric.length === 1 ? numeric : [])
  const [confidence, setConfidence] = useState(0.95)
  // 95% where the region writes 0.5, 95 % where it writes 0,5.
  const percent = (level: number) => `${Math.round(level * 100)}${regional.decimal === ',' ? ' %' : '%'}`

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0}
      onSubmit={() => {
        const { script, meta } = graphicalSummaryScript(worksheet, chosen, confidence)
        onRun({ script, fileName: 'graphical_summary.py', read: (value) => readGraphicalSummary(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <Field label={t(dialogs.confidenceLevel)}>
            {(id) => (
              <select id={id} value={confidence} onChange={(event) => setConfidence(Number(event.target.value))}>
                {CONFIDENCE_LEVELS.map((level) => (
                  <option key={level} value={level}>
                    {percent(level)}
                  </option>
                ))}
              </select>
            )}
          </Field>
        </>
      )}
    </ToolDialog>
  )
}
