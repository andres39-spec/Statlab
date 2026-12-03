// Bar charts: a bar per category on a baseline at zero, or a group of bars per category, side by
// side (clustered) or stacked, each group's bars in a color of their own with a legend under the
// plot. Values can be written on the bars. Long category names are written upward.
import { clip, frame, textWidth, type Decimal } from './axes'
import type { ColorRole, Drawing, Shape } from './shapes'

export interface BarSeries {
  name: string
  color: ColorRole
}

export interface BarChartInput {
  title: string
  subtitle?: string
  /** What the chart shows, for screen readers. */
  label: string
  /** The category variable along the axis. */
  xTitle?: string
  yTitle: string
  categories: string[]
  /** The bars within each category, with a legend; null for one bar per category. */
  series: BarSeries[] | null
  /** The legend's heading, such as the second category variable's name. */
  legendTitle?: string
  stacked: boolean
  /** Each bar's height by category and series; null draws no bar. */
  values: (number | null)[][]
  /** Each bar's tooltip. */
  tips: string[][]
  /** Text written on each bar, or null to write none. */
  texts: (string | null)[][] | null
  /** Whole-number steps on the axis, as for counts. */
  integer: boolean
  decimal: Decimal
}

const WIDTH = 640
const HEIGHT = 380
const FONT = 12
/** The most room long category names take under the axis. */
const LABEL_ROOM = 130
/** The surface gap between adjacent bars and stacked segments. */
const GAP = 2

/** Swatches and names side by side under the plot, wrapping before `right`; returns the shapes and the height used. */
function legend(title: string | undefined, series: readonly BarSeries[], left: number, right: number, top: number): { shapes: Shape[]; height: number } {
  const shapes: Shape[] = []
  let cursor = left
  let row = 0
  const place = (width: number) => {
    if (cursor + width > right && cursor > left) {
      row++
      cursor = left
    }
    return top + 8 + row * 20
  }
  if (title) {
    const width = textWidth(title, FONT) + 14
    const y = place(width)
    shapes.push({ kind: 'text', part: 'legend-title', x: cursor, y: y + FONT * 0.35, text: clip(title, right - left, FONT), color: 'text', anchor: 'start', bold: true })
    cursor += width
  }
  for (const entry of series) {
    const name = clip(entry.name, 200, FONT)
    const width = 18 + textWidth(name, FONT) + 18
    const y = place(width)
    shapes.push(
      { kind: 'rect', part: 'legend', x: cursor, y: y - 5, w: 10, h: 10, fill: entry.color, color: entry.color, width: 0 },
      { kind: 'text', x: cursor + 15, y: y + FONT * 0.35, text: name, color: 'text', anchor: 'start' },
    )
    cursor += width
  }
  return { shapes, height: (row + 1) * 20 + 6 }
}

