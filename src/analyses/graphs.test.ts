import { describe, expect, it } from 'vitest'
import { sideBySide } from '../charts/groups'
import { drawingToSvg, PRINT_PALETTE } from '../charts/shapes'
import type { Worksheet } from '../data/worksheet'
import { groupedScript, groupedSeries, histogramScript, readGrouped, readHistogram, readTimeSeries, timeSeriesScript } from './graphs'
import { isGroupedResult, isHistogramResult, isTimeSeriesResult, type GroupedResult, type TimeSeriesResult } from './graphsResult'
import { groupedView, histogramView, timeSeriesView } from './graphsView'
import { isAnalysisResult } from './types'

const POINT = { decimal: '.', dateOrder: 'mdy' } as const
const COMMA = { decimal: ',', dateOrder: 'dmy' } as const

const svgOf = (view: { graphs: { drawing: Parameters<typeof drawingToSvg>[0] }[] }, i = 0) => {
  const svg = drawingToSvg(view.graphs[i].drawing, PRINT_PALETTE)
  expect(new DOMParser().parseFromString(svg, 'image/svg+xml').querySelector('parsererror')).toBeNull()
  return svg
}
const count = (svg: string, part: string) => svg.match(new RegExp(`data-part="${part}"`, 'g'))?.length ?? 0

describe('splitting variables by a group column', () => {
  it('orders text groups alphabetically, numbers before letters and 2 before 10', () => {
    const worksheet: Worksheet = {
      columns: [
        { name: 'Y', type: 'numeric', values: [1, 2, 3, 4, 5] },
        { name: 'Line', type: 'text', values: ['b', 'Line 10', 'A', 'Line 2', 'b'] },
      ],
    }
    const { series, groupName } = groupedSeries(worksheet, [0], 1, POINT)
    expect(groupName).toBe('Line')
    expect(series.map((s) => [s.group, s.values])).toEqual([
      ['A', [3]],
      ['b', [1, 5]],
      ['Line 2', [4]],
      ['Line 10', [2]],
    ])
  })

  it('orders numbers and dates ascending and writes them as the worksheet does', () => {
    const day = Date.UTC(2026, 11, 3)
    const worksheet: Worksheet = {
      columns: [
        { name: 'Y', type: 'numeric', values: [1, 2, 3, 4] },
        { name: 'Shift', type: 'numeric', values: [10, 2.5, 10, null] },
        { name: 'Day', type: 'date', values: [day + 86_400_000, day, day, day] },
      ],
    }
    expect(groupedSeries(worksheet, [0], 1, COMMA).series.map((s) => s.group)).toEqual(['2,5', '10'])
    expect(groupedSeries(worksheet, [0], 2, COMMA).series.map((s) => [s.group, s.values])).toEqual([
      ['03/12/2026', [2, 3, 4]],
      ['04/12/2026', [1]],
    ])
  })

  it('counts rows beyond a shorter variable as missing values of their group', () => {
    const worksheet: Worksheet = {
      columns: [
        { name: 'Y', type: 'numeric', values: [1] },
        { name: 'G', type: 'text', values: ['a', 'a', 'b'] },
      ],
    }
    expect(groupedSeries(worksheet, [0], 1, POINT).series.map((s) => s.values)).toEqual([[1, null], [null]])
  })

  it('writes each box’s data into the script', () => {
    const worksheet: Worksheet = {
      columns: [
        { name: 'Bore', type: 'numeric', values: [20.01, 20.03] },
        { name: 'Machine', type: 'text', values: ['A', 'B'] },
      ],
    }
    const { script, meta } = groupedScript('individual-value', worksheet, [0], 1, true, POINT)
    expect(script.code).toContain('{"variable": "Bore", "group": "A", "values": [\n        20.01,\n    ]},')
    expect(script.code).toContain('show_mean = True')
    expect(script.code).toContain('"values": data')
    expect(meta.series).toEqual([
      { variable: 'Bore', group: 'A', decimals: 2 },
      { variable: 'Bore', group: 'B', decimals: 2 },
    ])
  })
})

