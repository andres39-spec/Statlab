import { describe, expect, it } from 'vitest'
import { APP_PALETTE, PRINT_PALETTE, axisTicks, summaryPlot } from './summaryPlot'

const bore = { min: 20, q1: 20.005, median: 20.02, q3: 20.04, max: 20.05, mean: 20.022 }
const options = { name: 'Bore', label: 'Summary plot of Bore', decimal: '.' as const, palette: PRINT_PALETTE }

/** The x positions of the shapes, read back from the SVG. */
const attribute = (svg: string, selector: string, name: string) => {
  const doc = new DOMParser().parseFromString(svg, 'image/svg+xml')
  return [...doc.querySelectorAll(selector)].map((element) => element.getAttribute(name))
}

describe('the summary plot', () => {
  it('picks round ticks that cover the data', () => {
    expect(axisTicks(20, 20.05)).toEqual({ ticks: [20, 20.01, 20.02, 20.03, 20.04, 20.05], decimals: 2 })
    expect(axisTicks(3, 97)).toEqual({ ticks: [0, 20, 40, 60, 80, 100], decimals: 0 })
    expect(axisTicks(-0.3, 0.45).ticks).toEqual([-0.4, -0.2, 0, 0.2, 0.4, 0.6])
    expect(axisTicks(5, 5).ticks).toEqual([4, 4.5, 5, 5.5, 6])
  })

  it('draws the box from Q1 to Q3, the median, the mean and whiskers to the extremes', () => {
    const svg = summaryPlot(bore, options)!
    const x = (value: number) => 16 + ((value - 20) / 0.05) * (400 - 32)
    const [boxX] = attribute(svg, '[data-part="box"]', 'x').map(Number)
    const [boxWidth] = attribute(svg, '[data-part="box"]', 'width').map(Number)
    expect(boxX).toBeCloseTo(x(20.005), 1)
    expect(boxX + boxWidth).toBeCloseTo(x(20.04), 1)
    expect(Number(attribute(svg, '[data-part="median"]', 'x1')[0])).toBeCloseTo(x(20.02), 1)
    expect(attribute(svg, '[data-part="whisker"]', 'x1').map(Number)[0]).toBeCloseTo(x(20), 1)
    expect(attribute(svg, '[data-part="whisker"]', 'x2').map(Number)[1]).toBeCloseTo(x(20.05), 1)
    expect(svg).toContain('data-part="mean"')
  })

  it('labels the axis the way the region writes numbers, and names the variable', () => {
    const svg = summaryPlot(bore, { ...options, decimal: ',' })!
    const labels = new DOMParser().parseFromString(svg, 'image/svg+xml').querySelectorAll('[data-part="tick"]')
    expect([...labels].map((label) => label.textContent)).toEqual(['20,00', '20,01', '20,02', '20,03', '20,04', '20,05'])
    expect(svg).toContain('>Bore</text>')
  })

  it('is a labelled image, safe for any column name', () => {
    const svg = summaryPlot(bore, { ...options, name: 'A<B & "C"', label: 'Plot of A<B' })!
    const doc = new DOMParser().parseFromString(svg, 'image/svg+xml')
    expect(doc.querySelector('parsererror')).toBeNull()
    expect(doc.documentElement.getAttribute('role')).toBe('img')
    expect(doc.documentElement.getAttribute('aria-label')).toBe('Plot of A<B')
    expect(doc.querySelector('title')?.textContent).toBe('Plot of A<B')
    expect(doc.documentElement.getAttribute('xmlns')).toBe('http://www.w3.org/2000/svg')
  })

  it('uses the app colors on screen and fixed colors in exported files', () => {
    expect(summaryPlot(bore, { ...options, palette: APP_PALETTE })).toContain('var(--accent)')
    expect(summaryPlot(bore, options)).not.toContain('var(')
  })

  it('draws a single value as a point, and nothing without the statistics', () => {
    const one = summaryPlot({ min: 5, q1: 5, median: 5, q3: 5, max: 5, mean: 5 }, options)!
    expect(attribute(one, '[data-part="box"]', 'width').map(Number)[0]).toBe(0)
    expect(summaryPlot({ ...bore, q1: null }, options)).toBeNull()
  })
})
