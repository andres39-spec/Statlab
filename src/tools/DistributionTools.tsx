// Calc › Random data and Calc › Probability distributions: both start from a distribution and its parameters.
import { useMemo, useState } from 'react'
import { DISTRIBUTIONS } from '../data/distributionCatalog'
import { columnLabel, displayNumber } from '../data/format'
import { storeColumn } from '../data/operations'
import { parseNumber } from '../data/parse'
import { isSeed, MAX_SEED, newSeed } from '../data/random'
import type { Regional } from '../data/regional'
import { rowCount, usedColumnCount } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { describeDistributionAll } from '../i18n/distributionText'
import { LANGS, plural, translate, type Lang, type Localized } from '../i18n/i18n'
import { columnProbabilities, countAll, fillAll, MAX_RANDOM_VALUES, probabilityOf, randomColumns, readList, type ProbabilityMode } from './probability'
import { ui } from '../i18n/strings'
import { usedColumns } from './columns'
import { DistributionFields } from './DistributionFields'
import { readParameters, startState, type DistributionState } from './distributionState'
import { ColumnSelect, Field, ToolDialog, type ToolProps } from './ToolDialog'

const describe = (state: DistributionState, values: readonly number[], regional: Regional) =>
  describeDistributionAll(
    state.id,
    DISTRIBUTIONS[state.id].params.map((param) => param.id),
    values,
    (value) => displayNumber(value, regional),
  )

// ---- Calc › Random data ------------------------------------------------------------------

export function RandomDataTool({ title, worksheet, regional, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const [state, setState] = useState(() => startState('normal', regional))
  const [rowsText, setRowsText] = useState(() => String(rowCount(worksheet) || 100))
  const [columnsText, setColumnsText] = useState('1')
  const [name, setName] = useState('')
  const [seedText, setSeedText] = useState(() => String(newSeed()))

  const parameters = readParameters(state, regional, t)
  const whole = (text: string) => {
    const value = parseNumber(text, regional.decimal)
    return value !== null && Number.isInteger(value) && value >= 1 ? value : null
  }
  const [rows, columns] = [whole(rowsText), whole(columnsText)]
  const sizeOk = rows !== null && columns !== null && rows * columns <= MAX_RANDOM_VALUES
  const seed = parseNumber(seedText, regional.decimal)
  const seedOk = seed !== null && isSeed(seed)
  const valid = 'values' in parameters && sizeOk && seedOk ? { values: parameters.values, rows: rows!, columns: columns!, seed: seed! } : null

  // The first values of the first column: the same draws OK stores, since the column starts the sequence.
  // None for parameters too large to sample (randomValues refuses them).
  const firstColumn = valid ? randomColumns(state.id, valid.values, valid.seed, Math.min(valid.rows, 8), 1) : null
  const tooLarge = valid !== null && firstColumn === null
  const ready = tooLarge ? null : valid
  const first = firstColumn?.[0] ?? []
  const preview = first.map((value) => displayNumber(value, regional)).join(regional.decimal === ',' ? '; ' : ', ') + (ready && ready.rows > 8 ? ', …' : '')

  const problem =
    'problem' in parameters
      ? parameters.problem
      : !sizeOk
        ? t(ui.randomSizeInvalid, { max: new Intl.NumberFormat(lang).format(MAX_RANDOM_VALUES) })
        : !seedOk
          ? t(ui.randomSeedInvalid, { max: String(MAX_SEED) })
          : tooLarge
            ? t(ui.randomTooLarge)
            : null

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={ready !== null}
      onSubmit={() => {
        if (!ready) return
        const data = randomColumns(state.id, ready.values, ready.seed, ready.rows, ready.columns)
        if (!data) return
        const target = usedColumnCount(worksheet)
        const named = (j: number) => (name.trim() === '' ? '' : ready.columns > 1 ? `${name.trim()} ${j + 1}` : name.trim())
        const vars = {
          rows: countAll(ready.rows),
          columns: countAll(ready.columns),
          target: columnLabel(target),
          first: columnLabel(target),
          last: columnLabel(target + ready.columns - 1),
          seed: String(ready.seed),
          distribution: describe(state, ready.values, regional),
        }
        onApply(
          (ws) => {
            const at = usedColumnCount(ws)
            return data.reduce((sheet, values, j) => storeColumn(sheet, at + j, { name: named(j), type: 'numeric', values }), ws)
          },
          { text: fillAll(ready.columns > 1 ? ui.logRandomColumns : ui.logRandom, vars) },
        )
      }}
    >
      <DistributionFields state={state} onChange={setState} bad={'bad' in parameters ? parameters.bad : -2} regional={regional} />
      <div className="tool__row">
        <Field label={t(ui.randomRows)}>
          {(id) => <input id={id} inputMode="numeric" aria-invalid={rows === null || !sizeOk || undefined} value={rowsText} onChange={(event) => setRowsText(event.target.value)} />}
        </Field>
        <Field label={t(ui.randomColumns)}>
          {(id) => <input id={id} inputMode="numeric" aria-invalid={columns === null || !sizeOk || undefined} value={columnsText} onChange={(event) => setColumnsText(event.target.value)} />}
        </Field>
      </div>
      <Field label={t(ui.randomName)} hint={t(ui.randomNameHint)}>
        {(id, describedBy) => <input id={id} aria-describedby={describedBy} value={name} onChange={(event) => setName(event.target.value)} />}
      </Field>
      <Field label={t(ui.randomSeed)} hint={t(ui.randomSeedHint)}>
        {(id, describedBy) => (
          <input id={id} inputMode="numeric" aria-describedby={describedBy} aria-invalid={!seedOk || undefined} value={seedText} onChange={(event) => setSeedText(event.target.value)} />
        )}
      </Field>
      <div className="tool__preview-box">
        <span className="field__label">{t(ui.preview)}</span>
        <p className={`tool__preview${problem ? ' tool__preview--error' : ''}`} role="status">
          {problem ?? t(ui.randomPreview, { sample: preview })}
        </p>
      </div>
    </ToolDialog>
  )
}

