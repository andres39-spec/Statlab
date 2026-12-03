import { describe, expect, it } from 'vitest'
import type { Regional } from '../data/regional'
import { translate } from '../i18n/i18n'
import type { DescriptiveRow } from './descriptive'
import { explainDescriptive, unusualValues } from './explain'

const POINT: Regional = { decimal: '.', dateOrder: 'mdy' }
const COMMA: Regional = { decimal: ',', dateOrder: 'dmy' }

/** 20.01, 20.03, 20.02, 20.05, 20.00: statistics from NumPy, as the engine computes them. */
const bore: DescriptiveRow = {
  name: 'Bore',
  decimals: 2,
  stats: {
    N: 5,
    'N*': 1,
    Mean: 20.022,
    'SE Mean': 0.008602325267042691,
    StDev: 0.01923538406167149,
    Minimum: 20,
    Q1: 20.005,
    Median: 20.02,
    Q3: 20.04,
    Maximum: 20.05,
  },
}

const english = (row: DescriptiveRow, regional: Regional = POINT) => explainDescriptive(row, regional).map((s) => translate(s.text, 'en', s.vars))

describe('explaining descriptive statistics', () => {
  it('reads the counts, center, spread and a 95% interval for the mean', () => {
    expect(english(bore)).toEqual([
      'Bore has 5 values.',
      '1 empty cell was left out.',
      'The mean (average) is 20.0220 and the median (middle value) is 20.0200.',
      'With fewer than 10 values, the shape of the data is hard to judge.',
      'A typical value lies about 0.0192 from the mean (the standard deviation). The middle half of the values lies between 20.0050 and 20.0400 (Q1 and Q3), and all of them between 20.0000 and 20.0500.',
      // t(0.975, 4) = 2.776 (NIST/SEMATECH e-Handbook, table 1.3.6.7.2): 20.022 ± 2.776 × 0.0086023.
      'If these values are a random sample from a stable process, the process mean is between 19.9981 and 20.0459 with 95% confidence: the mean ± 2.776 × SE Mean, where 2.776 is the t value for 4 degrees of freedom.',
    ])
  })

  it('writes numbers the way the region does', () => {
    expect(english(bore, COMMA)[2]).toBe('The mean (average) is 20,0220 and the median (middle value) is 20,0200.')
  })

  it('says which way the data lean when the mean and median are far apart', () => {
    const base = { ...bore.stats, N: 30, 'N*': 0, Q1: 9, Q3: 14, Minimum: 7, Maximum: 19 }
    const lean = (Mean: number, Median: number) => english({ ...bore, decimals: 0, stats: { ...base, Mean, Median, StDev: 3 } })[2]
    expect(lean(12, 10)).toMatch(/lean to the right/) // 3 × (12 − 10) / 3 = 2 > 0.5
    expect(lean(10, 12)).toMatch(/lean to the left/)
    expect(lean(10.4, 10)).toMatch(/spread about evenly/) // 0.4 < 0.5
  })

  it('flags a maximum or minimum beyond the 1.5 × IQR fences', () => {
    const stats = { ...bore.stats, N: 20, Q1: 10, Q3: 12, Median: 11, Mean: 11.5, StDev: 2, Minimum: 9, Maximum: 20 }
    expect(unusualValues(stats)).toEqual({ high: 15, low: null })
    expect(english({ ...bore, decimals: 0, stats }).join(' ')).toContain('the maximum, 20.00, is beyond Q3 + 1.5 × IQR = 15.00')
    expect(unusualValues({ ...stats, Minimum: 6.9, Maximum: 14 })).toEqual({ high: null, low: 7 })
  })

  it('handles one value, equal values and an empty column', () => {
    const one = { ...bore, stats: { ...bore.stats, N: 1, 'N*': 0, StDev: null, 'SE Mean': null, Q1: 20, Q3: 20, Minimum: 20, Maximum: 20 } }
    expect(english(one)).toEqual([
      'Bore has 1 value.',
      'The mean (average) is 20.0220 and the median (middle value) is 20.0200.',
      'With fewer than 10 values, the shape of the data is hard to judge.',
      'With a single value there is no spread to measure, so the standard deviation shows *.',
    ])
    const same = { ...bore, stats: { ...bore.stats, StDev: 0, 'SE Mean': 0, Minimum: 20, Maximum: 20, Q1: 20, Q3: 20 } }
    expect(english(same)).toContain('All the values are the same: there is no spread.')
    const empty = { ...bore, stats: { ...bore.stats, N: 0, 'N*': 3 } }
    expect(english(empty)).toEqual(['Bore has no values to describe.', '3 empty cells were left out.'])
  })

  it('has every sentence in Spanish too', () => {
    const spanish = explainDescriptive(bore, POINT).map((s) => translate(s.text, 'es', s.vars))
    expect(spanish[0]).toBe('Bore tiene 5 valores.')
    expect(spanish.at(-1)).toContain('entre 19.9981 y 20.0459 con 95% de confianza')
  })
})