describe('points side by side', () => {
  it('spreads equal values symmetrically and leaves lone ones centred', () => {
    expect(sideBySide([100, 100, 100, 50], 8, 100)).toEqual([-8, 0, 8, 0])
    expect(sideBySide([100, 96, 30], 8, 100)).toEqual([-4, 4, 0])
  })

  it('packs many equal values into the room there is', () => {
    const offsets = sideBySide(new Array(11).fill(10), 8, 40)
    expect(offsets[0]).toBe(-20)
    expect(offsets[10]).toBe(20)
    expect(offsets[5]).toBe(0)
  })
})

const histogramPython = {
  Bore: { N: 6, 'N*': 1, Mean: 10, StDev: 1, Skewness: 0.8, bins: { edges: [8, 9, 10, 11, 12], counts: [1, 2, 2, 1] } },
}

describe('Graph › Histogram', () => {
  it('reads the script’s result and refuses anything else', () => {
    const meta = histogramScript({ columns: [{ name: 'Bore', type: 'numeric', values: [9] }] }, [0], true).meta
    const result = readHistogram(histogramPython, meta)!
    expect(result).toMatchObject({ kind: 'histogram', fit: true, rows: [{ name: 'Bore', n: 6, missing: 1, skewness: 0.8 }] })
    expect(isHistogramResult(result)).toBe(true)
    expect(isAnalysisResult(result)).toBe(true)
    expect(readHistogram({ Bore: { ...histogramPython.Bore, bins: { edges: [1], counts: [1] } } }, meta)).toBeNull()
    expect(readHistogram({}, meta)).toBeNull()
    expect(isHistogramResult({ ...result, fit: 'yes' })).toBe(false)
  })

  it('draws the bars and the curve, and reads them in words', () => {
    const meta = histogramScript({ columns: [{ name: 'Bore', type: 'numeric', values: [9] }] }, [0], true).meta
    const view = histogramView(readHistogram(histogramPython, meta)!, POINT, 'en')
    const svg = svgOf(view)
    expect(count(svg, 'bar')).toBe(4)
    expect(count(svg, 'fit')).toBe(1)
    expect(view.graphs[0].title).toBe('Histogram of Bore')
    expect(view.explain[0]).toMatch(/^The histogram sorts the 6 values of Bore into 4 bars 1 wide, from 8 to 12\. The tallest bar, from 9 to 10, holds 2 of them\. 1 empty cell was left out\. The curve/)
    expect(view.tables[0].table.rows[0]).toEqual(['Bore', '6', '1', '10.00', '1.00', '0.8000'])
    expect(view.glossary.map((g) => g.term)).toEqual(['Bar', 'Normal curve', 'Skewness'])
  })

  it('leaves out the curve when not asked for, and says when a column is empty', () => {
    const meta = histogramScript({ columns: [{ name: 'Bore', type: 'numeric', values: [9] }, { name: 'Gap', type: 'numeric', values: [null] }] }, [0, 1], false).meta
    const view = histogramView(
      readHistogram({ ...histogramPython, Gap: { N: 0, 'N*': 1, Mean: null, StDev: null, Skewness: null, bins: { edges: [], counts: [] } } }, meta)!,
      COMMA,
      'es',
    )
    expect(view.graphs).toHaveLength(1)
    expect(count(svgOf(view), 'fit')).toBe(0)
    expect(view.explain[1]).toBe('Gap no tiene valores que graficar.')
  })
})

const row = (extra: object) => ({ N: 5, 'N*': 0, Mean: 3, StDev: 1.5, Minimum: 1, Q1: 1.5, Median: 3, Q3: 4.5, Maximum: 5, 'Whisker low': 1, 'Whisker high': 5, outliers: [], ...extra })

