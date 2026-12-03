// A five-number summary drawn as a box: box from Q1 to Q3 with the median, whiskers to the
// minimum and maximum, and the mean as a diamond. Built as shapes (./shapes.ts), so the Output pane,
// exported files and PDF reports draw the same picture.
import { niceTicks } from './axes'
import { drawingToSvg, type ChartPalette, type Drawing, type Shape } from './shapes'

export { APP_PALETTE, PRINT_PALETTE, type ChartPalette } from './shapes'

const round = (value: number) => Number(value.toFixed(2))

export interface FiveNumbers {
  min: number | null
  q1: number | null
  median: number | null
  q3: number | null
  max: number | null
  mean: number | null
}

const WIDTH = 400
const HEIGHT = 92
const SIDE = 16
const BOX_Y = 30
const BOX_H = 22
const AXIS_Y = 66

/** Round tick values from at or below `lo` to at or above `hi`, about five of them, and the decimals they need. */
export function axisTicks(lo: number, hi: number): { ticks: number[]; decimals: number } {
  const { ticks, decimals } = niceTicks(lo, hi, 5)
  return { ticks, decimals }
}

/** The plot for one variable as shapes, or null when a statistic is missing (an empty column). */
export function summaryPlotDrawing(stats: FiveNumbers, options: { name: string; label: string; decimal: '.' | ',' }): Drawing | null {
  const { min, q1, median, q3, max, mean } = stats
  if (min === null || q1 === null || median === null || q3 === null || max === null || mean === null) return null
  const { ticks, decimals } = axisTicks(min, max)
  const lo = ticks[0]
  const hi = ticks[ticks.length - 1]
  const x = (value: number) => round(SIDE + ((value - lo) / (hi - lo)) * (WIDTH - 2 * SIDE))
  const mid = BOX_Y + BOX_H / 2
  const tickText = (value: number) => {
    const text = value.toFixed(decimals)
    return options.decimal === ',' ? text.replace('.', ',') : text
  }
  const mx = x(mean)
  const shapes: Shape[] = [
    { kind: 'text', x: SIDE, y: 16, text: options.name, color: 'text', bold: true },
    { kind: 'line', x1: SIDE, y1: AXIS_Y, x2: WIDTH - SIDE, y2: AXIS_Y, color: 'axis', width: 1 },
    ...ticks.flatMap((tick): Shape[] => [
      { kind: 'line', x1: x(tick), y1: AXIS_Y, x2: x(tick), y2: AXIS_Y + 4, color: 'axis', width: 1 },
      { kind: 'text', part: 'tick', x: x(tick), y: AXIS_Y + 17, text: tickText(tick), color: 'muted', anchor: 'middle' },
    ]),
    { kind: 'line', part: 'whisker', x1: x(min), y1: mid, x2: x(q1), y2: mid, color: 'box', width: 1.5 },
    { kind: 'line', part: 'whisker', x1: x(q3), y1: mid, x2: x(max), y2: mid, color: 'box', width: 1.5 },
    ...[min, max].map((v): Shape => ({ kind: 'line', x1: x(v), y1: mid - 6, x2: x(v), y2: mid + 6, color: 'box', width: 1.5 })),
    { kind: 'rect', part: 'box', x: x(q1), y: BOX_Y, w: round(x(q3) - x(q1)), h: BOX_H, fill: 'boxFill', color: 'box', width: 1.5 },
    { kind: 'line', part: 'median', x1: x(median), y1: BOX_Y, x2: x(median), y2: BOX_Y + BOX_H, color: 'box', width: 2.5 },
    {
      kind: 'polygon',
      part: 'mean',
      points: [
        [mx, mid - 6],
        [round(mx + 6), mid],
        [mx, mid + 6],
        [round(mx - 6), mid],
      ],
      fill: 'mean',
      color: 'paper',
      width: 1,
    },
  ]
  return { width: WIDTH, height: HEIGHT, label: options.label, fontSize: 13, shapes }
}

/** The plot for one variable as SVG, or null when a statistic is missing. `label` describes it for screen readers. */
export function summaryPlot(
  stats: FiveNumbers,
  options: { name: string; label: string; decimal: '.' | ','; palette: ChartPalette },
): string | null {
  const drawing = summaryPlotDrawing(stats, options)
  return drawing && drawingToSvg(drawing, options.palette)
}
