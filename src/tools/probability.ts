// The arithmetic behind Calc › Random data and Calc › Probability distributions, apart from their dialogs.
import { DISTRIBUTIONS, randomValues, type DistributionId } from '../data/distributionCatalog'
import { parseNumber } from '../data/parse'
import { createRandom } from '../data/random'
import type { Regional } from '../data/regional'
import type { CellValue } from '../data/worksheet'
import { LANGS, translate, type Lang, type Localized } from '../i18n/i18n'

/** A template filled in every language; a variable may itself differ by language. */
export function fillAll(template: Localized, vars: Record<string, string | Localized>): Localized {
  const pick = (lang: Lang) => Object.fromEntries(Object.entries(vars).map(([key, value]) => [key, typeof value === 'string' ? value : value[lang]]))
  return Object.fromEntries(LANGS.map((lang) => [lang, translate(template, lang, pick(lang))])) as Localized
}

export const countAll = (n: number): Localized => Object.fromEntries(LANGS.map((lang) => [lang, new Intl.NumberFormat(lang).format(n)])) as Localized

/** Values in one go, at most; the same limit as patterned data. */
export const MAX_RANDOM_VALUES = 1_000_000

/**
 * Columns of random values, `rows` each, drawn in order from one generator: the
 * first column takes the first `rows` values, the next column the next ones.
 */
export function randomColumns(id: DistributionId, values: readonly number[], seed: number, rows: number, columns: number): number[][] | null {
  const all = randomValues(DISTRIBUTIONS[id], values, createRandom(seed), rows * columns)
  if (!all) return null
  return Array.from({ length: columns }, (_, j) => all.slice(j * rows, (j + 1) * rows))
}

export type ProbabilityMode = 'pdf' | 'cdf' | 'inv'

/** Applies the chosen function to one value: null where it has no value (such as an infinite density). */
export function probabilityOf(mode: ProbabilityMode, id: DistributionId, values: readonly number[], x: number): number | null {
  const spec = DISTRIBUTIONS[id]
  const result = mode === 'pdf' ? spec.pdf(x, values) : mode === 'cdf' ? spec.cdf(x, values) : spec.inv(x, values)
  return result !== null && Number.isFinite(result) ? result : null
}

/** Numbers separated by spaces (or semicolons), or null if any is not a number. */
export function readList(text: string, regional: Regional): number[] | null {
  const parts = text.split(/[\s;]+/).filter(Boolean)
  if (parts.length === 0) return null
  const numbers = parts.map((part) => parseNumber(part, regional.decimal))
  return numbers.every((n): n is number => n !== null) ? numbers : null
}

/** The chosen function of every number in a column; other cells give missing values. */
export function columnProbabilities(cells: readonly CellValue[], mode: ProbabilityMode, id: DistributionId, values: readonly number[]): (number | null)[] {
  return cells.map((x) => (typeof x === 'number' ? probabilityOf(mode, id, values, x) : null))
}
