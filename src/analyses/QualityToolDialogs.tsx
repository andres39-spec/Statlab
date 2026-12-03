// Stat › Quality Tools: the dialogs of the run chart, Pareto chart, cause-and-effect diagram and
// chunky-data check.
import { useState } from 'react'
import { parseNumber } from '../data/parse'
import type { Range, Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { dialogs } from '../i18n/dialogStrings'
import { usedColumns } from '../tools/columns'
import { ColumnList, ColumnSelect, Empty, Field, ToolDialog } from '../tools/ToolDialog'
import { causeEffectScript, DEFAULT_BRANCHES, readCauseEffect, type CauseEffectBranchSetting } from './causeEffect'
import { chunkyScript, readChunky } from './chunky'
import type { SubgroupSpec } from './controlData'
import { variableName } from './descriptive'
import { initialColumns, numericColumns } from './dialogColumns'
import { paretoScript, readPareto } from './pareto'
import { readRunChart, runChartScript, type RunChartPlot } from './runChart'
import type { AnalysisProps } from './types'

/** Branches a cause-and-effect diagram can have. */
const MOST_BRANCHES = 12

/** A whole number from `min` up, or null. */
function wholeNumber(text: string, min: number): number | null {
  const value = Number(text.trim())
  return text.trim() !== '' && Number.isInteger(value) && value >= min ? value : null
}

/** The data of a run chart or chunky-data check: columns, and how they form subgroups (single values by default). */
function useSubgroupChoice(worksheet: Worksheet, selection: Range) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [layout, setLayout] = useState<'column' | 'rows'>('column')
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [sizeMode, setSizeMode] = useState<'number' | 'column'>('number')
  const [sizeText, setSizeText] = useState('1')
  const [sizeColumn, setSizeColumn] = useState(-1)
  const sizeNumber = wholeNumber(sizeText, 1)
  const others = usedColumns(worksheet).filter((index) => !chosen.includes(index))
  const subgroup: SubgroupSpec = sizeMode === 'column' && sizeColumn >= 0 ? { kind: 'column', column: sizeColumn } : { kind: 'number', value: sizeNumber ?? 1 }
  const ok = layout === 'rows' ? chosen.length >= 2 : chosen.length > 0 && (sizeMode === 'number' ? sizeNumber !== null : sizeColumn >= 0)
  const grouped = layout === 'rows' || sizeMode === 'column' || (sizeNumber ?? 1) > 1

  const fields = (name: string) => (
    <>
      <fieldset className="field field--radios">
        <legend className="field__label">{t(dialogs.ccLayout)}</legend>
        <label>
          <input type="radio" name={`${name}-layout`} checked={layout === 'column'} onChange={() => setLayout('column')} />
          {t(dialogs.ccLayoutColumn)}
        </label>
        <label>
          <input type="radio" name={`${name}-layout`} checked={layout === 'rows'} onChange={() => setLayout('rows')} />
          {t(dialogs.ccLayoutRows)}
        </label>
      </fieldset>
      <ColumnList label={t(layout === 'rows' ? dialogs.ccRowColumns : dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
      {layout === 'column' && (
        <fieldset className="field field--radios">
          <legend className="field__label">{t(dialogs.ccSubgroups)}</legend>
          <label>
            <input type="radio" name={`${name}-size`} checked={sizeMode === 'number'} onChange={() => setSizeMode('number')} />
            {t(dialogs.ccSubgroupSize)}
          </label>
          {sizeMode === 'number' && (
            <Field
              label={t(dialogs.ccSubgroupSize)}
              hint={sizeNumber === null ? t(dialogs.ccSizeInvalid, { min: '1' }) : t(dialogs.capSubgroupSizeHint)}
              className={`field--nested${sizeNumber === null ? ' field--error' : ''}`}
            >
              {(id, describedBy) => (
                <input id={id} inputMode="numeric" aria-describedby={describedBy} aria-invalid={sizeNumber === null ? true : undefined} value={sizeText} onChange={(event) => setSizeText(event.target.value)} />
              )}
            </Field>
          )}
          <label>
            <input type="radio" name={`${name}-size`} checked={sizeMode === 'column'} onChange={() => setSizeMode('column')} />
            {t(dialogs.ccSubgroupIds)}
          </label>
          {sizeMode === 'column' && (
            <div className="field--nested">
              <ColumnSelect label={t(dialogs.ccIdColumn)} worksheet={worksheet} columns={others} value={sizeColumn} onChange={setSizeColumn} allowNone hint={t(dialogs.ccIdColumnHint)} />
            </div>
          )}
        </fieldset>
      )}
    </>
  )
  return { numeric, layout, chosen, subgroup, ok, grouped, fields }
}

export function RunChartDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const data = useSubgroupChoice(worksheet, selection)
  const [plot, setPlot] = useState<RunChartPlot>('mean')
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={data.ok}
      onSubmit={() => {
        const { script, meta } = runChartScript(worksheet, { layout: data.layout, columns: data.chosen, subgroup: data.subgroup, plot }, regional)
        onRun({ script, fileName: 'run_chart.py', read: (value) => readRunChart(value, meta) })
      }}
    >
      {data.numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          {data.fields('rc')}
          {data.grouped && (
            <fieldset className="field field--radios">
              <legend className="field__label">{t(dialogs.qtPlot)}</legend>
              <label>
                <input type="radio" name="rc-plot" checked={plot === 'mean'} onChange={() => setPlot('mean')} />
                {t(dialogs.qtPlotMean)}
              </label>
              <label>
                <input type="radio" name="rc-plot" checked={plot === 'median'} onChange={() => setPlot('median')} />
                {t(dialogs.qtPlotMedian)}
              </label>
            </fieldset>
          )}
        </>
      )}
    </ToolDialog>
  )
}

