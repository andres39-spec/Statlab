// Capability graphs: the histogram against the specification limits with the normal curves for σ
// within (dashed) and σ overall (solid); the capability plot, where the process spread within and
// overall sits over the tolerance; and the plot of the latest subgroups' values that the capability
// summary shows under its control charts.
import { normalPdf } from '../data/distributions'
import { frame, niceTicks, textWidth, type Decimal, type Tick } from './axes'
import type { Bins } from './histogram'
import type { ColorRole, Drawing, Shape } from './shapes'

export interface SpecLimits {
  lsl: number | null
  usl: number | null
  target: number | null
}

export interface CapabilityHistogramInput extends SpecLimits {
  title: string
  xTitle?: string
  yTitle: string
  label: string
  bins: Bins
  /** The values counted, which scales the curves to the bars. */
  n: number
  /** The mean the curves are centered on. */
  mean: number | null
  within: number | null
  overall: number | null
  names: { lsl: string; usl: string; target: string; within: string; overall: string }
  tip: (lo: number, hi: number, count: number) => string
  decimal: Decimal
  width?: number
  height?: number
}

const FONT = 12

/** A legend in one row, centered at y: a short solid or dashed line before each name. */
function legend(items: readonly { text: string; color: ColorRole; dash: boolean }[], center: number, y: number): Shape[] {
  const small = FONT * 0.92
  const widths = items.map((item) => 30 + textWidth(item.text, small))
  let x = center - (widths.reduce((a, b) => a + b, 0) + 18 * (items.length - 1)) / 2
  const shapes: Shape[] = []
  items.forEach((item, i) => {
    shapes.push(
      { kind: 'line', part: 'legend', x1: x, y1: y - 4, x2: x + 24, y2: y - 4, color: item.color, width: 2, dash: item.dash },
      { kind: 'text', x: x + 30, y, text: item.text, color: 'text', size: small },
    )
    x += widths[i] + 18
  })
  return shapes
}

/** Vertical lines at the limits and target, named just inside the top of the plot. */
function specLines(spec: SpecLimits, names: { lsl: string; usl: string; target: string }, x: (value: number) => number, top: number, bottom: number): Shape[] {
  const shapes: Shape[] = []
  const marks: [number | null, string, ColorRole][] = [
    [spec.lsl, names.lsl, 'limit'],
    [spec.target, names.target, 'center'],
    [spec.usl, names.usl, 'limit'],
  ]
  for (const [value, name, color] of marks) {
    if (value === null) continue
    const at = x(value)
    shapes.push(
      { kind: 'line', part: 'spec', x1: at, y1: top, x2: at, y2: bottom, color, width: 1.5, dash: true },
      { kind: 'text', part: 'spec-label', x: at, y: top - 4, text: name, color, anchor: 'middle', size: FONT * 0.92, bold: true },
    )
  }
  return shapes
}

