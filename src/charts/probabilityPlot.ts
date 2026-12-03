// A normal probability plot: each value against the percent of a normal distribution it sits at,
// on a scale stretched so a normal sample falls on a straight line, with the line of the normal
// that has the data's mean and standard deviation.
import { normalInv } from '../data/distributions'
import { frame, formatTick, type Decimal } from './axes'
import { clipLine } from './geometry'
import type { Drawing, Shape } from './shapes'

/** Percents marked on the probability axis. */
const PERCENTS = [0.1, 1, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 99, 99.9]

export interface ProbabilityPlotInput {
  title: string
  subtitle: string
  xTitle: string
  yTitle: string
  label: string
  /** The values in order and the percent each is plotted at. */
  sorted: readonly number[]
  percent: readonly number[]
  /** The fitted normal; no line without it. */
  mean: number | null
  stdev: number | null
  /** A tooltip for each point. */
  tip: (value: number, percent: number) => string
  decimal: Decimal
  width?: number
  height?: number
}

const z = (percent: number) => normalInv(percent / 100) ?? 0

export function probabilityPlotDrawing(input: ProbabilityPlotInput): Drawing {
  const width = input.width ?? 560
  const height = input.height ?? 400
  const fontSize = 12
  const zs = input.percent.map(z)
  // Both lists are in order, so their ends are their extremes (no spreading of long lists into Math.min).
  const lo = Math.min(z(1), zs[0] ?? 0) - 0.15
  const hi = Math.max(z(99), zs.at(-1) ?? 0) + 0.15
  const ticks = PERCENTS.map((p) => ({ at: z(p), label: formatTick(p, p < 1 || p > 99 ? 1 : 0, input.decimal) }))
  const first = input.sorted[0] ?? 0
  const last = input.sorted.at(-1) ?? 1
  const f = frame({
    width,
    height,
    fontSize,
    title: input.title,
    subtitle: input.subtitle,
    x: { kind: 'linear', lo: first, hi: last },
    y: { kind: 'custom', lo, hi, ticks },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
  })
  const shapes: Shape[] = [...f.shapes]
  const { mean, stdev } = input
  if (mean !== null && stdev !== null && stdev > 0) {
    // The fitted normal's percentiles: value = mean + stdev · z, across the whole plot.
    const line = clipLine([f.x(mean + stdev * lo), f.y(lo)], [f.x(mean + stdev * hi), f.y(hi)], { left: f.left, right: f.right, top: f.top, bottom: f.bottom })
    if (line) shapes.push({ kind: 'line', part: 'fit', x1: line[0][0], y1: line[0][1], x2: line[1][0], y2: line[1][1], color: 'curve', width: 1.5 })
  }
  input.sorted.forEach((value, i) => {
    shapes.push({ kind: 'circle', part: 'point', cx: f.x(value), cy: f.y(zs[i]), r: 3.2, fill: 'point', color: 'paper', width: 0.75, tip: input.tip(value, input.percent[i]) })
  })
  return { width, height, label: input.label, fontSize, shapes }
}
