import { describe, expect, it } from 'vitest'
import { clip, formatTick, frame, niceTicks } from './axes'
import { drawingToSvg, PRINT_PALETTE, stackDrawings, type Drawing, type Shape } from './shapes'

const texts = (shapes: Shape[], part: string) => shapes.flatMap((shape) => (shape.kind === 'text' && shape.part === part ? [shape.text] : []))

describe('chart axes', () => {
  it('picks round ticks, whole ones for counts', () => {
    expect(niceTicks(0, 7, 5).ticks).toEqual([0, 2, 4, 6, 8])
    expect(niceTicks(0, 2, 5, true)).toMatchObject({ ticks: [0, 1, 2], step: 1, decimals: 0 })
    expect(niceTicks(9.81, 10.23, 5)).toMatchObject({ ticks: [9.8, 9.9, 10, 10.1, 10.2, 10.3], decimals: 1 })
    expect(niceTicks(4, 4, 5).ticks[0]).toBeLessThan(4)
    // Values a unit in the last place apart once counted ticks past 2⁵³ for ever; tiny ranges wanted
    // more than toFixed's 100 decimals; the smallest subnormals and NaN recursed for ever.
    expect(niceTicks(999999999999.9998, 1e12, 7).ticks.length).toBeLessThan(10)
    expect(niceTicks(1e-150, 3e-150, 5)).toMatchObject({ ticks: [0], decimals: 100 })
    expect(niceTicks(5e-324, 5e-324, 5).ticks.length).toBeGreaterThan(0)
    expect(niceTicks(NaN, 1, 5).ticks).toEqual([])
    // A range the wrong way round recursed until the stack ran out; a huge count ran out of memory.
    expect(niceTicks(5, -1e20, 5)).toEqual(niceTicks(-1e20, 5, 5))
    expect(niceTicks(1.7e308, -1.7e308, 5).ticks.length).toBeGreaterThan(0)
    expect(niceTicks(0, 1, 1e300).ticks.length).toBe(101)
    expect(niceTicks(0, 7, -1)).toMatchObject({ ticks: [0, 10], decimals: 0 })
    // Widening the largest double, or spanning all of them, overflowed to ∞ and left no ticks at all.
    expect(niceTicks(Number.MAX_VALUE, Number.MAX_VALUE, 5).ticks.length).toBeGreaterThan(0)
    expect(niceTicks(-Number.MAX_VALUE, Number.MAX_VALUE, 5).ticks.length).toBeGreaterThan(0)
    expect(formatTick(0.1 + 0.2, 1, ',')).toBe('0,3')
    expect(formatTick(-0, 0, '.')).toBe('0')
  })

  it('maps values into the plot area, with counts starting at zero', () => {
    const f = frame({ width: 500, height: 300, fontSize: 12, x: { kind: 'linear', lo: 10, hi: 20 }, y: { kind: 'linear', lo: 0, hi: 9, zero: true, integer: true }, decimal: '.' })
    expect(f.y(0)).toBe(f.bottom)
    expect(f.y(9)).toBeGreaterThan(f.top - 0.01)
    expect(f.x(10)).toBeGreaterThan(f.left)
    expect(f.x(20)).toBeLessThan(f.right)
    expect(texts(f.shapes, 'y-tick')).toEqual(['0', '2', '4', '6', '8'])
    // Every x tick lies inside the plot area.
    const xTicks = f.shapes.filter((shape) => shape.kind === 'text' && shape.part === 'x-tick')
    for (const tick of xTicks) if (tick.kind === 'text') expect(tick.x).toBeGreaterThanOrEqual(f.left - 0.01)
  })

  it('gives each group a band, clipping long names, and titles the axes', () => {
    const f = frame({
      width: 300,
      height: 200,
      fontSize: 12,
      title: 'Boxplot of Bore, Shaft',
      x: { kind: 'band', labels: ['Bore', 'A very long column name indeed'] },
      y: { kind: 'linear', lo: 1, hi: 2 },
      xTitle: 'Column',
      yTitle: 'Data',
      decimal: ',',
    })
    expect(f.xBand).toBeCloseTo((f.right - f.left) / 2)
    expect(f.x(0)).toBeCloseTo(f.left + f.xBand / 2)
    const names = texts(f.shapes, 'x-tick')
    expect(names[0]).toBe('Bore')
    expect(names[1].endsWith('…')).toBe(true)
    expect(texts(f.shapes, 'y-tick').some((label) => label.includes(','))).toBe(true)
    expect(texts(f.shapes, 'title')).toEqual(['Boxplot of Bore, Shaft'])
    const yTitle = f.shapes.find((shape) => shape.kind === 'text' && shape.part === 'y-title')
    expect(yTitle).toMatchObject({ text: 'Data', rotate: -90 })
    expect(clip('abc', 100, 12)).toBe('abc')
  })

  it('places custom ticks, such as percents on a probability scale', () => {
    const f = frame({ width: 400, height: 300, fontSize: 12, x: { kind: 'linear', lo: 0, hi: 1 }, y: { kind: 'custom', lo: -2, hi: 2, ticks: [{ at: -3, label: '0.1' }, { at: 0, label: '50' }] }, decimal: '.' })
    expect(texts(f.shapes, 'y-tick')).toEqual(['50'])
  })
})

describe('chart shapes', () => {
  const drawing: Drawing = {
    width: 100,
    height: 50,
    label: 'Test',
    fontSize: 12,
    shapes: [
      { kind: 'circle', cx: 10, cy: 10, r: 3, fill: 'point', color: 'paper', width: 1, tip: 'Row 3: 4 < 5' },
      { kind: 'path', points: [[0, 0], [10, 5], [20, 0]], color: 'curve', width: 2, dash: true },
      { kind: 'text', x: 5, y: 25, text: 'Up', color: 'text', rotate: -90, size: 10 },
      { kind: 'rect', x: 1, y: 2, w: 3, h: 4, fill: null, color: 'axis', width: 1 },
    ],
  }

  it('writes circles, open paths, dashes, tooltips and rotated text as SVG', () => {
    const svg = drawingToSvg(drawing, PRINT_PALETTE)
    const doc = new DOMParser().parseFromString(svg, 'image/svg+xml')
    expect(doc.querySelector('parsererror')).toBeNull()
    expect(doc.querySelector('circle')?.getAttribute('fill')).toBe(PRINT_PALETTE.point)
    expect(doc.querySelector('g > title')?.textContent).toBe('Row 3: 4 < 5')
    const path = doc.querySelectorAll('path')[0]
    expect(path.getAttribute('fill')).toBe('none')
    expect(path.getAttribute('stroke-dasharray')).toBe('5 4')
    expect(doc.querySelectorAll('text')[0].getAttribute('transform')).toBe('rotate(-90 5 25)')
    expect(doc.querySelector('rect')?.getAttribute('fill')).toBe('none')
  })

  it('stacks drawings, moving every kind of shape down', () => {
    const stacked = stackDrawings([drawing, drawing], 'Both')!
    expect(stacked.height).toBe(100)
    const second = stacked.shapes.slice(4)
    expect(second[0]).toMatchObject({ cy: 60 })
    expect(second[1]).toMatchObject({ points: [[0, 50], [10, 55], [20, 50]] })
    expect(second[2]).toMatchObject({ y: 75 })
  })
})