export function capabilityHistogram(input: CapabilityHistogramInput): Drawing {
  const width = input.width ?? 560
  const height = input.height ?? 360
  const { edges, counts } = input.bins
  const barWidth = edges.length > 1 ? edges[1] - edges[0] : 1
  const curves: { sigma: number; color: ColorRole; dash: boolean; text: string }[] = []
  if (input.mean !== null) {
    if (input.overall !== null && input.overall > 0) curves.push({ sigma: input.overall, color: 'curve', dash: false, text: input.names.overall })
    if (input.within !== null && input.within > 0) curves.push({ sigma: input.within, color: 'text', dash: true, text: input.names.within })
  }
  const mean = input.mean ?? 0
  const height1 = (sigma: number, x: number) => (normalPdf(x, mean, sigma) ?? 0) * input.n * barWidth
  // The axis covers the bars, the limits and target, and the curves to 3.5σ.
  const xs = [edges[0], edges.at(-1), input.lsl, input.usl, input.target].filter((v): v is number => v !== null && v !== undefined)
  for (const { sigma } of curves) xs.push(mean - 3.5 * sigma, mean + 3.5 * sigma)
  const lo = xs.length ? Math.min(...xs) : 0
  const hi = xs.length ? Math.max(...xs) : 1
  let top = Math.max(0, ...counts)
  for (const { sigma } of curves) top = Math.max(top, height1(sigma, mean))
  const f = frame({
    width,
    height,
    fontSize: FONT,
    title: input.title,
    x: { kind: 'linear', lo, hi, pad: 0.03 },
    // Room above the bars for the limits' names.
    y: { kind: 'linear', lo: 0, hi: top || 1, zero: true, integer: top >= 4, pad: 0.16 },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
    topRoom: curves.length ? FONT * 1.4 : 0,
  })
  const shapes: Shape[] = [...f.shapes]
  counts.forEach((count, i) => {
    if (count === 0) return
    const x1 = f.x(edges[i])
    const x2 = f.x(edges[i + 1])
    shapes.push({ kind: 'rect', part: 'bar', x: x1, y: f.y(count), w: x2 - x1, h: f.y(0) - f.y(count), fill: 'boxFill', color: 'box', width: 1, tip: input.tip(edges[i], edges[i + 1], count) })
  })
  const [from, to] = [lo - 0.03 * (hi - lo), hi + 0.03 * (hi - lo)]
  for (const { sigma, color, dash } of curves) {
    const points: [number, number][] = Array.from({ length: 161 }, (_, i) => {
      const x = from + ((to - from) * i) / 160
      return [f.x(x), f.y(height1(sigma, x))]
    })
    shapes.push({ kind: 'path', part: dash ? 'within' : 'overall', points, color, width: 2, dash })
  }
  shapes.push(...specLines(input, input.names, f.x, f.top + FONT + 2, f.bottom))
  if (curves.length) shapes.push(...legend(curves, (f.left + f.right) / 2, f.top - FONT * 0.6))
  return { width, height, label: input.label, fontSize: FONT, shapes }
}

export interface CapabilityPlotInput extends SpecLimits {
  title: string
  label: string
  mean: number | null
  within: number | null
  overall: number | null
  /** The spread drawn on each side of the mean, in σ: half the tolerance setting (3 for 6σ). */
  half: number
  names: { within: string; overall: string; specs: string }
  tip: { within: string; overall: string; specs: string }
  decimal: Decimal
  width?: number
}

/** The process spread within and overall (mean ± half·σ) above the specification, on one axis. */
export function capabilityPlot(input: CapabilityPlotInput): Drawing {
  const width = input.width ?? 560
  type Row = { name: string; low: number | null; high: number | null; mark: number | null; tip: string; color: ColorRole }
  const spread = (sigma: number | null): [number | null, number | null] =>
    input.mean !== null && sigma !== null && sigma > 0 ? [input.mean - input.half * sigma, input.mean + input.half * sigma] : [null, null]
  const rows: Row[] = [
    { name: input.names.within, low: spread(input.within)[0], high: spread(input.within)[1], mark: input.mean, tip: input.tip.within, color: 'text' },
    { name: input.names.overall, low: spread(input.overall)[0], high: spread(input.overall)[1], mark: input.mean, tip: input.tip.overall, color: 'curve' },
    { name: input.names.specs, low: input.lsl, high: input.usl, mark: input.target, tip: input.tip.specs, color: 'limit' },
  ]
  const values = rows.flatMap((row) => [row.low, row.high, row.mark]).filter((v): v is number => v !== null)
  const lo = values.length ? Math.min(...values) : 0
  const hi = values.length ? Math.max(...values) : 1
  const height = 46 + rows.length * 32
  const f = frame({
    width,
    height,
    fontSize: FONT,
    subtitle: input.title,
    x: { kind: 'linear', lo, hi, pad: 0.06 },
    y: { kind: 'band', labels: rows.map((row) => row.name).reverse() },
    decimal: input.decimal,
    grid: false,
  })
  const shapes: Shape[] = [...f.shapes]
  rows.forEach((row, i) => {
    const y = f.y(rows.length - 1 - i)
    if (row.low === null && row.high === null) return
    // A one-sided specification runs off the plot on its open side.
    const x1 = row.low === null ? f.left : f.x(row.low)
    const x2 = row.high === null ? f.right : f.x(row.high)
    shapes.push({ kind: 'line', part: 'interval', x1, y1: y, x2, y2: y, color: row.color, width: 2.5, tip: row.tip })
    if (row.low !== null) shapes.push({ kind: 'line', x1, y1: y - 7, x2: x1, y2: y + 7, color: row.color, width: 2.5 })
    if (row.high !== null) shapes.push({ kind: 'line', x1: x2, y1: y - 7, x2, y2: y + 7, color: row.color, width: 2.5 })
    if (row.mark !== null) shapes.push({ kind: 'line', part: 'mark', x1: f.x(row.mark), y1: y - 4, x2: f.x(row.mark), y2: y + 4, color: row.color, width: 2 })
  })
  return { width, height, label: input.label, fontSize: FONT, shapes }
}

