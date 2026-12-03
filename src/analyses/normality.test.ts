import { describe, expect, it } from 'vitest'
import { drawingToSvg, PRINT_PALETTE } from '../charts/shapes'
import { isAnalysisResult } from './types'
import { isNormalityResult, normalityScript, readNormality, type NormalityResult } from './normality'
import { formatP, normalityView } from './normalityView'

const POINT = { decimal: '.', dateOrder: 'mdy' } as const
const COMMA = { decimal: ',', dateOrder: 'dmy' } as const

const python = { N: 4, 'N*': 1, Mean: 2.5, StDev: 1.2909944487358056, statistic: 0.18, p: 0.87, bound: null, sorted: [1, 2, 3, 4], percent: [15.9, 38.6, 61.4, 84.1] }
const meta = { name: 'Bore', decimals: 0, test: 'ad' as const }

const result = (extra: Partial<NormalityResult> = {}): NormalityResult => ({ ...readNormality(python, meta)!, ...extra })

describe('the normality test', () => {
  it('writes the column and the chosen test into the script', () => {
    const { script, meta: m } = normalityScript({ columns: [{ name: 'Bore', type: 'numeric', values: [20.01, null, 20.03] }] }, 0, 'ks')
    expect(script.code).toContain('name = "Bore"')
    expect(script.code).toContain('20.01, nan, 20.03,')
    expect(script.code).toContain('test = "ks"')
    expect(script.packages).toEqual(['numpy'])
    expect(m).toEqual({ name: 'Bore', decimals: 2, test: 'ks' })
  })

  it('reads what the script returns and refuses anything else', () => {
    expect(readNormality(python, meta)).toMatchObject({ kind: 'normality', n: 4, missing: 1, p: { value: 0.87, bound: null } })
    expect(readNormality({ ...python, bound: '>' , p: 0.1 }, meta)?.p).toEqual({ value: 0.1, bound: '>' })
    expect(readNormality({ ...python, statistic: null, p: null }, meta)).toMatchObject({ statistic: null, p: null })
    expect(readNormality({ ...python, sorted: [1, 2] }, meta)).toBeNull()
    expect(readNormality({ ...python, bound: '=' }, meta)).toBeNull()
    expect(readNormality({ ...python, N: -1 }, meta)).toBeNull()
    expect(readNormality(null, meta)).toBeNull()
  })

  it('checks results read back from project files', () => {
    expect(isNormalityResult(result())).toBe(true)
    expect(isAnalysisResult(result())).toBe(true)
    expect(isNormalityResult({ ...result(), test: 'sw' })).toBe(false)
    expect(isNormalityResult({ ...result(), p: { value: 'x', bound: null } })).toBe(false)
    expect(isNormalityResult({ ...result(), percent: [1] })).toBe(false)
  })

  it('shows p-values to three decimals, or as bounds', () => {
    expect(formatP({ value: 0.0047, bound: null }, POINT)).toBe('0.005')
    expect(formatP({ value: 0.005, bound: '<' }, POINT)).toBe('<0.005')
    expect(formatP({ value: 0.1, bound: '>' }, COMMA)).toBe('>0,100')
    expect(formatP(null, POINT)).toBe('*')
  })

  it('reads a normal-looking result in words, with the table and plot', () => {
    const view = normalityView(result(), POINT, 'en')
    expect(view.tables[0].table.head).toEqual(['Variable', 'N', 'N*', 'Mean', 'StDev', 'AD', 'P-value'])
    expect(view.tables[0].table.rows[0]).toEqual(['Bore', '4', '1', '2.50', '1.29', '0.180', '0.870'])
    expect(view.explain[0]).toMatch(/^The Anderson-Darling test compares the 4 values of Bore .* p-value is 0\.870\. That is above 0\.05/)
    expect(view.explain[0]).toContain('fewer than 20 values')
    const svg = drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE)
    expect(new DOMParser().parseFromString(svg, 'image/svg+xml').querySelector('parsererror')).toBeNull()
    expect(svg.match(/data-part="point"/g)).toHaveLength(4)
    expect(svg).toContain('data-part="fit"')
    expect(svg).toContain('>Probability plot of Bore</text>')
    expect(view.graphs[0].drawing.label).toMatch(/^Normal probability plot of Bore: 4 values .* AD 0\.180, P-value 0\.870\.$/)
  })

  it('says when the data are not normal, and when there is nothing to test', () => {
    const skewed = normalityView(result({ test: 'rj', statistic: 0.9, p: { value: 0.01, bound: '<' }, n: 600 }), COMMA, 'es')
    expect(skewed.tables[0].table.head[5]).toBe('RJ')
    expect(skewed.tables[0].table.rows[0][6]).toBe('<0,010')
    expect(skewed.explain[0]).toContain('El valor p es menor que 0,010. Eso es menor que 0,05')
    expect(skewed.explain[0]).toContain('Con tantos valores')
    expect(normalityView(result({ n: 2, statistic: null, p: null }), POINT, 'en').explain[0]).toBe('A normality test needs at least 3 values; Bore has 2.')
    expect(normalityView(result({ statistic: null, p: null, stdev: 0 }), POINT, 'en').explain[0]).toMatch(/^All the values of Bore are the same/)
  })
})
