import { describe, expect, it } from 'vitest'
import { drawingToSvg, PRINT_PALETTE } from '../charts/shapes'
import { graphicalSummaryScript, isGraphicalSummaryResult, readGraphicalSummary, SUMMARY_STATISTICS } from './graphicalSummary'
import { graphicalSummaryView } from './graphicalSummaryView'
import { isAnalysisResult } from './types'

const POINT = { decimal: '.', dateOrder: 'mdy' } as const
const COMMA = { decimal: ',', dateOrder: 'dmy' } as const

const stats = {
  ...Object.fromEntries(SUMMARY_STATISTICS.map((s) => [s, null])),
  N: 6,
  'N*': 0,
  A2: 0.2,
  P: 0.84,
  Mean: 10,
  StDev: 1,
  Variance: 1,
  Skewness: 1.2,
  Kurtosis: 0.1,
  Minimum: 8.5,
  Q1: 9.2,
  Median: 9.9,
  Q3: 10.6,
  Maximum: 13,
  'Mean lower': 9,
  'Mean upper': 11,
  'StDev lower': 0.6,
  'StDev upper': 2.4,
  'Whisker low': 8.5,
  'Whisker high': 10.9,
}
const python = { Bore: { stats, bound: null, outliers: [13], bins: { edges: [8, 9, 10, 11, 12, 13, 14], counts: [1, 2, 2, 0, 0, 1] } } }
const meta = { variables: [{ name: 'Bore', decimals: 1 }], confidence: 0.95 }

describe('the graphical summary', () => {
  it('writes the columns, their resolution and the confidence level into the script, which needs SciPy', () => {
    const { script } = graphicalSummaryScript({ columns: [{ name: 'Bore', type: 'numeric', values: [9.5, null, 10.25] }] }, [0], 0.9)
    expect(script.code).toContain('"Bore": [\n        9.5, nan, 10.25,')
    expect(script.code).toContain('decimals = {"Bore": 2}')
    expect(script.code).toContain('confidence = 0.9\n')
    expect(script.packages).toEqual(['numpy', 'scipy'])
  })

  it('reads what the script returns and refuses anything else', () => {
    const result = readGraphicalSummary(python, meta)!
    expect(result.rows[0]).toMatchObject({ name: 'Bore', p: { value: 0.84, bound: null }, outliers: [13] })
    expect(isGraphicalSummaryResult(result)).toBe(true)
    expect(isAnalysisResult(result)).toBe(true)
    expect(readGraphicalSummary({ Bore: { ...python.Bore, bins: { edges: [1, 2], counts: [1, 1] } } }, meta)).toBeNull()
    expect(readGraphicalSummary({ Bore: { ...python.Bore, bound: '>' } }, meta)).toBeNull()
    expect(readGraphicalSummary({ Bore: { ...python.Bore, stats: { ...stats, N: 1.5 } } }, meta)).toBeNull()
    expect(readGraphicalSummary({}, meta)).toBeNull()
    expect(isGraphicalSummaryResult({ ...result, confidence: 95 })).toBe(false)
  })

  it('shows one column per variable, with intervals as ranges', () => {
    const view = graphicalSummaryView(readGraphicalSummary(python, meta)!, COMMA, 'es')
    const { head, rows, sheet } = view.tables[0].table
    expect(head).toEqual(['Estadística', 'Bore'])
    expect(rows.find((row) => row[0] === 'Media')).toEqual(['Media', '10,000'])
    expect(rows.find((row) => row[0] === 'IC de 95 % para la media')).toEqual(['IC de 95 % para la media', '9,000 a 11,000'])
    expect(rows.find((row) => row[0] === 'IC de 95 % para la mediana')?.[1]).toBe('*')
    expect(rows.find((row) => row[0] === 'Asimetría')?.[1]).toBe('1,2000')
    // Files get the intervals as two full-precision rows.
    expect(sheet.columns[0].values).toContain('IC de 95 % para la media, inferior')
    expect(sheet.columns[1].type).toBe('numeric')
  })

  it('draws the histogram with its curve, the boxplot with its outlier and the mean interval', () => {
    const view = graphicalSummaryView(readGraphicalSummary(python, meta)!, POINT, 'en')
    const svg = drawingToSvg(view.graphs[0].drawing, PRINT_PALETTE)
    expect(new DOMParser().parseFromString(svg, 'image/svg+xml').querySelector('parsererror')).toBeNull()
    expect(svg.match(/data-part="bar"/g)).toHaveLength(4)
    expect(svg).toContain('data-part="fit"')
    expect(svg).toContain('data-part="outlier"')
    expect(svg.match(/data-part="interval"/g)).toHaveLength(1)
    expect(svg).toContain('<title>9 to 10: 2</title>')
    expect(view.graphs[0].title).toBe('Summary for Bore')
    expect(view.explain[0]).toContain('The Anderson-Darling p-value is 0.840. That is above 0.05')
    expect(view.explain[0]).toContain('1 value lies beyond the whiskers (13.0)')
  })
})
