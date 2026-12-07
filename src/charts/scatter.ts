// Points on two numeric axes: the scatterplot (with least-squares lines or connecting lines) and
// the bubble plot (each point a circle whose area is proportional to a third value). Groups get a
// color and a symbol each, named in a legend under the plot.
import { frame, niceTicks, textWidth, type Decimal } from './axes'
import { clipLine } from './geometry'
import { SERIES, type ColorRole, type Drawing, type Shape } from './shapes'
import { largest as largestOf, smallest } from '../data/extent'

export const SYMBOLS = ['circle', 'square', 'triangle', 'diamond'] as const
export type MarkerSymbol = (typeof SYMBOLS)[number]

/** Group i's color and symbol: four colors with circles, then the same with squares, and so on. */
export const groupStyle = (i: number): { color: ColorRole; symbol: MarkerSymbol } => ({ color: SERIES[i % SERIES.length], symbol: SYMBOLS[Math.floor(i / SERIES.length) % SYMBOLS.length] })

/** A point drawn as a symbol of about radius r. */
export function marker(symbol: MarkerSymbol, cx: number, cy: number, r: number, color: ColorRole, tip?: string, part = 'point'): Shape {
  const base = { part, fill: color, color: 'paper' as const, width: 0.6, ...(tip ? { tip } : {}) }
  switch (symbol) {
    case 'circle':
      return { kind: 'circle', cx, cy, r, ...base }
    case 'square': {
      const h = r * 0.88
      return { kind: 'polygon', points: [[cx - h, cy - h], [cx + h, cy - h], [cx + h, cy + h], [cx - h, cy + h]], ...base }
    }
    case 'triangle': {
      const h = r * 1.15
      return { kind: 'polygon', points: [[cx, cy - h], [cx + h, cy + h * 0.75], [cx - h, cy + h * 0.75]], ...base }
    }
    case 'diamond': {
      const h = r * 1.2
      return { kind: 'polygon', points: [[cx, cy - h], [cx + h, cy], [cx, cy + h], [cx - h, cy]], ...base }
    }
  }
}

export interface LegendEntry {
  name: string
  color: ColorRole
  symbol: MarkerSymbol
}

/** Legend entries side by side from x = left, wrapping before `right`; returns the shapes and the height used. */
export function legendShapes(entries: readonly LegendEntry[], left: number, right: number, top: number, size: number): { shapes: Shape[]; height: number } {
  const shapes: Shape[] = []
  let cursor = left
  let row = 0
  for (const entry of entries) {
    const itemWidth = 18 + textWidth(entry.name, size) + 18
    if (cursor + itemWidth > right && cursor > left) {
      row++
      cursor = left
    }
    const y = top + 8 + row * 20
    shapes.push(marker(entry.symbol, cursor + 6, y, 4.5, entry.color, undefined, 'legend'), { kind: 'text', x: cursor + 16, y: y + size * 0.35, text: entry.name, color: 'text', anchor: 'start' })
    cursor += itemWidth
  }
  return { shapes, height: entries.length ? (row + 1) * 20 + 6 : 0 }
}

export interface ScatterSeries {
  /** The group's name for the legend; null when the graph has one series. */
  name: string | null
  x: readonly number[]
  y: readonly number[]
  /** Bubble sizes (0 or more), for a bubble plot. */
  sizes?: readonly number[]
  /** Text beside each point, such as a bubble's name. */
  labels?: readonly (string | null)[]
  tip: (i: number) => string
  /** The least-squares line, drawn over the series' own x range. */
  line?: { intercept: number; slope: number; tip: string } | null
  /** Join the points from the smallest x to the largest. */
  connect?: boolean
}

export interface ScatterInput {
  title: string
  subtitle?: string
  xTitle: string
  yTitle: string
  label: string
  series: ScatterSeries[]
  decimal: Decimal
  /** For a bubble plot: the size variable's name and how to write a size, for the size key. */
  bubbles?: { name: string; format: (value: number) => string }
}

const FONT = 12
const POINT = 3.6
const BUBBLE = 26

/** Two or three round sizes for the bubble key, the largest at or below the largest bubble. */
export function keySizes(largest: number): number[] {
  if (!(largest > 0)) return []
  const { ticks } = niceTicks(0, largest, 4)
  const fit = ticks.filter((tick) => tick > 0 && tick <= largest * (1 + 1e-9))
  if (fit.length === 0) return [largest]
  const top = fit.at(-1)!
  return [...new Set([top, fit[Math.floor((fit.length - 1) / 2)], fit[0]])].sort((a, b) => b - a)
}

