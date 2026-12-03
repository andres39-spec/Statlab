// Stat › Quality Tools › Capability analysis: one dialog for the normal capability analysis and the
// capability summary, which adds the tests for special causes on its control charts.
import { useState } from 'react'
import { parseNumber } from '../data/parse'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { usedColumns } from '../tools/columns'
import { ColumnList, ColumnSelect, Empty, Field, ToolDialog } from '../tools/ToolDialog'
import {
  capabilityScript,
  INDIVIDUAL_METHODS,
  readCapability,
  SUBGROUP_METHODS,
  type CapabilityAnalysis,
  type CapabilitySettings,
  type IndividualMethod,
  type SubgroupMethod,
} from './capability'
import { DEFAULT_TESTS } from './controlChartResult'
import { initialColumns, numericColumns } from './dialogColumns'
import type { AnalysisProps } from './types'

const TEST_TEXT: Record<number, Localized> = { 1: ui.ccTest1, 2: ui.ccTest2, 3: ui.ccTest3, 4: ui.ccTest4, 5: ui.ccTest5, 6: ui.ccTest6, 7: ui.ccTest7, 8: ui.ccTest8 }
const SUBGROUP_TEXT: Record<SubgroupMethod, Localized> = { pooled: ui.ccSigmaPooled, rbar: ui.ccSigmaRbar, sbar: ui.ccSigmaSbar }
const INDIVIDUAL_TEXT: Record<IndividualMethod, Localized> = { 'average-mr': ui.capAverageMr, 'median-mr': ui.capMedianMr, mssd: ui.capMssd }
const FILE_NAMES: Record<CapabilityAnalysis, string> = { normal: 'capability_analysis.py', summary: 'capability_summary.py' }

/** A whole number from `min` up, or null. */
function wholeNumber(text: string, min: number): number | null {
  const value = Number(text.trim())
  return text.trim() !== '' && Number.isInteger(value) && value >= min ? value : null
}