// ---- Calc › Probability distributions ----------------------------------------------------

const COLUMN_NAMES = { pdf: ui.probColumnDensity, pmf: ui.probColumnMass, cdf: ui.probColumnCumulative, inv: ui.probColumnInverse }
const WHAT = { pdf: ui.probWhatDensity, pmf: ui.probWhatMass, cdf: ui.probWhatCumulative, inv: ui.probWhatInverse }

export function ProbabilityTool({ title, worksheet, regional, selection, onApply, onReport, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const numeric = usedColumns(worksheet).filter((index) => worksheet.columns[index].type === 'numeric')
  const [state, setState] = useState(() => startState('normal', regional))
  const [mode, setMode] = useState<ProbabilityMode>('cdf')
  const [fromColumn, setFromColumn] = useState(false)
  const [typed, setTyped] = useState('')
  const [column, setColumn] = useState(numeric.includes(selection.left) ? selection.left : (numeric[0] ?? -1))
  const [name, setName] = useState('')

  const spec = DISTRIBUTIONS[state.id]
  const kind = mode === 'pdf' && spec.discrete ? 'pmf' : mode
  const parameters = readParameters(state, regional, t)
  const show = (value: number) => displayNumber(value, regional)
  const sourceName = column >= 0 ? worksheet.columns[column].name || columnLabel(column) : ''

  // A whole column can be long: compute it again only when its inputs change.
  const columnResults = useMemo(() => {
    const read = readParameters(state, regional, t)
    return fromColumn && column >= 0 && 'values' in read ? columnProbabilities(worksheet.columns[column].values, mode, state.id, read.values) : null
  }, [worksheet, fromColumn, column, state, mode, regional, t])

  const outcome = ((): { problem: string } | { inputs: number[] } | { column: (number | null)[] } => {
    if ('problem' in parameters) return { problem: parameters.problem }
    if (fromColumn) return columnResults ? { column: columnResults } : { problem: t(ui.probNoColumns) }
    if (typed.trim() === '') return { problem: '' }
    const inputs = readList(typed, regional)
    if (!inputs) return { problem: t(ui.probValuesInvalid) }
    if (mode === 'inv' && inputs.some((p) => !(p >= 0 && p <= 1))) return { problem: t(ui.probProbabilitiesInvalid) }
    return { inputs }
  })()

  /** One result in a language, such as “P(X ≤ 1.96) = 0.975002104852”. */
  const resultLine = (x: number, language: Lang, values: readonly number[]) => {
    const result = probabilityOf(mode, state.id, values, x)
    if (result === null) return translate(ui.probResultNone, language, { x: show(x) })
    if (kind === 'pdf') return translate(ui.probResultDensity, language, { x: show(x), value: show(result) })
    if (kind === 'pmf') return translate(ui.probResultMass, language, { x: show(x), value: show(result) })
    if (kind === 'cdf') return translate(ui.probResultCumulative, language, { x: show(x), value: show(result) })
    if (!spec.discrete) return translate(ui.probResultInverse, language, { value: show(result), p: show(x) })
    const reached = spec.cdf(result, values)
    return translate(ui.probResultInverseDiscrete, language, { value: show(result), p: show(x), reached: reached === null || !Number.isFinite(reached) ? '*' : show(reached) })
  }
  const separator = regional.decimal === ',' ? ' · ' : '; '
  const results = (language: Lang, values: readonly number[], inputs: readonly number[]) => inputs.map((x) => resultLine(x, language, values)).join(separator)
  const autoName = t(COLUMN_NAMES[kind], { name: sourceName })

  let preview = ''
  if ('problem' in outcome) preview = outcome.problem
  else if ('inputs' in outcome && 'values' in parameters) preview = results(lang, parameters.values, outcome.inputs)
  else if ('column' in outcome) {
    const sample = outcome.column
      .slice(0, 8)
      .map((value) => (value === null ? '*' : show(value)))
      .join(separator)
    preview = t(plural(outcome.column.length, ui.previewValue, ui.previewValues), {
      type: t(ui.typeNumeric),
      count: new Intl.NumberFormat(lang).format(outcome.column.length),
      sample: outcome.column.length > 8 ? `${sample}, …` : sample,
    })
  }

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={!('problem' in outcome)}
      onSubmit={() => {
        if (!('values' in parameters) || 'problem' in outcome) return
        const distribution = describe(state, parameters.values, regional)
        if ('inputs' in outcome) {
          const lines = Object.fromEntries(LANGS.map((language) => [language, results(language, parameters.values, outcome.inputs)])) as Localized
          onReport({ text: fillAll(ui.logProbability, { distribution, results: lines }) })
          return
        }
        const target = usedColumnCount(worksheet)
        onApply((ws) => storeColumn(ws, usedColumnCount(ws), { name: name.trim() || autoName, type: 'numeric', values: outcome.column }), {
          text: fillAll(ui.logProbabilityColumn, { what: WHAT[kind], source: sourceName, target: columnLabel(target), distribution }),
        })
      }}
    >
      <fieldset className="field field--radios">
        <legend className="field__label">{t(ui.probCalculate)}</legend>
        <label>
          <input type="radio" checked={mode === 'pdf'} onChange={() => setMode('pdf')} />
          {t(spec.discrete ? ui.probMass : ui.probDensity)}
        </label>
        <label>
          <input type="radio" checked={mode === 'cdf'} onChange={() => setMode('cdf')} />
          {t(ui.probCumulative)}
        </label>
        <label>
          <input type="radio" checked={mode === 'inv'} onChange={() => setMode('inv')} />
          {t(ui.probInverse)}
        </label>
      </fieldset>
      <DistributionFields state={state} onChange={setState} bad={'bad' in parameters ? parameters.bad : -2} regional={regional} />
      <fieldset className="field field--radios">
        <legend className="field__label">{t(ui.probInput)}</legend>
        <label>
          <input type="radio" checked={!fromColumn} onChange={() => setFromColumn(false)} />
          {t(ui.probTyped)}
        </label>
        {!fromColumn && (
          <Field label={t(mode === 'inv' ? ui.probValuesP : ui.probValuesX)} hint={t(ui.probValuesHint)} className="field--nested">
            {(id, describedBy) => (
              <input id={id} inputMode="decimal" aria-describedby={describedBy} value={typed} onChange={(event) => setTyped(event.target.value)} />
            )}
          </Field>
        )}
        <label>
          <input type="radio" checked={fromColumn} disabled={numeric.length === 0} onChange={() => setFromColumn(true)} />
          {t(ui.probColumn)}
        </label>
        {fromColumn && (
          <div className="field--nested tool__row">
            <ColumnSelect label={t(ui.probInputColumn)} worksheet={worksheet} columns={numeric} value={column} onChange={setColumn} />
            <Field label={t(ui.newColumnName)}>
              {(id) => <input id={id} placeholder={autoName} value={name} onChange={(event) => setName(event.target.value)} />}
            </Field>
          </div>
        )}
      </fieldset>
      <div className="tool__preview-box">
        <span className="field__label">{t(ui.preview)}</span>
        <p className={`tool__preview${'problem' in outcome && outcome.problem ? ' tool__preview--error' : ''}`} role="status">
          {preview}
        </p>
      </div>
    </ToolDialog>
  )
}
