// A probability plot: each value against the percent of a distribution it sits at, on axes
// stretched so a sample from that distribution falls on a straight line. Normal and lognormal
// plots use the normal score of the percent; Weibull and exponential plots use ln(−ln(1 − p)).
// Lognormal, Weibull and exponential plots put the values on a log scale. The fitted
// distribution's percentiles draw the line, with their confidence limits when given.
import { normalInv } from '../data/distributions'
import { frame, formatTick, type Decimal, type Tick } from './axes'
import { clipLine, clipPath } from './geometry'
import type { Drawing, Shape } from './shapes'
import { largest, smallest } from '../data/extent'

export type ProbabilityScale = 'normal' | 'weibull'

/** Percents marked on the probability axis. */
const PERCENTS: Record<ProbabilityScale, number[]> = {
  normal: [0.1, 1, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 99, 99.9],
  weibull: [0.1, 1, 2, 3, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 99, 99.9],
}

export interface FittedLine {
  percent: readonly number[]
  fit: readonly number[]
  lower: readonly (number | null)[]
  upper: readonly (number | null)[]
}

export interface ProbabilityPlotInput {
  title: string
  subtitle: string
  xTitle: string
  yTitle: string
  label: string
  /** The values in order and the percent each is plotted at. */
  sorted: readonly number[]
  percent: readonly number[]
  /** The probability scale; normal unless said. */
  scale?: ProbabilityScale
  /** Values on a log scale (all must be above 0). */
  logX?: boolean
  /** The fitted normal, for a normal plot without a `line`. */
  mean?: number | null
  stdev?: number | null
  /** The fitted percentiles by percent, with confidence limits when `band` is on. */
  line?: FittedLine | null
  band?: boolean
  /** A tooltip for each point. */
  tip: (value: number, percent: number) => string
  decimal: Decimal
  width?: number
  height?: number
}

const score = (scale: ProbabilityScale) => (percent: number) =>
  scale === 'normal' ? (normalInv(percent / 100) ?? 0) : Math.log(-Math.log1p(-percent / 100))

/** Ticks on a log axis: each power of ten, with 2 and 5 times it when there are few decades. */
function logTicks(lo: number, hi: number, decimal: Decimal): Tick[] {
  const decades = hi - lo
  const steps = decades <= 1.2 ? [1, 1.5, 2, 3, 4, 5, 7] : decades <= 3 ? [1, 2, 5] : decades <= 6 ? [1] : []
  const ticks: Tick[] = []
  const every = decades > 6 ? Math.ceil(decades / 6) : 1
  for (let power = Math.floor(lo); power <= Math.ceil(hi); power++) {
    if (steps.length === 0 && power % every !== 0) continue
    for (const step of steps.length ? steps : [1]) {
      const value = step * 10 ** power
      const at = Math.log10(value)
      if (at < lo || at > hi) continue
      const decimals = Math.max(0, -Math.floor(Math.log10(value) + 1e-9))
      ticks.push({ at, label: Math.abs(power) > 5 ? value.toExponential(0) : formatTick(value, decimals, decimal) })
    }
  }
  return ticks
}

export function probabilityPlotDrawing(input: ProbabilityPlotInput): Drawing {
  const width = input.width ?? 560
  const height = input.height ?? 400
  const fontSize = 12
  const scale = input.scale ?? 'normal'
  const y = score(scale)
  const ys = input.percent.map(y)
  // Both lists are in order, so their ends are their extremes (no spreading of long lists into Math.min).
  const lo = Math.min(y(1), ys[0] ?? 0) - 0.15
  const hi = Math.max(y(99), ys.at(-1) ?? 0) + 0.15
  const ticks = PERCENTS[scale].map((p) => ({ at: y(p), label: formatTick(p, p < 1 || p > 99 ? 1 : 0, input.decimal) }))

  // The line: the fitted percentiles or, for a plain normal plot, the normal with the data's mean and standard deviation.
  const { mean, stdev } = input
  const normalLine = !input.line && mean != null && stdev != null && stdev > 0
  // The values shown: the data, and the fitted line and limits within the percents plotted.
  const seen: number[] = [input.sorted[0] ?? 0, input.sorted.at(-1) ?? 1]
  if (input.line) {
    input.line.percent.forEach((p, i) => {
      const at = y(p)
      if (at < lo || at > hi) return
      seen.push(input.line!.fit[i])
      if (input.band) for (const limit of [input.line!.lower[i], input.line!.upper[i]]) if (limit !== null) seen.push(limit)
    })
  }
  const toX = input.logX ? (value: number) => Math.log10(value) : (value: number) => value
  const shown = seen.filter((value) => Number.isFinite(value) && (!input.logX || value > 0)).map(toX)
  let first = smallest(shown)
  let last = largest(shown)
  if (input.logX) {
    const pad = Math.max((last - first) * 0.04, 0.02)
    first -= pad
    last += pad
  }
  const f = frame({
    width,
    height,
    fontSize,
    title: input.title,
    subtitle: input.subtitle,
    x: input.logX ? { kind: 'custom', lo: first, hi: last, ticks: logTicks(first, last, input.decimal) } : { kind: 'linear', lo: first, hi: last },
    y: { kind: 'custom', lo, hi, ticks },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
  })
  const box = { left: f.left, right: f.right, top: f.top, bottom: f.bottom }
  const shapes: Shape[] = [...f.shapes]
  if (normalLine) {
    // The fitted normal's percentiles: value = mean + stdev · z, across the whole plot.
    const clipped = clipLine([f.x(mean! + stdev! * lo), f.y(lo)], [f.x(mean! + stdev! * hi), f.y(hi)], box)
    if (clipped) shapes.push({ kind: 'line', part: 'fit', x1: clipped[0][0], y1: clipped[0][1], x2: clipped[1][0], y2: clipped[1][1], color: 'curve', width: 1.5 })
  } else if (input.line) {
    const fitted = input.line
    const trace = (values: readonly (number | null)[], part: string, dash: boolean, lineWidth: number) => {
      const points: [number, number][] = []
      values.forEach((value, i) => {
        if (value === null || !Number.isFinite(value) || (input.logX && value <= 0)) return
        points.push([f.x(toX(value)), f.y(y(fitted.percent[i]))])
      })
      for (const piece of clipPath(points, box)) shapes.push({ kind: 'path', part, points: piece, color: 'curve', width: lineWidth, dash })
    }
    if (input.band) {
      trace(fitted.lower, 'lower', true, 1)
      trace(fitted.upper, 'upper', true, 1)
    }
    trace(fitted.fit, 'fit', false, 1.5)
  }
  input.sorted.forEach((value, i) => {
    if (input.logX && !(value > 0)) return
    shapes.push({ kind: 'circle', part: 'point', cx: f.x(toX(value)), cy: f.y(ys[i]), r: 3.2, fill: 'point', color: 'paper', width: 0.75, tip: input.tip(value, input.percent[i]) })
  })
  return { width, height, label: input.label, fontSize, shapes }
}
