// The frame most charts share: a plot area with a horizontal and a vertical axis, round tick
// values written the way the region writes numbers, light grid lines and axis titles. Charts
// place their marks with the frame's x and y, which turn data values into drawing coordinates.
import type { Shape } from './shapes'

export type Decimal = '.' | ','

export interface Tick {
  /** Where the tick goes, in the axis's own units. */
  at: number
  label: string
}

export type AxisSpec =
  /** Numbers from lo to hi, widened by `pad` of the range on each side; `zero` starts the axis at 0, as for counts. */
  | { kind: 'linear'; lo: number; hi: number; pad?: number; zero?: boolean; integer?: boolean }
  /** Named groups side by side, such as the columns of a boxplot. */
  | { kind: 'band'; labels: string[] }
  /** Ticks chosen by the chart, such as percents on a probability scale. */
  | { kind: 'custom'; lo: number; hi: number; ticks: Tick[] }

export interface FrameOptions {
  width: number
  height: number
  fontSize: number
  title?: string
  /** A smaller line under the title, such as the fitted parameters. */
  subtitle?: string
  x: AxisSpec
  y: AxisSpec
  xTitle?: string
  yTitle?: string
  decimal: Decimal
  /** Grid lines at the vertical axis's ticks (default) or none. */
  grid?: boolean
  /** Room to keep right of the plot area, for labels at the ends of lines. */
  rightRoom?: number
  /** The least room left of the plot area, so stacked panels can share their left edge. */
  leftRoom?: number
  /** Extra room above the plot area, under the titles, such as for a legend. */
  topRoom?: number
  /** Extra room below the horizontal axis, such as for labels written upward. */
  bottomRoom?: number
}

export interface Frame {
  shapes: Shape[]
  /** From a value on the horizontal axis (a band's index for band axes) to a drawing x. */
  x: (value: number) => number
  y: (value: number) => number
  /** The width of one band on a band axis, in drawing units; 0 otherwise. */
  xBand: number
  left: number
  right: number
  top: number
  bottom: number
}

/** 1, 2 or 5 times a power of ten, at least `raw`. */
export function niceStep(raw: number): number {
  const power = 10 ** Math.floor(Math.log10(raw))
  const unit = raw / power
  const e = 1e-9 // (20.05 − 20) / 5 is 0.010000000000000142, still a step of 0.01
  return (unit <= 1 + e ? 1 : unit <= 2 + e ? 2 : unit <= 5 + e ? 5 : 10) * power
}

/**
 * Round tick values from at or below `lo` to at or above `hi`, about `count` steps apart, and the
 * decimals they need. `integer` keeps the step at 1 or more, for counts.
 */
export function niceTicks(lo: number, hi: number, count = 5, integer = false): { ticks: number[]; step: number; decimals: number } {
  if (Number.isNaN(lo) || Number.isNaN(hi)) return { ticks: [], step: NaN, decimals: 0 }
  // A range given the wrong way round is the same range: widening it, as below, would never right it.
  if (lo > hi) return niceTicks(hi, lo, count, integer)
  // Between 1 and 100 steps, so the ticks are always few.
  count = Math.min(Math.max(count, 1), 100)
  if (!(hi > lo)) {
    // At least the smallest double: a fifth of the two smallest subnormals rounds to 0.
    const half = lo === 0 ? 1 : Math.max(Math.abs(lo) * 0.2, Number.MIN_VALUE)
    // Within the doubles, so the largest one still gets ticks.
    return niceTicks(Math.max(lo - half, -Number.MAX_VALUE), Math.min(hi + half, Number.MAX_VALUE), count, integer)
  }
  // No finer than 2⁻⁵⁰ of the values, where counting the ticks past 2⁵³ would never end (values
  // a unit in the last place apart), nor than 1e-100, the most decimals toFixed takes.
  const finest = Math.max(niceStep(Math.max(Math.abs(lo), Math.abs(hi)) * 2 ** -50), 1e-100)
  // hi − lo overflows to ∞ from one end of the doubles to the other, where each end over count does not.
  const span = Number.isFinite(hi - lo) ? (hi - lo) / count : hi / count - lo / count
  const step = Math.max(niceStep(span), integer ? 1 : 0, finest)
  const decimals = Math.max(0, -Math.floor(Math.log10(step) + 1e-9))
  const first = Math.floor(lo / step + 1e-9)
  const last = Math.ceil(hi / step - 1e-9)
  const ticks: number[] = []
  // Rounding each tick to the step's decimals keeps 0.30000000000000004 out of the labels.
  for (let i = first; i <= last; i++) ticks.push(Number((i * step).toFixed(decimals)) + 0)
  return { ticks, step, decimals }
}

/** A number with fixed decimals, with the region's decimal mark. */
export function formatTick(value: number, decimals: number, decimal: Decimal): string {
  const text = (value + 0).toFixed(decimals)
  return decimal === ',' ? text.replace('.', ',') : text
}

/** About how wide text is, in drawing units: system fonts average a little over half an em. */
export const textWidth = (text: string, size: number) => text.length * size * 0.56

/** Text cut to fit a width, ending in "…". */
export function clip(text: string, width: number, size: number): string {
  if (textWidth(text, size) <= width) return text
  const keep = Math.max(1, Math.floor(width / (size * 0.56)) - 1)
  return `${text.slice(0, keep)}…`
}

interface Resolved {
  lo: number
  hi: number
  ticks: Tick[]
  bands: string[] | null
}

