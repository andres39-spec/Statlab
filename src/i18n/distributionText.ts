// Names of the distributions and their parameters, shared by the Calc dialogs and Graph › Distribution plot.
import type { DistributionId, ParameterId } from '../data/distributionCatalog'
import { translate, type Lang, type Localized } from './i18n'
import { ui } from './strings'

/** The names the dialogs list. */
export const DISTRIBUTION_NAMES: Record<DistributionId, Localized> = {
  normal: ui.distNormal,
  lognormal: ui.distLognormal,
  exponential: ui.distExponential,
  weibull: ui.distWeibull,
  gamma: ui.distGamma,
  beta: ui.distBeta,
  uniform: ui.distUniform,
  t: ui.distT,
  chisquare: ui.distChiSquare,
  f: ui.distF,
  binomial: ui.distBinomial,
  poisson: ui.distPoisson,
  integer: ui.distInteger,
}

/** The names in descriptions, such as “Integer, minimum = 1, maximum = 6”. */
const SHORT_NAMES: Record<DistributionId, Localized> = { ...DISTRIBUTION_NAMES, integer: ui.distIntegerShort }

export const PARAMETER_LABELS: Record<ParameterId, Localized> = {
  mean: ui.paramMean,
  sd: ui.paramSd,
  location: ui.paramLocation,
  scale: ui.paramScale,
  shape: ui.paramShape,
  threshold: ui.paramThreshold,
  a: ui.paramA,
  b: ui.paramB,
  lower: ui.paramLower,
  upper: ui.paramUpper,
  df: ui.paramDf,
  df1: ui.paramDf1,
  df2: ui.paramDf2,
  trials: ui.paramTrials,
  probability: ui.paramProbability,
  minimum: ui.paramMinimum,
  maximum: ui.paramMaximum,
}

/** A line about what the parameters mean, for the distributions that need one. */
export const DISTRIBUTION_HINTS: Partial<Record<DistributionId, Localized>> = {
  lognormal: ui.distHintLognormal,
  exponential: ui.distHintExponential,
  weibull: ui.distHintWeibull,
  gamma: ui.distHintGamma,
  beta: ui.distHintBeta,
  binomial: ui.distHintBinomial,
  poisson: ui.distHintPoisson,
  integer: ui.distHintInteger,
}

const lowerFirst = (text: string, lang: Lang) => text.charAt(0).toLocaleLowerCase(lang) + text.slice(1)

/**
 * The distribution and its parameters in one line, such as “Normal, mean = 10,
 * standard deviation = 0.02”. Parameters left at an optional 0 threshold are left out.
 */
export function describeDistribution(
  id: DistributionId,
  params: readonly ParameterId[],
  values: readonly number[],
  lang: Lang,
  format: (value: number) => string,
): string {
  const parts = params
    .map((param, i) => (param === 'threshold' && values[i] === 0 ? '' : `${lowerFirst(translate(PARAMETER_LABELS[param], lang), lang)} = ${format(values[i])}`))
    .filter(Boolean)
  return [translate(SHORT_NAMES[id], lang), ...parts].join(', ')
}

/** The same line in every language, for log entries that re-translate. */
export function describeDistributionAll(
  id: DistributionId,
  params: readonly ParameterId[],
  values: readonly number[],
  format: (value: number) => string,
): Localized {
  return { en: describeDistribution(id, params, values, 'en', format), es: describeDistribution(id, params, values, 'es', format) }
}
