// Histograms: bars of counts over equal-width bins, with an optional normal curve scaled to the
// counts (density × n × bar width), and the horizontal box strip that the graphical summary puts
// under one.
import { normalPdf } from '../data/distributions'
import { frame, type Decimal, type Frame } from './axes'
import type { Drawing, Shape } from './shapes'

export interface Bins {
  edges: readonly number[]
  counts: readonly number[]
}

export interface NormalFit {
  mean: number
  stdev: number
  n: number
}

export interface HistogramInput {
  title: string
  subtitle?: string
  /** None when a title already names the column, as in the graphical summary. */
  xTitle?: string
  yTitle: string
  label: string
  bins: Bins
  /** Draw the normal with this mean and standard deviation over the bars. */
  fit?: NormalFit | null
  /** Tooltip of a bar: its range and count. */
  tip: (lo: number, hi: number, count: number) => string
  decimal: Decimal
  width?: number
  height?: number
}

/** The normal curve's height at x, in counts per bar of the given width. */
const curve = (fit: NormalFit, width: number, x: number) => (normalPdf(x, fit.mean, fit.stdev) ?? 0) * fit.n * width

/** The histogram's frame and shapes, so other drawings can line up with its horizontal axis. */
export function histogramPanel(input: HistogramInput): { frame: Frame; shapes: Shape[]; width: number; height: number } {
  const width = input.width ?? 560
  const height = input.height ?? 340
  const { edges, counts } = input.bins
  const barWidth = edges.length > 1 ? edges[1] - edges[0] : 1
  const fit = input.fit && input.fit.stdev > 0 ? input.fit : null
  let top = 0
  for (const count of counts) top = Math.max(top, count)
  if (fit) top = Math.max(top, curve(fit, barWidth, fit.mean))
  const f = frame({
    width,
    height,
    fontSize: 12,
    title: input.title,
    subtitle: input.subtitle,
    x: { kind: 'linear', lo: edges[0] ?? 0, hi: edges.at(-1) ?? 1, pad: 0.02 },
    y: { kind: 'linear', lo: 0, hi: top || 1, zero: true, integer: !fit || top >= 4, pad: 0.06 },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
  })
  const shapes: Shape[] = [...f.shapes]
  counts.forEach((count, i) => {
    if (count === 0) return
    const x1 = f.x(edges[i])
    const x2 = f.x(edges[i + 1])
    shapes.push({ kind: 'rect', part: 'bar', x: x1, y: f.y(count), w: x2 - x1, h: f.y(0) - f.y(count), fill: 'boxFill', color: 'box', width: 1, tip: input.tip(edges[i], edges[i + 1], count) })
  })
  if (fit) {
    const lo = edges[0] ?? 0
    const hi = edges.at(-1) ?? 1
    const points: [number, number][] = Array.from({ length: 121 }, (_, i) => {
      const x = lo + ((hi - lo) * i) / 120
      return [f.x(x), f.y(curve(fit, barWidth, x))]
    })
    shapes.push({ kind: 'path', part: 'fit', points, color: 'curve', width: 2 })
  }
  return { frame: f, shapes, width, height }
}

export function histogramDrawing(input: HistogramInput): Drawing {
  const panel = histogramPanel(input)
  return { width: panel.width, height: panel.height, label: input.label, fontSize: 12, shapes: panel.shapes }
}

export interface BoxValues {
  q1: number
  median: number
  q3: number
  low: number
  high: number
  mean?: number | null
  outliers: readonly number[]
}

/** A horizontal box, whiskers to `low` and `high`, outliers as open circles, centred at y. */
export function horizontalBox(x: (value: number) => number, y: number, half: number, box: BoxValues, tip: (value: number) => string): Shape[] {
  const shapes: Shape[] = [
    { kind: 'line', part: 'whisker', x1: x(box.low), y1: y, x2: x(box.q1), y2: y, color: 'box', width: 1.5 },
    { kind: 'line', part: 'whisker', x1: x(box.q3), y1: y, x2: x(box.high), y2: y, color: 'box', width: 1.5 },
    { kind: 'line', x1: x(box.low), y1: y - half / 2, x2: x(box.low), y2: y + half / 2, color: 'box', width: 1.5 },
    { kind: 'line', x1: x(box.high), y1: y - half / 2, x2: x(box.high), y2: y + half / 2, color: 'box', width: 1.5 },
    { kind: 'rect', part: 'box', x: x(box.q1), y: y - half, w: x(box.q3) - x(box.q1), h: 2 * half, fill: 'boxFill', color: 'box', width: 1.5 },
    { kind: 'line', part: 'median', x1: x(box.median), y1: y - half, x2: x(box.median), y2: y + half, color: 'box', width: 2.5 },
  ]
  for (const value of box.outliers) shapes.push({ kind: 'circle', part: 'outlier', cx: x(value), cy: y, r: 3.5, fill: null, color: 'mean', width: 1.5, tip: tip(value) })
  return shapes
}

export interface Interval {
  label: string
  center: number
  low: number
  high: number
  tip: string
}

/** Confidence intervals one under the other on their own axis: a line between the limits, a mark at the estimate. */
export function intervalPanel(options: { title: string; intervals: readonly Interval[]; width: number; decimal: Decimal }): Drawing {
  const { intervals, width } = options
  const height = 46 + intervals.length * 30
  let lo = Infinity
  let hi = -Infinity
  for (const interval of intervals) {
    lo = Math.min(lo, interval.low, interval.center)
    hi = Math.max(hi, interval.high, interval.center)
  }
  const f = frame({
    width,
    height,
    fontSize: 12,
    subtitle: options.title,
    x: { kind: 'linear', lo, hi, pad: 0.08 },
    y: { kind: 'band', labels: intervals.map((interval) => interval.label).reverse() },
    decimal: options.decimal,
    grid: false,
  })
  const shapes: Shape[] = [...f.shapes]
  intervals.forEach((interval, i) => {
    const y = f.y(intervals.length - 1 - i)
    shapes.push(
      { kind: 'line', part: 'interval', x1: f.x(interval.low), y1: y, x2: f.x(interval.high), y2: y, color: 'box', width: 2, tip: interval.tip },
      { kind: 'line', x1: f.x(interval.low), y1: y - 6, x2: f.x(interval.low), y2: y + 6, color: 'box', width: 2 },
      { kind: 'line', x1: f.x(interval.high), y1: y - 6, x2: f.x(interval.high), y2: y + 6, color: 'box', width: 2 },
      { kind: 'circle', part: 'estimate', cx: f.x(interval.center), cy: y, r: 4, fill: 'mean', color: 'paper', width: 1, tip: interval.tip },
    )
  })
  return { width, height, label: options.title, fontSize: 12, shapes }
}
