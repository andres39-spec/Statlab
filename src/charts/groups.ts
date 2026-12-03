// Graphs of several groups side by side on one value axis: boxplots and individual value plots.
import { frame, type Decimal, type Frame } from './axes'
import type { Drawing, Shape } from './shapes'

export interface GroupFrameInput {
  title: string
  subtitle?: string
  /** The name of the group column under the axis, when the groups come from one. */
  xTitle?: string
  yTitle?: string
  label: string
  /** Under each box or column of points. */
  labels: string[]
  /** The values the axis must show. */
  lo: number
  hi: number
  decimal: Decimal
}

/** Wide enough for every group to get some room: 560 wide, more for many groups. */
const widthFor = (groups: number) => Math.min(1100, Math.max(560, 90 + groups * 56))

function groupFrame(input: GroupFrameInput): { f: Frame; width: number; height: number } {
  const width = widthFor(input.labels.length)
  const height = 380
  const f = frame({
    width,
    height,
    fontSize: 12,
    title: input.title,
    subtitle: input.subtitle,
    x: { kind: 'band', labels: input.labels },
    y: { kind: 'linear', lo: input.lo, hi: input.hi, pad: 0.06 },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
  })
  return { f, width, height }
}

/** A diamond at the mean, as the summary plot draws it. */
export function meanMark(cx: number, cy: number, tip: string): Shape {
  const r = 5
  return { kind: 'polygon', part: 'mean', points: [[cx, cy - r], [cx + r, cy], [cx, cy + r], [cx - r, cy]], fill: 'mean', color: 'paper', width: 1, tip }
}

export interface VerticalBox {
  q1: number
  median: number
  q3: number
  low: number
  high: number
  mean: number | null
  outliers: readonly number[]
  /** For the box: its quartiles and count. */
  tip: string
  outlierTip: (value: number) => string
  meanTip: string
}

/** Boxes side by side; a group with no values gets an empty slot. */
export function boxplotDrawing(input: GroupFrameInput & { boxes: (VerticalBox | null)[] }): Drawing {
  const { f, width, height } = groupFrame(input)
  const shapes: Shape[] = [...f.shapes]
  const half = Math.min(f.xBand * 0.3, 34)
  input.boxes.forEach((box, i) => {
    if (!box) return
    const cx = f.x(i)
    const cap = half / 2
    shapes.push(
      { kind: 'line', part: 'whisker', x1: cx, y1: f.y(box.low), x2: cx, y2: f.y(box.q1), color: 'box', width: 1.5 },
      { kind: 'line', part: 'whisker', x1: cx, y1: f.y(box.q3), x2: cx, y2: f.y(box.high), color: 'box', width: 1.5 },
      { kind: 'line', x1: cx - cap, y1: f.y(box.low), x2: cx + cap, y2: f.y(box.low), color: 'box', width: 1.5 },
      { kind: 'line', x1: cx - cap, y1: f.y(box.high), x2: cx + cap, y2: f.y(box.high), color: 'box', width: 1.5 },
      { kind: 'rect', part: 'box', x: cx - half, y: f.y(box.q3), w: 2 * half, h: Math.max(1, f.y(box.q1) - f.y(box.q3)), fill: 'boxFill', color: 'box', width: 1.5, tip: box.tip },
      { kind: 'line', part: 'median', x1: cx - half, y1: f.y(box.median), x2: cx + half, y2: f.y(box.median), color: 'box', width: 2.5 },
    )
    for (const value of box.outliers) {
      shapes.push({ kind: 'circle', part: 'outlier', cx, cy: f.y(value), r: 3.5, fill: null, color: 'mean', width: 1.5, tip: box.outlierTip(value) })
    }
    if (box.mean !== null) shapes.push(meanMark(cx, f.y(box.mean), box.meanTip))
  })
  return { width, height, label: input.label, fontSize: 12, shapes }
}

/**
 * Horizontal offsets, in drawing units, that keep points with the same or nearly the same height
 * from hiding each other: points closer than `size` vertically are set side by side, centred on
 * the group, no wider than `room`. `heights` must be sorted.
 */
