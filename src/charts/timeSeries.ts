// Time series plots: each series's values in worksheet order, joined by lines, with a gap where a
// value is missing. The time axis counts 1, 2, 3… or shows a stamp column's labels at round positions.
import { frame, niceTicks, type Decimal, type Tick } from './axes'
import { SERIES, type Drawing, type Shape } from './shapes'

export interface TimeSeriesLine {
  name: string
  values: readonly (number | null)[]
  /** Tooltip of a point: its position (or stamp) and value. */
  tip: (index: number, value: number) => string
}

export interface TimeSeriesInput {
  title: string
  subtitle?: string
  xTitle: string
  yTitle?: string
  label: string
  series: TimeSeriesLine[]
  /** Labels of the time axis, row by row; null to count 1, 2, 3… */
  stamps: readonly string[] | null
  decimal: Decimal
}

/** Points get symbols up to this many per series; longer series are lines alone, which stay readable. */
const SYMBOLS_UP_TO = 150

export function timeSeriesDrawing(input: TimeSeriesInput): Drawing {
  const width = 640
  const plotHeight = 360
  const length = Math.max(1, ...input.series.map((s) => s.values.length))
  let lo = Infinity
  let hi = -Infinity
  for (const s of input.series)
    for (const value of s.values) {
      if (value === null) continue
      if (value < lo) lo = value
      if (value > hi) hi = value
    }
  if (lo > hi) [lo, hi] = [0, 1]
  const domain = { lo: 1 - Math.max(0.5, length * 0.02), hi: length + Math.max(0.5, length * 0.02) }
  let x: Parameters<typeof frame>[0]['x']
  if (input.stamps) {
    const stamps = input.stamps
    const ticks: Tick[] = niceTicks(1, length, Math.max(3, Math.round(width / 110)), true)
      .ticks.filter((at) => at >= 1 && at <= length)
      .map((at) => ({ at, label: stamps[at - 1] || '*' }))
    x = { kind: 'custom', ...domain, ticks }
  } else {
    const ticks: Tick[] = niceTicks(1, length, Math.max(3, Math.round(width / 80)), true)
      .ticks.filter((at) => at >= 1 && at <= length)
      .map((at) => ({ at, label: String(at) }))
    x = { kind: 'custom', ...domain, ticks }
  }
  const f = frame({
    width,
    height: plotHeight,
    fontSize: 12,
    title: input.title,
    subtitle: input.subtitle,
    x,
    y: { kind: 'linear', lo, hi, pad: 0.06 },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
  })
  const shapes: Shape[] = [...f.shapes]
  input.series.forEach((s, k) => {
    const color = SERIES[k % SERIES.length]
    let run: [number, number][] = []
    const flush = () => {
      if (run.length > 1) shapes.push({ kind: 'path', part: 'line', points: run, color, width: 1.5 })
      run = []
    }
    s.values.forEach((value, i) => {
      if (value === null) return flush()
      run.push([f.x(i + 1), f.y(value)])
    })
    flush()
    const symbols = s.values.length <= SYMBOLS_UP_TO
    s.values.forEach((value, i) => {
      if (value === null) return
      // Long series: an invisible mark still carries the tooltip for single points between gaps.
      const lone = (s.values[i - 1] ?? null) === null && (s.values[i + 1] ?? null) === null
      if (symbols || lone) shapes.push({ kind: 'circle', part: 'point', cx: f.x(i + 1), cy: f.y(value), r: symbols ? 3 : 2, fill: color, color: 'paper', width: 0.6, tip: s.tip(i, value) })
    })
  })
  let height = plotHeight
  if (input.series.length > 1) {
    // A key under the graph: a short line in each series's color, then its name.
    let cursor = f.left
    let row = 0
    for (const [k, s] of input.series.entries()) {
      const itemWidth = 30 + s.name.length * 12 * 0.56 + 18
      if (cursor + itemWidth > width - 8 && cursor > f.left) {
        row++
        cursor = f.left
      }
      const y = plotHeight + 8 + row * 20
      const color = SERIES[k % SERIES.length]
      shapes.push(
        { kind: 'line', part: 'legend', x1: cursor, y1: y, x2: cursor + 22, y2: y, color, width: 2 },
        { kind: 'circle', cx: cursor + 11, cy: y, r: 3, fill: color, color: 'paper', width: 0.6 },
        { kind: 'text', x: cursor + 28, y: y + 4, text: s.name, color: 'text', anchor: 'start' },
      )
      cursor += itemWidth
    }
    height = plotHeight + 20 + (row + 1) * 20
  }
  return { width, height, label: input.label, fontSize: 12, shapes }
}