function resolve(spec: AxisSpec, count: number, decimal: Decimal): Resolved {
  if (spec.kind === 'band') return { lo: -0.5, hi: spec.labels.length - 0.5, ticks: spec.labels.map((label, i) => ({ at: i, label })), bands: spec.labels }
  if (spec.kind === 'custom') return { lo: spec.lo, hi: spec.hi, ticks: spec.ticks.filter((tick) => tick.at >= spec.lo && tick.at <= spec.hi), bands: null }
  let { lo, hi } = spec
  if (!Number.isFinite(lo) || !Number.isFinite(hi)) [lo, hi] = [0, 1]
  if (spec.zero) {
    lo = Math.min(0, lo)
    hi = Math.max(0, hi)
  }
  if (hi === lo) {
    const half = lo === 0 ? 1 : Math.abs(lo) * 0.1
    ;[lo, hi] = spec.zero && lo === 0 ? [0, 1] : [lo - half, hi + half]
  }
  const pad = (spec.pad ?? 0.05) * (hi - lo)
  const domain = { lo: spec.zero && lo >= 0 ? lo : lo - pad, hi: spec.zero && hi <= 0 ? hi : hi + pad }
  const within = (tick: number) => tick >= domain.lo - 1e-9 * (domain.hi - domain.lo) && tick <= domain.hi + 1e-9 * (domain.hi - domain.lo)
  let { ticks, decimals } = niceTicks(domain.lo, domain.hi, count, spec.integer)
  // A padded range can leave only two round ticks inside; then use a finer step.
  if (ticks.filter(within).length < 3) ({ ticks, decimals } = niceTicks(domain.lo, domain.hi, count * 2, spec.integer))
  return { ...domain, ticks: ticks.filter(within).map((at) => ({ at, label: formatTick(at, decimals, decimal) })), bands: null }
}

/** The plot area and its axes, sized so the tick labels and titles fit. */
export function frame(options: FrameOptions): Frame {
  const { width, height, fontSize: size } = options
  const small = size * 0.92
  const yAxis = resolve(options.y, Math.max(3, Math.round(height / 55)), options.decimal)
  const xAxis = resolve(options.x, Math.max(3, Math.round(width / 80)), options.decimal)

  const yLabelWidth = Math.max(0, ...yAxis.ticks.map((tick) => textWidth(tick.label, small)))
  const left = Math.max(options.leftRoom ?? 0, Math.round((options.yTitle ? size * 1.9 : 4) + yLabelWidth + 10))
  const top = Math.round((options.title ? size * 2.4 : size * 0.9) + (options.subtitle ? size * 1.3 : 0) + (options.topRoom ?? 0))
  const bottom = Math.round(height - (size * 1.9 + (options.xTitle ? size * 1.5 : 0) + (options.bottomRoom ?? 0)))
  const lastLabel = xAxis.bands ? 0 : textWidth(xAxis.ticks.at(-1)?.label ?? '', small) / 2
  const right = Math.round(width - Math.max(14, lastLabel + 4, options.rightRoom ?? 0))

  const x = (value: number) => left + ((value - xAxis.lo) / (xAxis.hi - xAxis.lo)) * (right - left)
  const y = (value: number) => bottom - ((value - yAxis.lo) / (yAxis.hi - yAxis.lo)) * (bottom - top)
  const xBand = xAxis.bands ? (right - left) / xAxis.bands.length : 0

  const shapes: Shape[] = []
  if (options.title) shapes.push({ kind: 'text', part: 'title', x: width / 2, y: size * 1.3, text: clip(options.title, width - 8, size), color: 'text', anchor: 'middle', bold: true })
  if (options.subtitle) {
    const y = options.title ? size * 2.6 : size * 1.2
    shapes.push({ kind: 'text', part: 'subtitle', x: width / 2, y, text: clip(options.subtitle, width - 8, small), color: 'muted', anchor: 'middle', size: small })
  }
  if (options.grid !== false) {
    for (const tick of yAxis.ticks) shapes.push({ kind: 'line', part: 'grid', x1: left, y1: y(tick.at), x2: right, y2: y(tick.at), color: 'grid', width: 1 })
  }
  shapes.push(
    { kind: 'line', part: 'axis', x1: left, y1: top, x2: left, y2: bottom, color: 'axis', width: 1 },
    { kind: 'line', part: 'axis', x1: left, y1: bottom, x2: right, y2: bottom, color: 'axis', width: 1 },
  )
  for (const tick of yAxis.ticks) {
    const at = y(tick.at)
    shapes.push(
      { kind: 'line', x1: left - 4, y1: at, x2: left, y2: at, color: 'axis', width: 1 },
      { kind: 'text', part: 'y-tick', x: left - 7, y: at + small * 0.35, text: tick.label, color: 'muted', anchor: 'end', size: small },
    )
  }
  for (const tick of xAxis.ticks) {
    const at = x(tick.at)
    const label = xAxis.bands ? clip(tick.label, xBand - 6, small) : tick.label
    shapes.push(
      { kind: 'line', x1: at, y1: bottom, x2: at, y2: bottom + 4, color: 'axis', width: 1 },
      { kind: 'text', part: 'x-tick', x: at, y: bottom + 4 + small * 1.05, text: label, color: 'muted', anchor: 'middle', size: small },
    )
  }
  if (options.xTitle) {
    shapes.push({ kind: 'text', part: 'x-title', x: (left + right) / 2, y: height - size * 0.45, text: clip(options.xTitle, right - left, size), color: 'text', anchor: 'middle' })
  }
  if (options.yTitle) {
    shapes.push({ kind: 'text', part: 'y-title', x: size * 1.05, y: (top + bottom) / 2, text: clip(options.yTitle, bottom - top, size), color: 'text', anchor: 'middle', rotate: -90 })
  }
  return { shapes, x, y, xBand, left, right, top, bottom }
}