export function ChunkyDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const data = useSubgroupChoice(worksheet, selection)
  const [incrementText, setIncrementText] = useState('')
  const typed = incrementText.trim() !== ''
  const increment = typed ? parseNumber(incrementText, regional.decimal) : null
  const incrementOk = !typed || (increment !== null && increment > 0)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={data.ok && incrementOk}
      onSubmit={() => {
        const { script, meta } = chunkyScript(worksheet, { layout: data.layout, columns: data.chosen, subgroup: data.subgroup, increment: typed ? increment : null }, regional)
        onRun({ script, fileName: 'chunky_data_check.py', read: (value) => readChunky(value, meta) })
      }}
    >
      {data.numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          {data.fields('ck')}
          <Field label={t(dialogs.qtIncrement)} hint={incrementOk ? t(dialogs.qtIncrementHint) : t(dialogs.qtIncrementInvalid)} className={incrementOk ? '' : 'field--error'}>
            {(id, describedBy) => (
              <input id={id} inputMode="decimal" aria-describedby={describedBy} aria-invalid={incrementOk ? undefined : true} value={incrementText} onChange={(event) => setIncrementText(event.target.value)} />
            )}
          </Field>
        </>
      )}
    </ToolDialog>
  )
}

export function ParetoDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const used = usedColumns(worksheet)
  const numeric = used.filter((index) => worksheet.columns[index]?.type === 'numeric')
  // The categories: a text column in the selection, or the first text column, or the selected column.
  const [defects, setDefects] = useState(() => {
    const selected = used.filter((index) => index >= selection.left && index <= selection.right)
    const text = (list: number[]) => list.find((index) => worksheet.columns[index]?.type === 'text')
    return text(selected) ?? text(used) ?? selected[0] ?? used[0] ?? -1
  })
  const [frequencies, setFrequencies] = useState(-1)
  const [by, setBy] = useState(-1)
  const [combine, setCombine] = useState(true)
  const [combineText, setCombineText] = useState('95')
  const percent = parseNumber(combineText, regional.decimal)
  const combineOk = !combine || (percent !== null && percent > 0 && percent < 100)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={defects >= 0 && combineOk}
      onSubmit={() => {
        const { script, meta } = paretoScript(worksheet, { defects, frequencies, by, combine: combine ? percent : null }, regional)
        onRun({ script, fileName: 'pareto_chart.py', read: (value) => readPareto(value, meta) })
      }}
    >
      {used.length === 0 ? (
        <Empty text={t(dialogs.qtNoColumns)} />
      ) : (
        <>
          <ColumnSelect label={t(dialogs.qtDefects)} worksheet={worksheet} columns={used} value={defects} onChange={setDefects} allowNone hint={t(dialogs.qtDefectsHint)} />
          <ColumnSelect label={t(dialogs.qtFrequencies)} worksheet={worksheet} columns={numeric.filter((index) => index !== defects)} value={frequencies} onChange={setFrequencies} allowNone hint={t(dialogs.qtFrequenciesHint)} />
          <ColumnSelect label={t(dialogs.qtBy)} worksheet={worksheet} columns={used.filter((index) => index !== defects && index !== frequencies)} value={by} onChange={setBy} allowNone hint={t(dialogs.qtByHint)} />
          <fieldset className="field field--radios">
            <label>
              <input type="checkbox" checked={combine} onChange={(event) => setCombine(event.target.checked)} />
              {t(dialogs.qtCombine)}
            </label>
            {combine && (
              <Field label={t(dialogs.qtCombineAfter)} hint={combineOk ? t(dialogs.qtCombineHint) : t(dialogs.qtCombineInvalid)} className={`field--nested${combineOk ? '' : ' field--error'}`}>
                {(id, describedBy) => (
                  <input id={id} inputMode="decimal" aria-describedby={describedBy} aria-invalid={combineOk ? undefined : true} value={combineText} onChange={(event) => setCombineText(event.target.value)} />
                )}
              </Field>
            )}
          </fieldset>
        </>
      )}
    </ToolDialog>
  )
}

