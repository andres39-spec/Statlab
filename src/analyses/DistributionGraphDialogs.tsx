// Graph › Probability plot and Graph › Distribution plot.
import { useState } from 'react'
import { DISTRIBUTIONS } from '../data/distributionCatalog'
import { parseNumber } from '../data/parse'
import { useI18n } from '../i18n/context'
import { DISTRIBUTION_NAMES } from '../i18n/distributionText'
import type { Localized } from '../i18n/i18n'
import { dialogs } from '../i18n/dialogStrings'
import { ui } from '../i18n/strings'
import { DistributionFields } from '../tools/DistributionFields'
import { readParameters, startState, type DistributionState } from '../tools/distributionState'
import { ColumnList, Empty, Field, ToolDialog } from '../tools/ToolDialog'
import { initialColumns, numericColumns } from './dialogColumns'
import { distributionPlotScript, readDistributionPlot, validPlot } from './distributionPlot'
import { PLOT_DISTRIBUTIONS, type PlotDistribution, type PlottedDistribution, type ShadeArea, type ShadeSettings } from './distributionResult'
import { probabilityPlotScript, readProbabilityPlot } from './probabilityPlot'
import type { AnalysisProps } from './types'

/** Graph › Probability plot: numeric columns against a fitted normal, lognormal, exponential or Weibull. */
export function ProbabilityPlotDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [chosen, setChosen] = useState(() => initialColumns(numeric, selection))
  const [distribution, setDistribution] = useState<PlotDistribution>('normal')
  const [intervals, setIntervals] = useState(true)
  const [levelText, setLevelText] = useState('95')
  const level = parseNumber(levelText, regional.decimal)
  const levelOk = !intervals || (level !== null && level >= 50 && level <= 99.9)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0 && levelOk}
      onSubmit={() => {
        const { script, meta } = probabilityPlotScript(worksheet, { columns: chosen, distribution, level: intervals ? level : null })
        onRun({ script, fileName: 'probability_plot.py', read: (value) => readProbabilityPlot(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnList label={t(dialogs.analysisVariables)} worksheet={worksheet} columns={numeric} value={chosen} onChange={setChosen} />
          <Field label={t(ui.distribution)} hint={distribution === 'normal' ? undefined : t(dialogs.ppPositiveHint)}>
            {(id, describedBy) => (
              <select id={id} aria-describedby={describedBy} value={distribution} onChange={(event) => setDistribution(event.target.value as PlotDistribution)}>
                {PLOT_DISTRIBUTIONS.map((value) => (
                  <option key={value} value={value}>
                    {t(DISTRIBUTION_NAMES[value])}
                  </option>
                ))}
              </select>
            )}
          </Field>
          <label className="field field--check">
            <input type="checkbox" checked={intervals} onChange={(event) => setIntervals(event.target.checked)} />
            <span>{t(dialogs.ppIntervals)}</span>
          </label>
          {intervals && (
            <Field label={t(dialogs.capLevel)} hint={levelOk ? undefined : t(dialogs.capLevelInvalid)} className={`field--nested${levelOk ? '' : ' field--error'}`}>
              {(id, describedBy) => (
                <input id={id} inputMode="decimal" aria-describedby={describedBy} aria-invalid={!levelOk || undefined} value={levelText} onChange={(event) => setLevelText(event.target.value)} />
              )}
            </Field>
          )}
        </>
      )}
    </ToolDialog>
  )
}

const MAX_DISTRIBUTIONS = 4
const AREAS: { value: ShadeArea | 'none'; label: Localized }[] = [
  { value: 'none', label: dialogs.dpAreaNone },
  { value: 'right', label: dialogs.dpAreaRight },
  { value: 'left', label: dialogs.dpAreaLeft },
  { value: 'both', label: dialogs.dpAreaBoth },
  { value: 'middle', label: dialogs.dpAreaMiddle },
]

/** Graph › Distribution plot: one to four distributions, or one with an area shaded. */
export function DistributionPlotDialog({ title, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const [states, setStates] = useState<DistributionState[]>(() => [startState('normal', regional)])
  const [area, setArea] = useState<ShadeArea | 'none'>('none')
  const [by, setBy] = useState<ShadeSettings['by']>('probability')
  const [probabilityText, setProbabilityText] = useState(() => (regional.decimal === ',' ? '0,05' : '0.05'))
  const [xTexts, setXTexts] = useState(['', ''])

  const read = states.map((state) => readParameters(state, regional, t))
  const parameterProblem = read.find((entry) => 'problem' in entry)
  const distributions: PlottedDistribution[] = read.flatMap((entry, i) => ('values' in entry ? [{ id: states[i].id, values: entry.values }] : []))
  const single = states.length === 1
  const twoCuts = area === 'both' || area === 'middle'

  // The shaded area, or the problem with it.
  let shade: ShadeSettings | null = null
  let shadeProblem: string | null = null
  if (single && area !== 'none') {
    if (by === 'probability') {
      const p = parseNumber(probabilityText, regional.decimal)
      if (p === null || !(p > 0 && p < 1)) shadeProblem = t(dialogs.dpProbabilityInvalid)
      else shade = { by, area, values: [p] }
    } else {
      const xs = xTexts.slice(0, twoCuts ? 2 : 1).map((text) => parseNumber(text, regional.decimal))
      if (xs.some((x) => x === null)) shadeProblem = t(dialogs.dpXInvalid)
      else if (twoCuts && xs[0]! >= xs[1]!) shadeProblem = t(dialogs.dpXOrder)
      else shade = { by, area, values: xs as number[] }
    }
  }
  const settings = { distributions, shade }
  const ok = !parameterProblem && shadeProblem === null && validPlot(settings)
  const problem = parameterProblem && 'problem' in parameterProblem ? parameterProblem.problem : shadeProblem

  const update = (i: number, state: DistributionState) => setStates(states.map((old, j) => (j === i ? state : old)))
  const discrete = single && DISTRIBUTIONS[states[0].id].discrete
  const xField = (i: number, label: string) => (
    <Field label={label}>
      {(id) => (
        <input
          id={id}
          inputMode="decimal"
          aria-invalid={(shadeProblem !== null && parseNumber(xTexts[i], regional.decimal) === null) || undefined}
          value={xTexts[i]}
          onChange={(event) => setXTexts(xTexts.map((text, j) => (j === i ? event.target.value : text)))}
        />
      )}
    </Field>
  )

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={ok}
      onSubmit={() => {
        const { script, meta } = distributionPlotScript(settings)
        onRun({ script, fileName: 'distribution_plot.py', read: (value) => readDistributionPlot(value, meta) })
      }}
    >
      {states.map((state, i) => (
        <fieldset key={i} className="dist-block">
          {!single && <legend>{t(dialogs.dpDistributionN, { n: String(i + 1) })}</legend>}
          <DistributionFields state={state} onChange={(next) => update(i, next)} bad={'bad' in read[i] ? (read[i] as { bad: number }).bad : -2} regional={regional} />
          {!single && (
            <button type="button" className="link-button dist-block__remove" onClick={() => setStates(states.filter((_, j) => j !== i))}>
              {t(dialogs.dpRemove, { n: String(i + 1) })}
            </button>
          )}
        </fieldset>
      ))}
      {states.length < MAX_DISTRIBUTIONS && (
        <button type="button" className="link-button dist-add" onClick={() => setStates([...states, startState(states.at(-1)!.id, regional)])}>
          {t(dialogs.dpAdd)}
        </button>
      )}
      {single ? (
        <>
          <Field label={t(dialogs.dpShade)}>
            {(id) => (
              <select id={id} value={area} onChange={(event) => setArea(event.target.value as ShadeArea | 'none')}>
                {AREAS.map(({ value, label }) => (
                  <option key={value} value={value}>
                    {t(label)}
                  </option>
                ))}
              </select>
            )}
          </Field>
          {area !== 'none' && (
            <div className="field--nested dist-shade">
              <fieldset className="field field--radios">
                <legend className="field__label">{t(dialogs.dpShadeBy)}</legend>
                <label>
                  <input type="radio" name="dist-shade-by" checked={by === 'probability'} onChange={() => setBy('probability')} />
                  {t(dialogs.dpByProbability)}
                </label>
                <label>
                  <input type="radio" name="dist-shade-by" checked={by === 'x'} onChange={() => setBy('x')} />
                  {t(dialogs.dpByX)}
                </label>
              </fieldset>
              {by === 'probability' ? (
                <Field label={t(dialogs.dpProbabilityField)} hint={t(area === 'both' ? dialogs.dpProbabilityBothHint : area === 'middle' ? dialogs.dpProbabilityMiddleHint : dialogs.dpProbabilityTailHint)}>
                  {(id, describedBy) => (
                    <input
                      id={id}
                      inputMode="decimal"
                      aria-describedby={describedBy}
                      aria-invalid={shadeProblem !== null || undefined}
                      value={probabilityText}
                      onChange={(event) => setProbabilityText(event.target.value)}
                    />
                  )}
                </Field>
              ) : twoCuts ? (
                <div className="tool__row">
                  {xField(0, t(dialogs.dpXLow))}
                  {xField(1, t(dialogs.dpXHigh))}
                </div>
              ) : (
                xField(0, t(dialogs.dpX))
              )}
              {discrete && <p className="field__hint">{t(by === 'x' ? dialogs.dpDiscreteXHint : dialogs.dpDiscreteProbabilityHint)}</p>}
            </div>
          )}
        </>
      ) : (
        <p className="field__hint">{t(dialogs.dpShadeOne)}</p>
      )}
      {problem && (
        <p className="tool__preview tool__preview--error" role="status">
          {problem}
        </p>
      )}
    </ToolDialog>
  )
}