describe('Graph › Boxplot', () => {
  const worksheet: Worksheet = {
    columns: [
      { name: 'Bore', type: 'numeric', values: [1, 2, 3, 4, 5, 1, 2, 3, 4, 20] },
      { name: 'Machine', type: 'text', values: ['A', 'A', 'A', 'A', 'A', 'B', 'B', 'B', 'B', 'B'] },
    ],
  }
  const { meta } = groupedScript('boxplot', worksheet, [0], 1, true, POINT)
  const result = readGrouped([row({}), row({ Mean: 6, Median: 3.5, Maximum: 20, 'Whisker high': 4, outliers: [20] })], meta)!

  it('reads one row per box and checks results read back from files', () => {
    expect(result.rows.map((r) => [r.variable, r.group, r.outliers])).toEqual([
      ['Bore', 'A', []],
      ['Bore', 'B', [20]],
    ])
    expect(isGroupedResult(result)).toBe(true)
    expect(isAnalysisResult(result)).toBe(true)
    expect(readGrouped([row({})], meta)).toBeNull()
    expect(readGrouped([row({}), row({ outliers: ['x'] })], meta)).toBeNull()
    expect(isGroupedResult({ ...result, kind: 'violin' })).toBe(false)
  })

  it('draws a box per group with outliers and means, and compares the medians', () => {
    const view = groupedView(result, POINT, 'en')
    const svg = svgOf(view)
    expect(count(svg, 'box')).toBe(2)
    expect(count(svg, 'outlier')).toBe(1)
    expect(count(svg, 'mean')).toBe(2)
    expect(view.graphs[0].title).toBe('Boxplot of Bore by Machine')
    expect(view.graphs[0].key).toContain('Diamonds mark the means.')
    expect(view.tables[0].table.head.slice(0, 3)).toEqual(['Variable', 'Machine', 'N'])
    expect(view.tables[0].table.rows[1]).toEqual(['Bore', 'B', '5', '0', '1.00', '1.50', '3.50', '4.50', '20.00', '3.00', '1'])
    expect(view.explain[0]).toContain('Bore, A: the median is 3.00; the middle half of the values lies between 1.50 and 4.50, and the whiskers reach from 1 to 5.')
    expect(view.explain[0]).toContain('1 value lies beyond the whiskers (20)')
    expect(view.explain[0]).toContain('The medians run from 3.00 (A) to 3.50 (B).')
  })

  it('puts several variables side by side on one graph when there are no groups', () => {
    const two: Worksheet = {
      columns: [
        { name: 'A', type: 'numeric', values: [1] },
        { name: 'B', type: 'numeric', values: [2] },
      ],
    }
    const { meta: m } = groupedScript('boxplot', two, [0, 1], -1, false, POINT)
    const view = groupedView(readGrouped([row({ N: 3 }), row({ Median: 4 })], m)!, POINT, 'es')
    expect(view.graphs).toHaveLength(1)
    expect(view.graphs[0].title).toBe('Gráfica de caja de A, B')
    expect(view.explain[0]).toContain('A tiene solo 3 valores')
    expect(view.explain[0]).toContain('Las medianas van de 3.00 (A) a 4.00 (B).')
  })
})

describe('Graph › Individual value plot', () => {
  const worksheet: Worksheet = { columns: [{ name: 'Gap', type: 'numeric', values: [0.1, 0.1, 0.2] }] }
  const { meta } = groupedScript('individual-value', worksheet, [0], -1, false, POINT)
  const result = readGrouped([row({ N: 3, Mean: 0.13333, Minimum: 0.1, Maximum: 0.2, values: [0.1, 0.1, 0.2] })], meta)!

  it('needs every value back from the script', () => {
    expect(readGrouped([row({})], meta)).toBeNull()
    expect(isGroupedResult(result)).toBe(true)
    const { values: _, ...withoutValues } = result.rows[0]
    expect(isGroupedResult({ ...result, rows: [withoutValues] } satisfies GroupedResult)).toBe(false)
  })

  it('draws every value, equal ones side by side', () => {
    const view = groupedView(result, POINT, 'en')
    const svg = svgOf(view)
    expect(count(svg, 'point')).toBe(3)
    expect(count(svg, 'mean')).toBe(0)
    const xs = [...svg.matchAll(/data-part="point" cx="([\d.]+)"/g)].map((m) => Number(m[1]))
    expect(xs[0]).not.toBe(xs[1])
    expect(xs[0] + xs[1]).toBeCloseTo(2 * xs[2], 6)
    expect(view.explain[0]).toBe('Gap: 3 values, from 0.1 to 0.2, with mean 0.133.')
  })
})

