// The distribution picker and its parameter fields, shared by the Calc and Graph dialogs.
import { DISTRIBUTION_IDS, DISTRIBUTIONS, isDistributionId } from '../data/distributionCatalog'
import type { Regional } from '../data/regional'
import { useI18n } from '../i18n/context'
import { DISTRIBUTION_HINTS, DISTRIBUTION_NAMES, PARAMETER_LABELS } from '../i18n/distributionText'
import { ui } from '../i18n/strings'
import { startState, type DistributionState } from './distributionState'
import { Field } from './ToolDialog'

/** `bad` is the place of the parameter to mark as wrong (−1 for a pair, below that for none). */
export function DistributionFields({ state, onChange, bad, regional }: { state: DistributionState; onChange: (state: DistributionState) => void; bad: number; regional: Regional }) {
  const { t } = useI18n()
  const spec = DISTRIBUTIONS[state.id]
  const hint = DISTRIBUTION_HINTS[state.id]
  return (
    <>
      <Field label={t(ui.distribution)} hint={hint ? t(hint) : undefined}>
        {(id, describedBy) => (
          <select
            id={id}
            aria-describedby={describedBy}
            value={state.id}
            onChange={(event) => {
              if (isDistributionId(event.target.value)) onChange(startState(event.target.value, regional))
            }}
          >
            {DISTRIBUTION_IDS.map((value) => (
              <option key={value} value={value}>
                {t(DISTRIBUTION_NAMES[value])}
              </option>
            ))}
          </select>
        )}
      </Field>
      <div className="tool__row">
        {spec.params.map((param, i) => (
          <Field key={`${state.id}-${param.id}`} label={t(PARAMETER_LABELS[param.id])}>
            {(id) => (
              <input
                id={id}
                inputMode="decimal"
                aria-invalid={bad === i || undefined}
                value={state.texts[i]}
                onChange={(event) => onChange({ ...state, texts: state.texts.map((text, j) => (j === i ? event.target.value : text)) })}
              />
            )}
          </Field>
        ))}
      </div>
    </>
  )
}
