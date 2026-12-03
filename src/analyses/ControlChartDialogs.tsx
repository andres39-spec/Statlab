// Stat › Control Charts: one dialog for the twelve charts, showing the fields each one needs.
import { useState } from 'react'
import { parseNumber } from '../data/parse'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { dialogs } from '../i18n/dialogStrings'
import { ui } from '../i18n/strings'
import { usedColumns } from '../tools/columns'
import { ColumnList, ColumnSelect, Empty, Field, ToolDialog } from '../tools/ToolDialog'
import { DEFAULT_TESTS, defaultSigma, familyOf, PANELS, parseKnown, readControlChart, SIGMA_METHODS, stageCount, testsFor, controlChartScript, type ControlChartKind, type ControlChartSettings, type SigmaMethod } from './controlCharts'
import { initialColumns, numericColumns } from './dialogColumns'
import type { AnalysisProps } from './types'

const TEST_TEXT: Record<number, Localized> = { 1: ui.ccTest1, 2: ui.ccTest2, 3: ui.ccTest3, 4: ui.ccTest4, 5: ui.ccTest5, 6: ui.ccTest6, 7: ui.ccTest7, 8: ui.ccTest8 }
const SIGMA_TEXT: Record<SigmaMethod, Localized> = { rbar: dialogs.ccSigmaRbar, sbar: dialogs.ccSigmaSbar, pooled: dialogs.ccSigmaPooled }

const FILE_NAMES: Record<ControlChartKind, string> = {
  'xbar-r': 'xbar_r_chart.py',
  'xbar-s': 'xbar_s_chart.py',
  xbar: 'xbar_chart.py',
  r: 'r_chart.py',
  s: 's_chart.py',
  'i-mr': 'i_mr_chart.py',
  i: 'individuals_chart.py',
  mr: 'moving_range_chart.py',
  p: 'p_chart.py',
  np: 'np_chart.py',
  c: 'c_chart.py',
  u: 'u_chart.py',
}

const positive = (value: number | null) => (value !== null && value > 0 ? value : null)

/** A whole number from `min` up, or null. */
function wholeNumber(text: string, min: number): number | null {
  const value = Number(text.trim())
  return text.trim() !== '' && Number.isInteger(value) && value >= min ? value : null
}