function CapabilityDialog({ analysis, title, worksheet, selection, regional, onRun, onClose }: AnalysisProps & { analysis: CapabilityAnalysis }) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [layout, setLayout] = useState<'column' | 'rows'>('column')
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection).slice(0, 1))
  const [sizeMode, setSizeMode] = useState<'number' | 'column'>('number')
  const [sizeText, setSizeText] = useState('')
  const [sizeColumn, setSizeColumn] = useState(-1)
  const [lslText, setLslText] = useState('')
  const [uslText, setUslText] = useState('')
  const [targetText, setTargetText] = useState('')
  const [subgroupMethod, setSubgroupMethod] = useState<SubgroupMethod>('pooled')
  const [individualMethod, setIndividualMethod] = useState<IndividualMethod>('average-mr')
  const [unbiased, setUnbiased] = useState(true)
  const [meanText, setMeanText] = useState('')
  const [sigmaText, setSigmaText] = useState('')
  const [toleranceText, setToleranceText] = useState('6')
  const [intervals, setIntervals] = useState(false)
  const [levelText, setLevelText] = useState('95')
  const [sides, setSides] = useState<'two' | 'lower'>('two')
  const [zValues, setZValues] = useState(false)
  const [tests, setTests] = useState<number[]>([...DEFAULT_TESTS])

  /** A number field: empty is null; anything else must read as a number that passes `check`. */
  const number = (text: string, check?: (value: number) => Localized | null): { value: number | null; error: string | null } => {
    if (text.trim() === '') return { value: null, error: null }
    const value = parseNumber(text, regional.decimal)
    if (value === null) return { value: null, error: t(ui.capNumberInvalid) }
    const problem = check?.(value)
    return problem ? { value: null, error: t(problem) } : { value, error: null }
  }
  const lsl = number(lslText)
  const usl = number(uslText)
  const target = number(targetText)
  const mean = number(meanText)
  const sigma = number(sigmaText, (value) => (value > 0 ? null : ui.ccKnownPositive))
  const tolerance = number(toleranceText, (value) => (value > 0 ? null : ui.ccKnownPositive))
  const level = number(levelText, (value) => (value >= 50 && value <= 99.9 ? null : ui.capLevelInvalid))
  const specError =
    lsl.error || usl.error ? null : lsl.value === null && usl.value === null ? t(ui.capSpecMissing) : lsl.value !== null && usl.value !== null && lsl.value >= usl.value ? t(ui.capSpecOrder) : null

  const others = usedColumns(worksheet).filter((index) => !chosen.includes(index))
  const sizeNumber = wholeNumber(sizeText, 1)
  const sizeOk = layout === 'rows' || (sizeMode === 'number' ? sizeNumber !== null : sizeColumn >= 0)
  const columnsOk = layout === 'rows' ? chosen.length >= 2 : chosen.length === 1
  const fieldsOk = [lsl, usl, target, mean, sigma].every((field) => !field.error) && tolerance.value !== null && (!intervals || level.value !== null)
  const canSubmit = columnsOk && sizeOk && fieldsOk && specError === null

  const numberField = (label: Localized, value: string, onChange: (text: string) => void, error: string | null, hint?: Localized) => (
    <Field label={t(label)} hint={error ?? (hint ? t(hint) : undefined)} className={error ? 'field--error' : ''}>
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
        const settings: CapabilitySettings = {
          analysis,
          layout,
          columns: chosen,
          subgroup: sizeMode === 'column' && sizeColumn >= 0 ? { kind: 'column', column: sizeColumn } : { kind: 'number', value: sizeNumber ?? 1 },
          lsl: lsl.value,
          usl: usl.value,
          target: target.value,
          subgroupMethod,
          individualMethod,
          unbiased,
          historical: { mean: mean.value, sigma: sigma.value },
          tolerance: tolerance.value ?? 6,
          confidence: intervals && level.value !== null ? { level: level.value / 100, sides } : null,
          zValues,
          tests: analysis === 'summary' ? tests : [],
        }
        const { script, meta } = capabilityScript(worksheet, settings, regional)
        onRun({ script, fileName: FILE_NAMES[analysis], read: (value) => readCapability(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(ui.analysisNoNumeric)} />
      ) : (
        <>
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.ccLayout)}</legend>
            <label>
              <input type="radio" name="cap-layout" checked={layout === 'column'} onChange={() => {
                  setLayout('column')
                  setChosen(chosen.slice(0, 1))
                }} />
              {t(ui.ccLayoutColumn)}
            </label>
            <label>
              <input type="radio" name="cap-layout" checked={layout === 'rows'} onChange={() => setLayout('rows')} />
              {t(ui.ccLayoutRows)}
            </label>
          </fieldset>
          {layout === 'rows' ? (
            <ColumnList label={t(ui.ccRowColumns)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          ) : (
            <>
              <ColumnSelect label={t(ui.capVariable)} worksheet={worksheet} columns={numeric} value={chosen[0] ?? -1} onChange={(column) => setChosen(column >= 0 ? [column] : [])} allowNone />
              <fieldset className="field field--radios">
                <legend className="field__label">{t(ui.ccSubgroups)}</legend>
                <label>
                  <input type="radio" name="cap-size" checked={sizeMode === 'number'} onChange={() => setSizeMode('number')} />
                  {t(ui.ccSubgroupSize)}
                </label>
                {sizeMode === 'number' && (
                  <Field label={t(ui.ccSubgroupSize)} hint={sizeText.trim() !== '' && sizeNumber === null ? t(ui.ccSizeInvalid, { min: '1' }) : t(ui.capSubgroupSizeHint)} className="field--nested">
                    {(id, describedBy) => <input id={id} inputMode="numeric" aria-describedby={describedBy} value={sizeText} onChange={(event) => setSizeText(event.target.value)} />}
                  </Field>
                )}
                <label>
                  <input type="radio" name="cap-size" checked={sizeMode === 'column'} onChange={() => setSizeMode('column')} />
                  {t(ui.ccSubgroupIds)}
                </label>
                {sizeMode === 'column' && (
                  <div className="field--nested">
                    <ColumnSelect label={t(ui.ccIdColumn)} worksheet={worksheet} columns={others} value={sizeColumn} onChange={setSizeColumn} allowNone hint={t(ui.ccIdColumnHint)} />
                  </div>
                )}
              </fieldset>
            </>
          )}
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.capSpecsField)}</legend>
            {numberField(ui.capLslField, lslText, setLslText, lsl.error ?? specError, ui.capSpecHint)}
            {numberField(ui.capUslField, uslText, setUslText, usl.error, ui.capSpecHint)}
            {numberField(ui.capTargetField, targetText, setTargetText, target.error, ui.capTargetHint)}
          </fieldset>
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.capMethods)}</legend>
            <Field label={t(ui.capSubgroupMethod)}>
              {(id) => (
                <select id={id} value={subgroupMethod} onChange={(event) => setSubgroupMethod(event.target.value as SubgroupMethod)}>
                  {SUBGROUP_METHODS.map((method) => (
                    <option key={method} value={method}>
                      {t(SUBGROUP_TEXT[method])}
                    </option>
                  ))}
                </select>
              )}
            </Field>
            <Field label={t(ui.capIndividualMethod)}>
              {(id) => (
                <select id={id} value={individualMethod} onChange={(event) => setIndividualMethod(event.target.value as IndividualMethod)}>
                  {INDIVIDUAL_METHODS.map((method) => (
                    <option key={method} value={method}>
                      {t(INDIVIDUAL_TEXT[method])}
                    </option>
                  ))}
                </select>
              )}
            </Field>
            <label>
              <input type="checkbox" checked={unbiased} onChange={(event) => setUnbiased(event.target.checked)} />
              {t(ui.capUnbiased)}
            </label>
          </fieldset>
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.capHistoricalField)}</legend>
            {numberField(ui.ccKnownMean, meanText, setMeanText, mean.error)}
            {numberField(ui.ccKnownSigma, sigmaText, setSigmaText, sigma.error, ui.capHistoricalHint)}
          </fieldset>
          {numberField(ui.capTolerance, toleranceText, setToleranceText, tolerance.error ?? (toleranceText.trim() === '' ? t(ui.capNumberInvalid) : null), ui.capToleranceHint)}
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.capAlsoShow)}</legend>
            <label>
              <input type="checkbox" checked={intervals} onChange={(event) => setIntervals(event.target.checked)} />
              {t(ui.capConfidence)}
            </label>
            {intervals && (
              <div className="field--nested">
                {numberField(ui.capLevel, levelText, setLevelText, level.error ?? (levelText.trim() === '' ? t(ui.capLevelInvalid) : null))}
                <Field label={t(ui.capSides)}>
                  {(id) => (
                    <select id={id} value={sides} onChange={(event) => setSides(event.target.value as 'two' | 'lower')}>
                      <option value="two">{t(ui.capTwoSided)}</option>
                      <option value="lower">{t(ui.capLowerBoundField)}</option>
                    </select>
                  )}
                </Field>
              </div>
            )}
            <label>
              <input type="checkbox" checked={zValues} onChange={(event) => setZValues(event.target.checked)} />
              {t(ui.capZValues)}
            </label>
          </fieldset>
          {analysis === 'summary' && (
            <fieldset className="field field--radios">
              <legend className="field__label">{t(ui.ccTestsLegend)}</legend>
              {[1, 2, 3, 4, 5, 6, 7, 8].map((test) => (
                <label key={test}>
                  <input
                    type="checkbox"
                    checked={tests.includes(test)}
                    onChange={(event) => setTests(event.target.checked ? [...tests, test].sort((a, b) => a - b) : tests.filter((other) => other !== test))}
                  />
                  {`${t(ui.ccTestNumber, { test: String(test) })}: ${t(TEST_TEXT[test])}`}
                </label>
              ))}
              <span className="field__hint">{t(ui.capTestsHint)}</span>
            </fieldset>
          )}
        </>
      )}
    </ToolDialog>
  )
}

export const CapabilityNormalDialog = (props: AnalysisProps) => <CapabilityDialog analysis="normal" {...props} />
export const CapabilitySummaryDialog = (props: AnalysisProps) => <CapabilityDialog analysis="summary" {...props} />