/** The branches a diagram starts with: the selected columns, when several are selected, or the usual six. */
function initialBranches(worksheet: Worksheet, selection: Range, lang: 'en' | 'es'): CauseEffectBranchSetting[] {
  const selected = usedColumns(worksheet).filter((index) => index >= selection.left && index <= selection.right)
  if (selected.length >= 2) return selected.slice(0, MOST_BRANCHES).map((column) => ({ label: variableName(worksheet, column), column }))
  return DEFAULT_BRANCHES[lang].map((label) => ({ label, column: -1 }))
}

export function CauseEffectDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t, lang } = useI18n()
  const used = usedColumns(worksheet)
  const [effect, setEffect] = useState('')
  const [branches, setBranches] = useState(() => initialBranches(worksheet, selection, lang))
  const [dropEmpty, setDropEmpty] = useState(false)
  const update = (k: number, change: Partial<CauseEffectBranchSetting>) => setBranches(branches.map((branch, j) => (j === k ? { ...branch, ...change } : branch)))
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={effect.trim() !== '' || branches.some((branch) => branch.label.trim() !== '' || branch.column >= 0)}
      onSubmit={() => {
        const { script } = causeEffectScript(worksheet, { effect, branches, dropEmpty }, regional)
        onRun({ script, fileName: 'cause_and_effect.py', read: readCauseEffect })
      }}
    >
      <Field label={t(dialogs.qtEffect)} hint={t(dialogs.qtEffectHint)}>
        {(id, describedBy) => <input id={id} aria-describedby={describedBy} value={effect} onChange={(event) => setEffect(event.target.value)} />}
      </Field>
      <fieldset className="field field--radios">
        <legend className="field__label">{t(dialogs.qtBranches)}</legend>
        <span className="field__hint">{t(dialogs.qtBranchesHint)}</span>
        {branches.map((branch, k) => (
          <div className="tool__row" key={k}>
            <Field label={t(dialogs.qtBranchName, { n: String(k + 1) })}>{(id) => <input id={id} value={branch.label} onChange={(event) => update(k, { label: event.target.value })} />}</Field>
            <ColumnSelect label={t(dialogs.qtBranchColumn, { n: String(k + 1) })} worksheet={worksheet} columns={used} value={branch.column} onChange={(column) => update(k, { column })} allowNone />
          </div>
        ))}
      </fieldset>
      {branches.length < MOST_BRANCHES && (
        <button type="button" className="button" onClick={() => setBranches([...branches, { label: '', column: -1 }])}>
          {t(dialogs.qtAddBranch)}
        </button>
      )}
      <label className="field field--check">
        <input type="checkbox" checked={dropEmpty} onChange={(event) => setDropEmpty(event.target.checked)} />
        <span>{t(dialogs.qtDropEmpty)}</span>
      </label>
    </ToolDialog>
  )
}
