// The Graph menu's dialogs: Histogram, Boxplot, Individual value plot and Time series plot.
import { useState } from 'react'
import type { Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import { usedColumns } from '../tools/columns'
import { ColumnList, ColumnSelect, Empty, ToolDialog } from '../tools/ToolDialog'
import { variableName } from './descriptive'
import { groupedScript, histogramScript, MAX_BOXES, readGrouped, readHistogram, readTimeSeries, timeSeriesScript, type GroupedKind } from './graphs'
import type { AnalysisProps } from './types'

const numericColumns = (worksheet: Worksheet) => worksheet.columns.flatMap((column, index) => (column.type === 'numeric' && column.values.length > 0 ? [index] : []))

/** The numeric columns selected in the worksheet, or the only one there is. */
function initialColumns(numeric: number[], selection: AnalysisProps['selection']): number[] {
  const selected = numeric.filter((index) => index >= selection.left && index <= selection.right)
  return selected.length > 0 ? selected : numeric.length === 1 ? numeric : []
}

function Check({ label, checked, onChange }: { label: string; checked: boolean; onChange: (checked: boolean) => void }) {
  return (
    <label className="field field--check">
      <input type="checkbox" checked={checked} onChange={(event) => onChange(event.target.checked)} />
      <span>{label}</span>
    </label>
  )
}

/** Graph › Histogram: numeric columns, one histogram each, with or without a normal curve. */
export function HistogramDialog({ title, worksheet, selection, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [fit, setFit] = useState(false)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0}
      onSubmit={() => {
        const { script, meta } = histogramScript(worksheet, chosen, fit)
        onRun({ script, fileName: 'histogram.py', read: (value) => readHistogram(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(ui.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(ui.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <Check label={t(ui.graphFitNormal)} checked={fit} onChange={setFit} />
        </>
      )}
    </ToolDialog>
  )
}

/** How many groups a column splits the data into. */
function groupCount(worksheet: Worksheet, column: number): number {
  if (column < 0) return 0
  return new Set(worksheet.columns[column]?.values.filter((value) => value !== null)).size
}

/** Graph › Boxplot and Graph › Individual value plot: numeric columns, optionally split by a group column. */
function GroupedGraphDialog({ kind, title, worksheet, selection, regional, onRun, onClose }: AnalysisProps & { kind: GroupedKind }) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [group, setGroup] = useState(-1)
  const [showMean, setShowMean] = useState(false)
  const groups = groupCount(worksheet, group)
  const tooMany = groups > MAX_BOXES
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0 && !tooMany}
      onSubmit={() => {
        const { script, meta } = groupedScript(kind, worksheet, chosen, group, showMean, regional)
        onRun({ script, fileName: kind === 'boxplot' ? 'boxplot.py' : 'individual_value_plot.py', read: (value) => readGrouped(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(ui.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(ui.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <ColumnSelect
            label={t(ui.graphGroups)}
            worksheet={worksheet}
            columns={usedColumns(worksheet).filter((index) => !chosen.includes(index))}
            value={group}
            onChange={setGroup}
            allowNone
            hint={tooMany ? t(ui.graphTooManyGroups, { name: variableName(worksheet, group), count: String(groups), max: String(MAX_BOXES) }) : t(ui.graphGroupsHint)}
          />
          <Check label={t(ui.graphShowMean)} checked={showMean} onChange={setShowMean} />
        </>
      )}
    </ToolDialog>
  )
}

export const BoxplotDialog = (props: AnalysisProps) => <GroupedGraphDialog kind="boxplot" {...props} />
export const IndividualValueDialog = (props: AnalysisProps) => <GroupedGraphDialog kind="individual-value" {...props} />

/** Graph › Time series plot: numeric series in worksheet order, an optional stamp column, one graph or one each. */
export function TimeSeriesDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [stamp, setStamp] = useState(() => {
    // A date column is the usual time stamp; start with the first one.
    const dates = worksheet.columns.findIndex((column) => column.type === 'date' && column.values.length > 0)
    return dates
  })
  const [overlay, setOverlay] = useState(false)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0}
      onSubmit={() => {
        const { script, meta } = timeSeriesScript(worksheet, chosen, stamp, overlay, regional)
        onRun({ script, fileName: 'time_series_plot.py', read: (value) => readTimeSeries(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(ui.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(ui.graphSeries)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <ColumnSelect
            label={t(ui.graphStamp)}
            worksheet={worksheet}
            columns={usedColumns(worksheet).filter((index) => !chosen.includes(index))}
            value={stamp}
            onChange={setStamp}
            allowNone
            hint={t(ui.graphStampHint)}
          />
          {chosen.length > 1 && <Check label={t(ui.graphOverlay)} checked={overlay} onChange={setOverlay} />}
        </>
      )}
    </ToolDialog>
  )
}
