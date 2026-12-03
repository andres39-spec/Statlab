// The Graph menu's dialogs: Histogram, Boxplot, Individual value plot, Time series plot, Dotplot and
// Interval plot.
import { useId, useState } from 'react'
import { parseNumber } from '../data/parse'
import { useI18n } from '../i18n/context'
import { dialogs } from '../i18n/dialogStrings'
import { ui } from '../i18n/strings'
import { usedColumns } from '../tools/columns'
import { ColumnList, ColumnSelect, Empty, Field, ToolDialog } from '../tools/ToolDialog'
import { variableName } from './descriptive'
import { groupedScript, histogramScript, MAX_BOXES, readGrouped, readHistogram, readTimeSeries, timeSeriesScript } from './graphs'
import type { GroupedKind } from './graphsResult'
import { dotplotScript, intervalScript, MAX_ROWS, readDotplot, readInterval } from './spreadGraphs'
import type { IntervalBars } from './spreadGraphsResult'
import type { AnalysisProps } from './types'
import { groupCount, initialColumns, numericColumns } from './dialogColumns'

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
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <Check label={t(dialogs.graphFitNormal)} checked={fit} onChange={setFit} />
        </>
      )}
    </ToolDialog>
  )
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
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <ColumnSelect
            label={t(dialogs.graphGroups)}
            worksheet={worksheet}
            columns={usedColumns(worksheet).filter((index) => !chosen.includes(index))}
            value={group}
            onChange={setGroup}
            allowNone
            hint={tooMany ? t(dialogs.graphTooManyGroups, { name: variableName(worksheet, group), count: String(groups), max: String(MAX_BOXES) }) : t(dialogs.graphGroupsHint)}
          />
          <Check label={t(dialogs.graphShowMean)} checked={showMean} onChange={setShowMean} />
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
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(ui.graphSeries)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <ColumnSelect
            label={t(dialogs.graphStamp)}
            worksheet={worksheet}
            columns={usedColumns(worksheet).filter((index) => !chosen.includes(index))}
            value={stamp}
            onChange={setStamp}
            allowNone
            hint={t(dialogs.graphStampHint)}
          />
          {chosen.length > 1 && <Check label={t(dialogs.graphOverlay)} checked={overlay} onChange={setOverlay} />}
        </>
      )}
    </ToolDialog>
  )
}

/** The group column picker of the dotplot and interval plot, with its limit. */
function GroupPicker({ worksheet, chosen, group, onChange }: { worksheet: AnalysisProps['worksheet']; chosen: readonly number[]; group: number; onChange: (group: number) => void }) {
  const { t } = useI18n()
  const groups = groupCount(worksheet, group)
  return (
    <ColumnSelect
      label={t(dialogs.graphGroups)}
      worksheet={worksheet}
      columns={usedColumns(worksheet).filter((index) => !chosen.includes(index))}
      value={group}
      onChange={onChange}
      allowNone
      hint={groups > MAX_ROWS ? t(dialogs.graphTooManyGroups, { name: variableName(worksheet, group), count: String(groups), max: String(MAX_ROWS) }) : t(dialogs.graphGroupsHint)}
    />
  )
}

/** Graph › Dotplot: numeric columns as stacks of dots, optionally split by a group column. */
export function DotplotDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [group, setGroup] = useState(-1)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0 && groupCount(worksheet, group) <= MAX_ROWS}
      onSubmit={() => {
        const { script, meta } = dotplotScript(worksheet, chosen, group, regional)
        onRun({ script, fileName: 'dotplot.py', read: (value) => readDotplot(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <GroupPicker worksheet={worksheet} chosen={chosen} group={group} onChange={setGroup} />
        </>
      )}
    </ToolDialog>
  )
}

/** Graph › Interval plot: each mean with a confidence interval or ±1 standard error, optionally by group. */
export function IntervalPlotDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [group, setGroup] = useState(-1)
  const [bars, setBars] = useState<IntervalBars>('ci')
  const [levelText, setLevelText] = useState('95')
  const [pooled, setPooled] = useState(false)
  const [showData, setShowData] = useState(false)
  const pooledHint = useId()
  const level = parseNumber(levelText, regional.decimal)
  const levelOk = bars === 'se' || (level !== null && level >= 50 && level <= 99.9)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0 && levelOk && groupCount(worksheet, group) <= MAX_ROWS}
      onSubmit={() => {
        const { script, meta } = intervalScript(worksheet, chosen, group, { bars, level: level ?? 95, pooled, showData }, regional)
        onRun({ script, fileName: 'interval_plot.py', read: (value) => readInterval(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <GroupPicker worksheet={worksheet} chosen={chosen} group={group} onChange={setGroup} />
          <fieldset className="field field--radios">
            <legend className="field__label">{t(dialogs.graphBars)}</legend>
            <label>
              <input type="radio" name="ip-bars" checked={bars === 'ci'} onChange={() => setBars('ci')} />
              {t(dialogs.graphBarsCi)}
            </label>
            {bars === 'ci' && (
              <Field label={t(dialogs.capLevel)} hint={levelOk ? undefined : t(dialogs.capLevelInvalid)} className={`field--nested${levelOk ? '' : ' field--error'}`}>
                {(id, describedBy) => (
                  <input id={id} inputMode="decimal" aria-describedby={describedBy} aria-invalid={!levelOk || undefined} value={levelText} onChange={(event) => setLevelText(event.target.value)} />
                )}
              </Field>
            )}
            <label>
              <input type="radio" name="ip-bars" checked={bars === 'se'} onChange={() => setBars('se')} />
              {t(dialogs.graphBarsSe)}
            </label>
          </fieldset>
          {group >= 0 && (
            <label className="field field--check field--check-hint">
              <input type="checkbox" checked={pooled} onChange={(event) => setPooled(event.target.checked)} aria-describedby={pooledHint} />
              <span>
                {t(dialogs.graphPooled)}
                <span id={pooledHint} className="field__hint">
                  {t(dialogs.graphPooledHint)}
                </span>
              </span>
            </label>
          )}
          <Check label={t(dialogs.graphShowData)} checked={showData} onChange={setShowData} />
        </>
      )}
    </ToolDialog>
  )
}
