// Plain-language readings of results, so the numbers come with what they mean. Each sentence is
// an { en, es } pair with its numbers already written the way the user's region writes them.
import type { Regional } from '../data/regional'
import { tInv } from '../data/distributions'
import type { Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { formatStatistic, type DescriptiveRow } from './descriptive'

export interface Sentence {
  text: Localized
  vars?: Record<string, string>
}

/** How far apart the mean and median must be, in Pearson's 3 (mean − median) / StDev, to call the data skewed. */
const SKEW = 0.5
/** Fewer values than this say little about the shape. */
const SHAPE_MIN_N = 10

type Stats = DescriptiveRow['stats']

/**
 * Tukey's fences, Q1 − 1.5 IQR and Q3 + 1.5 IQR, where the minimum or maximum passes them:
 * then at least one value lies outside them. The quartiles are the (n + 1)p ones, as in the table.
 */
export function unusualValues(stats: Stats): { high: number | null; low: number | null } {
  const { Q1, Q3, Minimum, Maximum, N } = stats
  if (Q1 === null || Q3 === null || Minimum === null || Maximum === null || (N ?? 0) < 4) return { high: null, low: null }
  const iqr = Q3 - Q1
  if (!(iqr > 0)) return { high: null, low: null }
  const high = Q3 + 1.5 * iqr
  const low = Q1 - 1.5 * iqr
  return { high: Maximum > high ? high : null, low: Minimum < low ? low : null }
}

/** What one variable's descriptive statistics say, sentence by sentence. */
export function explainDescriptive(row: DescriptiveRow, regional: Regional): Sentence[] {
  const { stats, name, decimals } = row
  const value = (v: number) => formatStatistic(v, 'Mean', decimals, regional)
  const n = stats.N ?? 0
  const missing = stats['N*'] ?? 0
  const sentences: Sentence[] = []

  if (n === 0) sentences.push({ text: results.explainEmpty, vars: { name } })
  else sentences.push(n === 1 ? { text: results.explainCountOne, vars: { name } } : { text: results.explainCount, vars: { name, n: String(n) } })
  if (missing === 1) sentences.push({ text: results.explainMissingOne })
  else if (missing > 1) sentences.push({ text: results.explainMissing, vars: { missing: String(missing) } })
  if (n === 0) return sentences

  const { Mean: mean, Median: median, StDev: stdev, Minimum: min, Maximum: max, Q1: q1, Q3: q3 } = stats
  if (mean !== null && median !== null) {
    sentences.push({ text: results.explainCenter, vars: { mean: value(mean), median: value(median) } })
    if (n < SHAPE_MIN_N) sentences.push({ text: results.explainFewForShape })
    else if (stdev !== null && stdev > 0) {
      const skew = (3 * (mean - median)) / stdev
      sentences.push({ text: skew > SKEW ? results.explainRight : skew < -SKEW ? results.explainLeft : results.explainBalanced })
    }
  }

  if (n === 1 || stdev === null) {
    sentences.push({ text: results.explainSingle })
    return sentences
  }
  if (stdev === 0) {
    sentences.push({ text: results.explainSame })
    return sentences
  }
  if (min !== null && max !== null) {
    const spread = { stdev: value(stdev), min: value(min), max: value(max) }
    sentences.push(
      q1 !== null && q3 !== null
        ? { text: results.explainSpread, vars: { ...spread, q1: value(q1), q3: value(q3) } }
        : { text: results.explainRange, vars: spread },
    )
  }

  const unusual = unusualValues(stats)
  if (unusual.high !== null && max !== null) sentences.push({ text: results.explainHigh, vars: { max: value(max), fence: value(unusual.high) } })
  if (unusual.low !== null && min !== null) sentences.push({ text: results.explainLow, vars: { min: value(min), fence: value(unusual.low) } })

  const se = stats['SE Mean']
  const t = tInv(0.975, n - 1)
  if (mean !== null && se !== null && se > 0 && t !== null) {
    const tText = regional.decimal === ',' ? t.toFixed(3).replace('.', ',') : t.toFixed(3)
    sentences.push({
      text: results.explainInterval,
      vars: { low: value(mean - t * se), high: value(mean + t * se), t: tText, df: String(n - 1) },
    })
  }
  return sentences
}