function ControlChartDialog({ kind, title, worksheet, selection, regional, onRun, onClose }: AnalysisProps & { kind: ControlChartKind }) {
  const { t } = useI18n()
  const family = familyOf(kind)
  const numeric = numericColumns(worksheet)
  const [layout, setLayout] = useState<'column' | 'rows'>('column')
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [sizeMode, setSizeMode] = useState<'number' | 'column'>('number')
  const [sizeText, setSizeText] = useState('')
  const [sizeColumn, setSizeColumn] = useState(-1)
  const [stage, setStage] = useState(-1)
  const [sigma, setSigma] = useState<SigmaMethod>(defaultSigma(kind))
  const [meanText, setMeanText] = useState('')
  const [sigmaText, setSigmaText] = useState('')
  const available = [...new Set(PANELS[kind].flatMap(testsFor))].sort((a, b) => a - b)
  const [tests, setTests] = useState<number[]>(() => DEFAULT_TESTS.filter((test) => available.includes(test)))

  const panels = PANELS[kind]
  const takesMean = panels.some((panel) => panel !== 'r' && panel !== 's' && panel !== 'mr')
  const takesSigma = family !== 'attributes'
  const needsSizes = family === 'subgroups' ? layout === 'column' : kind === 'p' || kind === 'np' || kind === 'u'
  const others = usedColumns(worksheet).filter((index) => !chosen.includes(index))

  // The subgroup size: at least 2 values for a subgroup chart; a positive number for P, NP and U.
  const sizeNumber = family === 'subgroups' ? wholeNumber(sizeText, 2) : kind === 'u' ? positive(parseNumber(sizeText, regional.decimal)) : wholeNumber(sizeText, 1)
  const sizeOk = !needsSizes || (sizeMode === 'number' ? sizeNumber !== null : sizeColumn >= 0)
  const subgroup: ControlChartSettings['subgroup'] = sizeMode === 'column' && sizeColumn >= 0 ? { kind: 'column', column: sizeColumn } : { kind: 'number', value: sizeNumber ?? 1 }
  const draft: ControlChartSettings = { kind, columns: chosen, layout, subgroup, stage, tests, sigma, historical: { mean: [], sigma: [] } }
  const stages = stageCount(worksheet, draft, regional)

  /** A known-values field's values, or the reason they cannot be used. */
  const known = (text: string, check: (value: number) => Localized | null): { values: (number | null)[]; error: string | null } => {
    const values = parseKnown(text, regional.decimal)
    if (values === null) return { values: [], error: t(dialogs.ccKnownInvalid) }
    if (values.length > 1 && values.length !== stages) return { values: [], error: t(dialogs.ccKnownStages, { count: String(stages) }) }
    for (const value of values) {
      const problem = value === null ? null : check(value)
      if (problem) return { values: [], error: t(problem) }
    }
    return { values, error: null }
  }
  const mean = known(meanText, (value) => (kind === 'p' || kind === 'np' ? (value > 0 && value < 1 ? null : dialogs.ccKnownRange) : family === 'attributes' && !(value > 0) ? dialogs.ccKnownPositive : null))
  const sd = known(sigmaText, (value) => (value > 0 ? null : dialogs.ccKnownPositive))
  const columnsOk = layout === 'rows' && family === 'subgroups' ? chosen.length >= 2 : chosen.length > 0
  const canSubmit = columnsOk && sizeOk && !mean.error && !sd.error && tests.every((test) => available.includes(test))

  const meanLabel = kind === 'p' || kind === 'np' ? dialogs.ccKnownProportion : kind === 'c' ? dialogs.ccKnownCount : kind === 'u' ? dialogs.ccKnownCountU : dialogs.ccKnownMean
  const variablesLabel = family === 'attributes' ? (kind === 'p' || kind === 'np' ? dialogs.ccDefectives : dialogs.ccDefects) : layout === 'rows' && family === 'subgroups' ? dialogs.ccRowColumns : dialogs.analysisVariables

  const textField = (label: Localized, value: string, onChange: (text: string) => void, error: string | null, hint: Localized) => (
    <Field label={t(label)} hint={error ?? t(hint)} className={error ? 'field--error' : ''}>
      {(id, describedBy) => <input id={id} inputMode="decimal" aria-describedby={describedBy} aria-invalid={error ? true : undefined} value={value} onChange={(event) => onChange(event.target.value)} />}
    </Field>
  )

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={canSubmit}
      onSubmit={() => {
        const settings: ControlChartSettings = { ...draft, historical: { mean: takesMean ? mean.values : [], sigma: takesSigma ? sd.values : [] } }
        const { script, meta } = controlChartScript(worksheet, settings, regional)
        onRun({ script, fileName: FILE_NAMES[kind], read: (value) => readControlChart(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          {family === 'subgroups' && (
            <fieldset className="field field--radios">
              <legend className="field__label">{t(dialogs.ccLayout)}</legend>
              <label>
                <input type="radio" name="cc-layout" checked={layout === 'column'} onChange={() => setLayout('column')} />
                {t(dialogs.ccLayoutColumn)}
              </label>
              <label>
                <input type="radio" name="cc-layout" checked={layout === 'rows'} onChange={() => setLayout('rows')} />
                {t(dialogs.ccLayoutRows)}
              </label>
            </fieldset>
          )}
          <ColumnList label={t(variablesLabel)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          {needsSizes && (
            <fieldset className="field field--radios">
              <legend className="field__label">{t(family === 'subgroups' ? dialogs.ccSubgroups : dialogs.ccSizes)}</legend>
              <label>
                <input type="radio" name="cc-size" checked={sizeMode === 'number'} onChange={() => setSizeMode('number')} />
                {t(family === 'subgroups' ? dialogs.ccSubgroupSize : dialogs.ccSizesSame)}
              </label>
              {sizeMode === 'number' && (
                <Field
                  label={t(family === 'subgroups' ? dialogs.ccSubgroupSize : dialogs.ccSizes)}
                  hint={sizeText.trim() !== '' && sizeNumber === null ? t(dialogs.ccSizeInvalid, { min: family === 'subgroups' ? '2' : '1' }) : t(family === 'subgroups' ? dialogs.ccSubgroupSizeHint : kind === 'u' ? dialogs.ccSizesUHint : dialogs.ccSizes)}
                  className="field--nested"
                >
                  {(id, describedBy) => <input id={id} inputMode="numeric" aria-describedby={describedBy} value={sizeText} onChange={(event) => setSizeText(event.target.value)} />}
                </Field>
              )}
              <label>
                <input type="radio" name="cc-size" checked={sizeMode === 'column'} onChange={() => setSizeMode('column')} />
                {t(family === 'subgroups' ? dialogs.ccSubgroupIds : dialogs.ccSizesColumn)}
              </label>
              {sizeMode === 'column' && (
                <div className="field--nested">
                  <ColumnSelect
                    label={t(family === 'subgroups' ? dialogs.ccIdColumn : dialogs.ccSizes)}
                    worksheet={worksheet}
                    columns={family === 'subgroups' ? others : others.filter((index) => worksheet.columns[index]?.type === 'numeric')}
                    value={sizeColumn}
                    onChange={setSizeColumn}
                    allowNone
                    hint={family === 'subgroups' ? t(dialogs.ccIdColumnHint) : kind === 'u' ? t(dialogs.ccSizesUHint) : undefined}
                  />
                </div>
              )}
            </fieldset>
          )}
          {family === 'subgroups' && (
            <Field label={t(dialogs.ccSigmaMethod)}>
              {(id) => (
                <select id={id} value={sigma} onChange={(event) => setSigma(event.target.value as SigmaMethod)}>
                  {SIGMA_METHODS.map((method) => (
                    <option key={method} value={method}>
                      {t(SIGMA_TEXT[method])}
                    </option>
                  ))}
                </select>
              )}
            </Field>
          )}
          <ColumnSelect label={t(dialogs.ccStages)} worksheet={worksheet} columns={others} value={stage} onChange={setStage} allowNone hint={t(dialogs.ccStagesHint)} />
          <fieldset className="field field--radios">
            <legend className="field__label">{t(dialogs.ccKnown)}</legend>
            {takesMean && textField(meanLabel, meanText, setMeanText, meanText.trim() ? mean.error : null, dialogs.ccKnownHint)}
            {takesSigma && textField(dialogs.ccKnownSigma, sigmaText, setSigmaText, sigmaText.trim() ? sd.error : null, dialogs.ccKnownHint)}
          </fieldset>
          <fieldset className="field field--radios">
            <legend className="field__label">{t(dialogs.ccTestsLegend)}</legend>
            {available.map((test) => (
              <label key={test}>
                <input
                  type="checkbox"
                  checked={tests.includes(test)}
                  onChange={(event) => setTests(event.target.checked ? [...tests, test].sort((a, b) => a - b) : tests.filter((other) => other !== test))}
                />
                {`${t(ui.ccTestNumber, { test: String(test) })}: ${t(TEST_TEXT[test])}`}
              </label>
            ))}
            {available.length > 4 && panels.length > 1 && <span className="field__hint">{t(family === 'subgroups' ? dialogs.ccTestsSubgroupHint : dialogs.ccTestsIndividualsHint)}</span>}
          </fieldset>
        </>
      )}
    </ToolDialog>
  )
}

export const XbarRDialog = (props: AnalysisProps) => <ControlChartDialog kind="xbar-r" {...props} />
export const XbarSDialog = (props: AnalysisProps) => <ControlChartDialog kind="xbar-s" {...props} />
export const XbarDialog = (props: AnalysisProps) => <ControlChartDialog kind="xbar" {...props} />
export const RDialog = (props: AnalysisProps) => <ControlChartDialog kind="r" {...props} />
export const SDialog = (props: AnalysisProps) => <ControlChartDialog kind="s" {...props} />
export const IMRDialog = (props: AnalysisProps) => <ControlChartDialog kind="i-mr" {...props} />
export const IDialog = (props: AnalysisProps) => <ControlChartDialog kind="i" {...props} />
export const MRDialog = (props: AnalysisProps) => <ControlChartDialog kind="mr" {...props} />
export const PDialog = (props: AnalysisProps) => <ControlChartDialog kind="p" {...props} />
export const NPDialog = (props: AnalysisProps) => <ControlChartDialog kind="np" {...props} />
export const CDialog = (props: AnalysisProps) => <ControlChartDialog kind="c" {...props} />
export const UDialog = (props: AnalysisProps) => <ControlChartDialog kind="u" {...props} />