export interface LastSubgroupsInput {
  title: string
  xTitle: string
  yTitle: string
  label: string
  /** The number of the first subgroup shown, counting from 1. */
  first: number
  subgroups: readonly (readonly number[])[]
  /** Single values are joined by a line. */
  individuals: boolean
  /** A reference line, such as the mean of all the data. */
  center: number | null
  /** Names under the subgroups, by subgroup number counting from 1 (such as their IDs); null for the numbers. */
  xLabels?: readonly string[] | null
  tip: (subgroup: number, value: number) => string
  decimal: Decimal
  width?: number
  height?: number
  leftRoom?: number
}

/** Each of the latest subgroups' values above its subgroup's number. */
export function lastSubgroupsPlot(input: LastSubgroupsInput): Drawing {
  const width = input.width ?? 560
  const height = input.height ?? 260
  const values = input.subgroups.flat()
  if (input.center !== null) values.push(input.center)
  const count = Math.max(1, input.subgroups.length)
  const last = input.first + count - 1
  const labels = input.xLabels ?? null
  const ticks: Tick[] = niceTicks(input.first, last, Math.max(3, Math.round(width / (labels ? 110 : 80))), true)
    .ticks.filter((at) => at >= input.first && at <= last)
    .map((at) => ({ at, label: labels ? labels[at - 1] || '*' : String(at) }))
  const f = frame({
    width,
    height,
    fontSize: FONT,
    title: input.title,
    x: { kind: 'custom', lo: input.first - 0.5, hi: last + 0.5, ticks },
    y: { kind: 'linear', lo: values.length ? Math.min(...values) : 0, hi: values.length ? Math.max(...values) : 1, pad: 0.08 },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
    leftRoom: input.leftRoom,
  })
  const shapes: Shape[] = [...f.shapes]
  if (input.center !== null) shapes.push({ kind: 'line', part: 'center', x1: f.left, y1: f.y(input.center), x2: f.right, y2: f.y(input.center), color: 'center', width: 1.5, dash: true })
  if (input.individuals) {
    // Runs of consecutive values, broken where one is missing.
    let run: [number, number][] = []
    const flush = () => {
      if (run.length > 1) shapes.push({ kind: 'path', part: 'series', points: run, color: 'point', width: 1.25 })
      run = []
    }
    input.subgroups.forEach((group, i) => {
      if (group.length === 0) flush()
      else run.push([f.x(input.first + i), f.y(group[0])])
    })
    flush()
  }
  input.subgroups.forEach((group, i) => {
    for (const value of group) {
      shapes.push({ kind: 'circle', part: 'point', cx: f.x(input.first + i), cy: f.y(value), r: 3.2, fill: 'point', color: 'paper', width: 0.75, tip: input.tip(input.first + i, value) })
    }
  })
  return { width, height, label: input.label, fontSize: FONT, shapes }
}