describe('Graph › Time series plot', () => {
  const worksheet: Worksheet = {
    columns: [
      { name: 'Temp', type: 'numeric', values: [20.5, 21, null, 19.5, 22] },
      { name: 'Load', type: 'numeric', values: [5, 6, 7, 6, 5] },
      { name: 'Day', type: 'date', values: [0, 86_400_000, 2 * 86_400_000, 3 * 86_400_000, 4 * 86_400_000] },
    ],
  }
  const python = {
    Temp: { N: 4, 'N*': 1, Mean: 20.75, StDev: 1.0408, Minimum: 19.5, Maximum: 22, values: [20.5, 21, null, 19.5, 22] },
    Load: { N: 5, 'N*': 0, Mean: 5.8, StDev: 0.83666, Minimum: 5, Maximum: 7, values: [5, 6, 7, 6, 5] },
  }

  it('labels the time axis with the stamp column, as the worksheet writes it', () => {
    const { meta } = timeSeriesScript(worksheet, [0, 1], 2, true, POINT)
    expect(meta).toMatchObject({ overlay: true, stampName: 'Day', stamps: ['01/01/1970', '01/02/1970', '01/03/1970', '01/04/1970', '01/05/1970'] })
    const result = readTimeSeries(python, meta)!
    expect(isTimeSeriesResult(result)).toBe(true)
    expect(isAnalysisResult(result)).toBe(true)
    expect(isTimeSeriesResult({ ...result, stamps: [1] } satisfies Omit<TimeSeriesResult, 'stamps'> & { stamps: number[] })).toBe(false)
    expect(readTimeSeries({ ...python, Temp: { ...python.Temp, values: ['x'] } }, meta)).toBeNull()
  })

  it('overlays the series with a key, breaking the line at missing values', () => {
    const { meta } = timeSeriesScript(worksheet, [0, 1], 2, true, POINT)
    const view = timeSeriesView(readTimeSeries(python, meta)!, POINT, 'en')
    expect(view.graphs).toHaveLength(1)
    const svg = svgOf(view)
    // Temp: two runs around the gap; Load: one line.
    expect(count(svg, 'line')).toBe(3)
    expect(count(svg, 'point')).toBe(9)
    expect(count(svg, 'legend')).toBe(2)
    expect(svg).toContain('<title>Temp, 01/04/1970: 19.5</title>')
    expect(view.graphs[0].title).toBe('Time series plot of Temp, Load')
    expect(view.explain[0]).toBe('Temp: 4 values, from 19.5 (at 01/04/1970) to 22.0 (at 01/05/1970), with mean 20.750. 1 missing value leaves a gap in the line.')
    expect(view.explain.at(-1)).toMatch(/^Look for trends/)
  })

  it('draws a graph per series, numbered 1, 2, 3… without a stamp column', () => {
    const { meta } = timeSeriesScript(worksheet, [0, 1], -1, false, COMMA)
    const view = timeSeriesView(readTimeSeries(python, meta)!, COMMA, 'es')
    expect(view.graphs).toHaveLength(2)
    expect(count(svgOf(view, 1), 'legend')).toBe(0)
    expect(view.explain[1]).toBe('Load: 5 valores, de 5 (en punto 1) a 7 (en punto 3), con media 5,80.')
  })
})