export function sideBySide(heights: readonly number[], size: number, room: number): number[] {
  const offsets = new Array<number>(heights.length).fill(0)
  let start = 0
  while (start < heights.length) {
    let end = start + 1
    while (end < heights.length && Math.abs(heights[end] - heights[start]) < size) end++
    const count = end - start
    const step = count > 1 ? Math.min(size, room / (count - 1)) : 0
    for (let j = 0; j < count; j++) offsets[start + j] = (j - (count - 1) / 2) * step
    start = end
  }
  return offsets
}

export interface PointGroup {
  /** Sorted. */
  values: readonly number[]
  mean: number | null
  tip: (value: number) => string
  meanTip: string
}

/** Every value as a point over its group; equal values side by side. */
export function individualValueDrawing(input: GroupFrameInput & { groups: PointGroup[] }): Drawing {
  const { f, width, height } = groupFrame(input)
  const shapes: Shape[] = [...f.shapes]
  const r = 3.2
  const room = Math.max(0, f.xBand * 0.8 - 2 * r)
  input.groups.forEach((group, i) => {
    const cx = f.x(i)
    const heights = group.values.map((value) => f.y(value))
    // Sorted values give heights in reverse order; offsets only need them in order either way.
    const offsets = sideBySide(heights, 2 * r + 0.6, room)
    group.values.forEach((value, j) => {
      shapes.push({ kind: 'circle', part: 'point', cx: cx + offsets[j], cy: heights[j], r, fill: 'point', color: 'paper', width: 0.6, tip: group.tip(value) })
    })
    if (group.mean !== null) shapes.push(meanMark(cx, f.y(group.mean), group.meanTip))
  })
  return { width, height, label: input.label, fontSize: 12, shapes }
}

export interface IntervalMark {
  mean: number
  lower: number | null
  upper: number | null
  /** The values behind the interval, sorted, drawn faintly beside it. */
  values?: readonly number[]
  /** For the mean and interval: their values. */
  tip: string
  valueTip?: (value: number) => string
}

/** Each group's mean as a dot with its interval as a bar with caps; optionally the data beside it. */
export function intervalDrawing(input: GroupFrameInput & { marks: (IntervalMark | null)[] }): Drawing {
  const { f, width, height } = groupFrame(input)
  const shapes: Shape[] = [...f.shapes]
  const cap = Math.min(f.xBand * 0.18, 14)
  const r = 2.6
  input.marks.forEach((mark, i) => {
    if (!mark) return
    const showData = mark.values !== undefined && mark.values.length > 0
    // With the data shown, the points sit left of center and the interval right of it.
    const cx = f.x(i) + (showData ? Math.min(f.xBand * 0.14, 16) : 0)
    if (showData) {
      const px = f.x(i) - Math.min(f.xBand * 0.14, 16)
      const heights = mark.values!.map((value) => f.y(value))
      const offsets = sideBySide(heights, 2 * r + 0.4, Math.max(0, f.xBand * 0.22))
      mark.values!.forEach((value, j) => {
        shapes.push({ kind: 'circle', part: 'value', cx: px + offsets[j], cy: heights[j], r, fill: 'boxFill', color: 'muted', width: 0.8, ...(mark.valueTip ? { tip: mark.valueTip(value) } : {}) })
      })
    }
    if (mark.lower !== null && mark.upper !== null) {
      const top = f.y(mark.upper)
      const bottom = f.y(mark.lower)
      shapes.push(
        { kind: 'line', part: 'interval', x1: cx, y1: top, x2: cx, y2: bottom, color: 'box', width: 2, tip: mark.tip },
        { kind: 'line', part: 'cap', x1: cx - cap, y1: top, x2: cx + cap, y2: top, color: 'box', width: 2 },
        { kind: 'line', part: 'cap', x1: cx - cap, y1: bottom, x2: cx + cap, y2: bottom, color: 'box', width: 2 },
      )
    }
    shapes.push({ kind: 'circle', part: 'mean', cx, cy: f.y(mark.mean), r: 4.5, fill: 'box', color: 'paper', width: 1.2, tip: mark.tip })
  })
  return { width, height, label: input.label, fontSize: 12, shapes }
}
