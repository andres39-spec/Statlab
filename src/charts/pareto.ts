// Pareto charts: a bar per category from the largest down, the combined small categories last,
// and the cumulative percent as a line against a percent axis on the right (the left axis runs
// from zero to the total, so 100% meets the top). Long category names are written upward.
import { clip, frame, formatTick, textWidth, type Decimal } from './axes'
import type { Drawing, Shape } from './shapes'

export interface ParetoBarInput {
  label: string
  count: number
  /** The cumulative percent after this bar; null when the total is zero. */
  cumulative: number | null
  /** The bar that combines the remaining categories. */
  other: boolean
  tip: string
  cumulativeTip: string
}

export interface ParetoInput {
  title: string
  subtitle?: string
  label: string
  yTitle: string
  percentTitle: string
  bars: ParetoBarInput[]
  total: number
  decimal: Decimal
}

const WIDTH = 640
const HEIGHT = 380
const FONT = 12
/** The most room long category names take under the axis. */
const LABEL_ROOM = 130

export function paretoDrawing(input: ParetoInput): Drawing {
  const small = FONT * 0.92
  const count = Math.max(1, input.bars.length)
  const percentWidth = textWidth('100%', small)
  const rightRoom = Math.round(percentWidth + 12 + FONT * 1.9)
  // Write the names upward when one of them does not fit across its bar.
  const band = (WIDTH - 70 - rightRoom) / count
  const upward = input.bars.some((bar) => textWidth(bar.label, small) > band - 6)
  const longest = Math.max(0, ...input.bars.map((bar) => textWidth(bar.label, small)))
  const bottomRoom = upward ? Math.min(LABEL_ROOM, longest) + 4 - small * 1.05 : 0
  const integer = input.bars.every((bar) => Number.isInteger(bar.count))
  const f = frame({
    width: WIDTH,
    height: HEIGHT + bottomRoom,
    fontSize: FONT,
    title: input.title,
    subtitle: input.subtitle,
    x: { kind: 'band', labels: input.bars.map((bar) => (upward ? '' : bar.label)) },
    y: { kind: 'linear', lo: 0, hi: input.total > 0 ? input.total : Math.max(0, ...input.bars.map((bar) => bar.count)), pad: 0, zero: true, integer },
    yTitle: input.yTitle,
    decimal: input.decimal,
    rightRoom,
    bottomRoom,
  })
  const shapes: Shape[] = f.shapes.filter((shape) => !(shape.kind === 'text' && shape.part === 'x-tick' && shape.text === ''))
  if (upward) {
    input.bars.forEach((bar, k) => {
      shapes.push({ kind: 'text', part: 'x-tick', x: f.x(k) + small * 0.35, y: f.bottom + 6, text: clip(bar.label, LABEL_ROOM, small), color: 'muted', anchor: 'end', size: small, rotate: -90 })
    })
  }

  // The bars.
  const zero = f.y(0)
  input.bars.forEach((bar, k) => {
    const w = f.xBand * 0.82
    const y = f.y(Math.max(0, bar.count))
    shapes.push({ kind: 'rect', part: bar.other ? 'other' : 'bar', x: f.x(k) - w / 2, y, w, h: Math.max(0, zero - y), fill: bar.other ? 'grid' : 'boxFill', color: bar.other ? 'muted' : 'box', width: 1, tip: bar.tip })
  })

  // The percent axis on the right, 0% at the bottom and 100% at the total.
  if (input.total > 0) {
    shapes.push({ kind: 'line', part: 'axis', x1: f.right, y1: f.top, x2: f.right, y2: f.bottom, color: 'axis', width: 1 })
    for (let percent = 0; percent <= 100; percent += 20) {
      const y = f.y((input.total * percent) / 100)
      shapes.push(
        { kind: 'line', x1: f.right, y1: y, x2: f.right + 4, y2: y, color: 'axis', width: 1 },
        { kind: 'text', part: 'percent-tick', x: f.right + 7, y: y + small * 0.35, text: `${formatTick(percent, 0, input.decimal)}%`, color: 'muted', anchor: 'start', size: small },
      )
    }
    shapes.push({ kind: 'text', part: 'percent-title', x: WIDTH - FONT * 0.6, y: (f.top + f.bottom) / 2, text: clip(input.percentTitle, f.bottom - f.top, FONT), color: 'text', anchor: 'middle', rotate: -90 })

    // The cumulative percent, at the middle of each bar.
    const points = input.bars.flatMap((bar, k): [number, number][] => (bar.cumulative === null ? [] : [[f.x(k), f.y((input.total * bar.cumulative) / 100)]]))
    if (points.length > 1) shapes.push({ kind: 'path', part: 'cumulative', points, color: 'curve', width: 1.6 })
    input.bars.forEach((bar, k) => {
      if (bar.cumulative === null) return
      shapes.push({ kind: 'circle', part: 'cumulative-point', cx: f.x(k), cy: f.y((input.total * bar.cumulative) / 100), r: 3, fill: 'curve', color: 'paper', width: 0.6, tip: bar.cumulativeTip })
    })
  }
  return { width: WIDTH, height: HEIGHT + bottomRoom, label: input.label, fontSize: FONT, shapes }
}
