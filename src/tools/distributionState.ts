// A distribution and its parameters as a dialog holds them: the parameters as typed, read into
// numbers with the first problem named. Calc › Random data, Calc › Probability distributions and
// Graph › Distribution plot share them.
import { DISTRIBUTIONS, parameterAccepts, type DistributionId, type ParameterKind } from '../data/distributionCatalog'
import { formatNumber } from '../data/format'
import { parseNumber } from '../data/parse'
import type { Regional } from '../data/regional'
import { PARAMETER_LABELS } from '../i18n/distributionText'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'

export interface DistributionState {
  id: DistributionId
  /** The parameters as typed. */
  texts: string[]
}

export const startState = (id: DistributionId, regional: Regional): DistributionState => ({
  id,
  texts: DISTRIBUTIONS[id].params.map((param) => formatNumber(param.default, regional)),
})

const KIND_PROBLEMS: Record<ParameterKind, Localized> = {
  real: ui.paramReal,
  positive: ui.paramPositive,
  probability: ui.paramProbabilityRange,
  count: ui.paramCount,
  whole: ui.paramWhole,
}

export type ReadParameters = { values: number[] } | { problem: string; bad: number }

/** The parameters as numbers, or the first problem with them (`bad` is the parameter's place, or −1 for a pair). */
export function readParameters(state: DistributionState, regional: Regional, t: (text: Localized, vars?: Record<string, string>) => string): ReadParameters {
  const spec = DISTRIBUTIONS[state.id]
  const values: number[] = []
  for (const [i, param] of spec.params.entries()) {
    const value = parseNumber(state.texts[i] ?? '', regional.decimal)
    const label = t(PARAMETER_LABELS[param.id])
    if (value === null) return { problem: t(ui.paramReal, { label }), bad: i }
    if (!parameterAccepts(param.kind, value)) return { problem: t(KIND_PROBLEMS[param.kind], { label }), bad: i }
    values.push(value)
  }
  if (spec.consistent && !spec.consistent(values)) return { problem: t(state.id === 'uniform' ? ui.paramUniformOrder : ui.paramIntegerOrder), bad: -1 }
  return { values }
}