export function scatterDrawing(input: ScatterInput): Drawing {
  const width = 640
  const plotHeight = 420
  const xs = input.series.flatMap((s) => [...s.x])
  const ys = input.series.flatMap((s) => [...s.y])
  const bubble = input.bubbles !== undefined
  const largest = bubble ? largestOf(input.series.flatMap((s) => [...(s.sizes ?? [])]), 0) : 0
  const sizes = keySizes(largest)
  const keyWidth = bubble ? Math.max(80, textWidth(input.bubbles!.name, FONT * 0.92) + 16, ...sizes.map((s) => 2 * BUBBLE * Math.sqrt(s / largest) + 14 + textWidth(input.bubbles!.format(s), FONT * 0.92))) : 0
  const f = frame({
    width,
    height: plotHeight,
    fontSize: FONT,
    title: input.title,
    subtitle: input.subtitle,
    x: { kind: 'linear', lo: smallest(xs), hi: largestOf(xs), pad: bubble ? 0.1 : 0.05 },
    y: { kind: 'linear', lo: smallest(ys), hi: largestOf(ys), pad: bubble ? 0.1 : 0.06 },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
    rightRoom: bubble ? keyWidth + 16 : undefined,
  })
  const shapes: Shape[] = [...f.shapes]
  const box = { left: f.left, right: f.right, top: f.top, bottom: f.bottom }
  const grouped = input.series.length > 1 || input.series[0]?.name !== null

  input.series.forEach((series, k) => {
    const color: ColorRole = grouped ? groupStyle(k).color : 'point'
    if (series.connect && series.x.length > 1) {
      const order = series.x.map((_, i) => i).sort((a, b) => series.x[a] - series.x[b] || a - b)
      shapes.push({ kind: 'path', part: 'connect', points: order.map((i): [number, number] => [f.x(series.x[i]), f.y(series.y[i])]), color: grouped ? color : 'box', width: 1.5 })
    }
    if (series.line && series.x.length > 1) {
      const lo = smallest(series.x)
      const hi = largestOf(series.x)
      const segment = clipLine([f.x(lo), f.y(series.line.intercept + series.line.slope * lo)], [f.x(hi), f.y(series.line.intercept + series.line.slope * hi)], box)
      if (segment) {
        const [[x1, y1], [x2, y2]] = segment
        shapes.push({ kind: 'line', part: 'fit', x1, y1, x2, y2, color: grouped ? color : 'curve', width: 2, tip: series.line.tip })
      }
    }
  })

  if (bubble) {
    // Largest bubbles first, so smaller ones stay on top and visible.
    const all = input.series.flatMap((series, k) => series.x.map((x, i) => ({ series, k, i, x, y: series.y[i], size: series.sizes?.[i] ?? 0 })))
    all.sort((a, b) => b.size - a.size)
    const radius = (size: number) => Math.max(largest > 0 ? BUBBLE * Math.sqrt(size / largest) : 0, 1.5)
    for (const { series, k, i, x, y, size } of all) {
      const color = grouped ? groupStyle(k).color : 'box'
      shapes.push({ kind: 'circle', part: 'bubble', cx: f.x(x), cy: f.y(y), r: radius(size), fill: grouped ? null : 'boxFill', color, width: grouped ? 1.8 : 1.2, tip: series.tip(i) })
    }
    // Labels after every bubble, so no bubble hides one.
    for (const { series, i, x, y, size } of all) {
      const label = series.labels?.[i]
      if (label) shapes.push({ kind: 'text', part: 'bubble-label', x: f.x(x) + radius(size) + 3, y: f.y(y) + FONT * 0.32, text: label, color: 'text', anchor: 'start', size: FONT * 0.85 })
    }
    // The size key: reference bubbles with their sizes, right of the plot.
    const keyLeft = f.right + 16
    shapes.push({ kind: 'text', part: 'size-key', x: keyLeft, y: f.top + 4, text: input.bubbles!.name, color: 'text', anchor: 'start', bold: true, size: FONT * 0.92 })
    let cursor = f.top + 16
    for (const value of sizes) {
      const r = BUBBLE * Math.sqrt(value / largest)
      const cy = cursor + r
      shapes.push(
        { kind: 'circle', part: 'size-key', cx: keyLeft + BUBBLE, cy, r, fill: null, color: 'muted', width: 1 },
        { kind: 'text', x: keyLeft + 2 * BUBBLE + 8, y: cy + FONT * 0.32, text: input.bubbles!.format(value), color: 'muted', anchor: 'start', size: FONT * 0.92 },
      )
      cursor = cy + r + 8
    }
  } else {
    input.series.forEach((series, k) => {
      const { color, symbol } = grouped ? groupStyle(k) : { color: 'point' as ColorRole, symbol: 'circle' as MarkerSymbol }
      series.x.forEach((x, i) => shapes.push(marker(symbol, f.x(x), f.y(series.y[i]), POINT, color, series.tip(i))))
    })
  }

  let height = plotHeight
  if (grouped) {
    const legend = legendShapes(
      // Bubbles are circles whatever the group; their color tells groups apart.
      input.series.map((series, k) => ({ name: series.name ?? '', ...groupStyle(k), ...(bubble ? { symbol: 'circle' as const } : {}) })),
      f.left,
      width - 8,
      plotHeight + 2,
      FONT,
    )
    shapes.push(...legend.shapes)
    height += legend.height + 6
  }
  return { width, height, label: input.label, fontSize: FONT, shapes }
}