export function barChartDrawing(input: BarChartInput): Drawing {
  const small = FONT * 0.92
  const count = Math.max(1, input.categories.length)
  const k = input.series?.length ?? 1

  // The axis runs from the lowest to the highest bar (or stack), always through zero.
  let lo = 0
  let hi = 0
  for (const row of input.values) {
    if (input.stacked) {
      lo = Math.min(lo, row.reduce<number>((sum, v) => sum + Math.min(0, v ?? 0), 0))
      hi = Math.max(hi, row.reduce<number>((sum, v) => sum + Math.max(0, v ?? 0), 0))
    } else for (const v of row) if (v !== null) [lo, hi] = [Math.min(lo, v), Math.max(hi, v)]
  }

  // Write the names upward when one of them does not fit across its band.
  const band = (WIDTH - 80) / count
  const upward = input.categories.some((name) => textWidth(name, small) > band - 6)
  const longest = Math.max(0, ...input.categories.map((name) => textWidth(name, small)))
  const bottomRoom = upward ? Math.min(LABEL_ROOM, longest) + 4 - small * 1.05 : 0
  const f = frame({
    width: WIDTH,
    height: HEIGHT + bottomRoom,
    fontSize: FONT,
    title: input.title,
    subtitle: input.subtitle,
    x: { kind: 'band', labels: input.categories.map((name) => (upward ? '' : name)) },
    // Room above the bars (and below negative ones) for the values written on them.
    y: { kind: 'linear', lo, hi, pad: input.texts ? 0.09 : 0.04, zero: true, integer: input.integer },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
    bottomRoom,
  })
  const shapes: Shape[] = f.shapes.filter((shape) => !(shape.kind === 'text' && shape.part === 'x-tick' && shape.text === ''))
  if (upward) {
    input.categories.forEach((name, c) => {
      shapes.push({ kind: 'text', part: 'x-tick', x: f.x(c) + small * 0.35, y: f.bottom + 6, text: clip(name, LABEL_ROOM, small), color: 'muted', anchor: 'end', size: small, rotate: -90 })
    })
  }
  const zero = f.y(0)
  if (lo < 0) shapes.push({ kind: 'line', part: 'zero', x1: f.left, y1: zero, x2: f.right, y2: zero, color: 'muted', width: 1 })

  const style = (j: number): { fill: ColorRole; color: ColorRole; width: number } =>
    input.series ? { fill: input.series[j].color, color: input.series[j].color, width: 0 } : { fill: 'boxFill', color: 'box', width: 1 }
  const above = (text: string, x: number, value: number, width: number) => {
    if (textWidth(text, small) > width + 8) return
    const y = value >= 0 ? f.y(value) - 4 : f.y(value) + small + 2
    shapes.push({ kind: 'text', part: 'bar-value', x, y, text, color: 'text', anchor: 'middle', size: small })
  }

  input.values.forEach((row, c) => {
    const center = f.x(c)
    if (input.stacked) {
      const w = f.xBand * 0.62
      let up = 0
      let down = 0
      row.forEach((value, j) => {
        if (value === null || value === 0) return
        const from = value > 0 ? up : down
        const to = from + value
        if (value > 0) up = to
        else down = to
        const [yTop, yBottom] = [f.y(Math.max(from, to)), f.y(Math.min(from, to))]
        // A gap of the surface between segments: each gives up a pixel at either end.
        const h = Math.max(0.5, yBottom - yTop - (k > 1 ? GAP : 0))
        const y = yTop + (k > 1 ? GAP / 2 : 0)
        shapes.push({ kind: 'rect', part: 'bar', x: center - w / 2, y, w, h, ...style(j), tip: input.tips[c][j] })
        const text = input.texts?.[c][j]
        if (!text) return
        if (k === 1) above(text, center, to, w)
        else if (h >= small + 3 && textWidth(text, small) <= w - 4) {
          shapes.push({ kind: 'text', part: 'bar-value', x: center, y: y + h / 2 + small * 0.35, text, color: 'paper', anchor: 'middle', size: small, bold: true })
        }
      })
    } else {
      const group = f.xBand * 0.82
      const w = group / k
      row.forEach((value, j) => {
        if (value === null) return
        const x = center - group / 2 + j * w
        const [yTop, yBottom] = value >= 0 ? [f.y(value), zero] : [zero, f.y(value)]
        const inset = k > 1 ? GAP / 2 : 0
        shapes.push({ kind: 'rect', part: 'bar', x: x + inset, y: yTop, w: w - 2 * inset, h: Math.max(0, yBottom - yTop), ...style(j), tip: input.tips[c][j] })
        const text = input.texts?.[c][j]
        if (text) above(text, x + w / 2, value, w)
      })
    }
  })

  let height = HEIGHT + bottomRoom
  if (input.series) {
    const key = legend(input.legendTitle, input.series, f.left, WIDTH - 8, height - 2)
    shapes.push(...key.shapes)
    height += key.height
  }
  return { width: WIDTH, height, label: input.label, fontSize: FONT, shapes }
}
