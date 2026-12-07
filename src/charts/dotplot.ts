// A dotplot: one dot per value, stacked in narrow intervals along a shared horizontal scale, one
// row of stacks per variable or group. When the tallest stack would not fit, each dot stands for
// several values, and the drawing says how many.
import { clip, frame, textWidth, type Decimal } from './axes'
import type { Drawing, Shape } from './shapes'
import { largest, smallest } from '../data/extent'

export interface DotStacks {
  /** The row's name, shown left of it when there are several rows. */
  name: string
  centers: readonly number[]
  counts: readonly number[]
  /** What one stack shows: its interval and count. */
  tip: (center: number, count: number) => string
}

export interface DotplotInput {
  title: string
  xTitle: string
  label: string
  /** The width of the intervals. */
  width: number
  rows: DotStacks[]
  decimal: Decimal
}

const FONT = 12
const WIDTH = 640

export function dotplotDrawing(input: DotplotInput): { drawing: Drawing; perDot: number } {
  const several = input.rows.length > 1
  const centers = input.rows.flatMap((row) => [...row.centers])
  const lo = smallest(centers) - input.width / 2
  const hi = largest(centers) + input.width / 2
  const labelRoom = several ? Math.min(150, Math.max(...input.rows.map((row) => textWidth(row.name, FONT * 0.92))) + 14) : 0
  const layout = (height: number) =>
    frame({
      width: WIDTH,
      height,
      fontSize: FONT,
      title: input.title,
      x: { kind: 'linear', lo, hi, pad: 0.03 },
      y: { kind: 'custom', lo: 0, hi: 1, ticks: [] },
      xTitle: input.xTitle,
      decimal: input.decimal,
      grid: false,
      leftRoom: several ? labelRoom + 6 : 14,
    })
  // Dots as wide as an interval, between 3 and 10 units across; the horizontal scale does not
  // depend on the height, so a first layout gives their size.
  const probe = layout(400)
  const step = Math.abs(probe.x(input.width) - probe.x(0))
  const d = Math.max(3, Math.min(10, step * 0.92))
  // Rows as tall as the tallest stack needs, within limits; past the limit each dot stands for several values.
  const tallest = largest(input.rows.flatMap((row) => [...row.counts]), 1)
  const most = several ? Math.max(44, Math.min(150, 460 / input.rows.length)) : 240
  const perDot = Math.ceil(tallest / Math.max(1, Math.floor((most - 6) / d)))
  const wanted = Math.max(several ? 36 : 90, Math.min(most, Math.ceil(tallest / perDot) * d + 16))
  const margins = probe.top + (400 - probe.bottom)
  const height = Math.round(margins + wanted * input.rows.length)
  const f = layout(height)
  const shapes: Shape[] = [...f.shapes]
  const rowHeight = (f.bottom - f.top) / input.rows.length

  input.rows.forEach((row, r) => {
    const base = f.top + rowHeight * (r + 1)
    if (several) {
      if (r < input.rows.length - 1) shapes.push({ kind: 'line', part: 'row-line', x1: f.left, y1: base, x2: f.right, y2: base, color: 'grid', width: 1 })
      // The name level with the bottom dots, where the eye starts reading the row.
      shapes.push({ kind: 'text', part: 'row-label', x: f.left - 8, y: base - d / 2 - 1 + FONT * 0.32, text: clip(row.name, labelRoom, FONT * 0.92), color: 'text', anchor: 'end', size: FONT * 0.92 })
    }
    row.centers.forEach((center, i) => {
      const dots = Math.ceil(row.counts[i] / perDot)
      const tip = row.tip(center, row.counts[i])
      for (let k = 0; k < dots; k++) {
        shapes.push({ kind: 'circle', part: 'dot', cx: f.x(center), cy: base - d / 2 - 1 - k * d, r: d / 2 - 0.4, fill: 'point', color: 'paper', width: 0.4, tip })
      }
    })
  })
  return { drawing: { width: WIDTH, height, label: input.label, fontSize: FONT, shapes }, perDot }
}
