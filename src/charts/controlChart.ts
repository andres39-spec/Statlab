// Control charts: a statistic per subgroup (or per observation) in time order, joined by a line,
// with the center line and the control limits. Limits that change from point to point (unequal
// subgroup sizes) are drawn as steps; stages start new limits after a dashed line. Points that fail
// a test for special causes are drawn as red squares with the numbers of the tests above them.
import { frame, niceTicks, textWidth, type Decimal, type Tick } from './axes'
import type { Drawing, Shape } from './shapes'

export interface ControlPanel {
  yTitle: string
  /** The plotted statistic, point by point; null where there is none (a missing value). */
  values: readonly (number | null)[]
  center: readonly (number | null)[]
  /** Null where a limit does not exist, such as a lower limit below zero for a count. */
  ucl: readonly (number | null)[]
  lcl: readonly (number | null)[]
  /** The tests each point fails; empty for most. */
  failures: readonly (readonly number[])[]
  /** Text at the right end of each line, such as "UCL=10.52"; null to leave a line unlabelled. */
  labels: { ucl: string | null; center: string | null; lcl: string | null }
  /** Tooltip of a point. */
  tip: (index: number, value: number) => string
  /** The values behind each point, such as a subgroup's observations under its mean (run charts), drawn as small marks. */
  observations?: readonly (readonly (number | null)[])[]
  /** Values the statistic can take, drawn as light lines instead of the grid (the chunky-data check). */
  levels?: readonly number[]
}

export interface ControlChartInput {
  title: string
  subtitle?: string
  label: string
  xTitle: string
  /** One panel, or two that share the time axis (Xbar-R, Xbar-S, I-MR). */
  panels: ControlPanel[]
  /** Where each stage starts (a point index) and its name; empty without stages. */
  stages: readonly { start: number; name: string }[]
  /** Labels of the time axis by point; null to count 1, 2, 3… */
  xLabels: readonly string[] | null
  decimal: Decimal
}

const WIDTH = 680
const PANEL_HEIGHT = 290
const FONT = 12

/** Runs of consecutive points [from, to) inside one stage with a value for `at`. */
function runs(length: number, stageStarts: readonly number[], has: (i: number) => boolean): [number, number][] {
  const out: [number, number][] = []
  let from = -1
  for (let i = 0; i <= length; i++) {
    const breaks = i === length || !has(i) || (stageStarts.includes(i) && i > 0)
    if (breaks && from >= 0) {
      out.push([from, i])
      from = -1
    }
    if (i < length && has(i) && from < 0) from = i
  }
  return out
}

/** Moves labels apart so none overlaps the next, keeping their order. */
function spread(ys: number[], gap: number): number[] {
  const order = ys.map((y, i) => [y, i] as const).sort((a, b) => a[0] - b[0])
  const out = [...ys]
  let last = -Infinity
  for (const [y, i] of order) {
    const at = Math.max(y, last + gap)
    out[i] = at
    last = at
  }
  return out
}

/** Room for a panel's labels: its y tick labels on the left, its limit labels on the right. */
interface Margins {
  left: number
  right: number
}

function panelDrawing(input: ControlChartInput, panel: ControlPanel, first: boolean, margins?: Margins): Drawing & { margins: Margins } {
  const length = Math.max(1, panel.values.length)
  const stageStarts = input.stages.map((stage) => stage.start)
  let lo = Infinity
  let hi = -Infinity
  for (const list of [panel.values, panel.center, panel.ucl, panel.lcl, ...(panel.observations ?? [])])
    for (const value of list) {
      if (value === null) continue
      if (value < lo) lo = value
      if (value > hi) hi = value
    }
  if (lo > hi) [lo, hi] = [0, 1]
  const domain = { lo: 0.5 - Math.max(0, length * 0.01), hi: length + 0.5 + Math.max(0, length * 0.01) }
  const count = Math.max(3, Math.round(WIDTH / (input.xLabels ? 110 : 80)))
  const ticks: Tick[] = niceTicks(1, length, count, true)
    .ticks.filter((at) => at >= 1 && at <= length)
    .map((at) => ({ at, label: input.xLabels ? input.xLabels[at - 1] || '*' : String(at) }))
  const labels = [panel.labels.ucl, panel.labels.center, panel.labels.lcl].filter((text): text is string => text !== null)
  const rightRoom = labels.length > 0 ? Math.max(...labels.map((text) => textWidth(text, FONT * 0.92))) + 12 : 0
  const height = PANEL_HEIGHT + (first ? FONT * 2.4 + (input.subtitle ? FONT * 1.3 : 0) : 0)
  const f = frame({
    width: WIDTH,
    height,
    fontSize: FONT,
    title: first ? input.title : undefined,
    subtitle: first ? input.subtitle : undefined,
    x: { kind: 'custom', ...domain, ticks },
    y: { kind: 'linear', lo, hi, pad: 0.08 },
    xTitle: input.xTitle,
    yTitle: panel.yTitle,
    decimal: input.decimal,
    rightRoom: Math.max(rightRoom, margins?.right ?? 0),
    leftRoom: margins?.left,
    grid: !panel.levels,
  })
  const shapes: Shape[] = [...f.shapes]
  const x = (index: number) => f.x(index + 1)
  for (const level of panel.levels ?? []) shapes.push({ kind: 'line', part: 'level', x1: f.left, y1: f.y(level), x2: f.right, y2: f.y(level), color: 'grid', width: 1.2, dash: true })

  // Stage boundaries, and the stages' names on the top panel.
  input.stages.forEach((stage, k) => {
    if (k > 0) shapes.push({ kind: 'line', part: 'stage', x1: x(stage.start - 0.5), y1: f.top, x2: x(stage.start - 0.5), y2: f.bottom, color: 'muted', width: 1, dash: true })
    if (!first) return
    const end = input.stages[k + 1]?.start ?? length
    const middle = (x(stage.start - 0.5) + x(end - 0.5)) / 2
    shapes.push({ kind: 'text', part: 'stage-name', x: middle, y: f.top + FONT, text: stage.name, color: 'muted', anchor: 'middle', size: FONT * 0.92 })
  })

  // The center line and limits: one segment per point, merged while the value stays the same.
  const line = (values: readonly (number | null)[], part: string, color: 'center' | 'limit') => {
    for (const [from, to] of runs(values.length, stageStarts, (i) => values[i] !== null)) {
      const points: [number, number][] = []
      for (let i = from; i < to; i++) {
        const y = f.y(values[i] as number)
        const previous = points.at(-1)
        // A change of value steps up or down halfway between two points.
        if (previous && Math.abs(previous[1] - y) < 1e-9) previous[0] = x(i + 0.5)
        else points.push([x(i - 0.5), y], [x(i + 0.5), y])
      }
      shapes.push({ kind: 'path', part, points, color, width: color === 'limit' ? 1.4 : 1.6 })
    }
  }
  line(panel.ucl, 'ucl', 'limit')
  line(panel.lcl, 'lcl', 'limit')
  line(panel.center, 'center', 'center')

  // The observations behind each point, small and muted.
  panel.observations?.forEach((values, i) => {
    for (const value of values) if (value !== null) shapes.push({ kind: 'circle', part: 'observation', cx: x(i), cy: f.y(value), r: 1.5, fill: 'muted', color: 'muted', width: 0 })
  })

  // The statistic: a line through the points, broken at missing values and between stages.
  for (const [from, to] of runs(panel.values.length, stageStarts, (i) => panel.values[i] !== null)) {
    if (to - from > 1) shapes.push({ kind: 'path', part: 'line', points: panel.values.slice(from, to).map((value, j) => [x(from + j), f.y(value as number)]), color: 'muted', width: 1 })
  }
  const r = Math.max(1.6, Math.min(3.2, ((f.right - f.left) / length) * 0.3))
  panel.values.forEach((value, i) => {
    if (value === null) return
    const failed = panel.failures[i] ?? []
    const cx = x(i)
    const cy = f.y(value)
    if (failed.length === 0) {
      shapes.push({ kind: 'circle', part: 'point', cx, cy, r, fill: 'point', color: 'paper', width: 0.6, tip: panel.tip(i, value) })
      return
    }
    const s = r + 0.8
    shapes.push(
      { kind: 'rect', part: 'alarm', x: cx - s, y: cy - s, w: 2 * s, h: 2 * s, fill: 'limit', color: 'paper', width: 0.6, tip: panel.tip(i, value) },
      { kind: 'text', part: 'alarm-tests', x: cx, y: cy - s - 3, text: failed.join(','), color: 'limit', anchor: 'middle', size: FONT * 0.85 },
    )
  })

  // Labels at the right, for the limits that hold at the last point with a value.
  const last = (values: readonly (number | null)[]) => [...values].reverse().find((value) => value !== null) ?? null
  const ends = (
    [
      [panel.labels.ucl, last(panel.ucl), 'limit'],
      [panel.labels.center, last(panel.center), 'center'],
      [panel.labels.lcl, last(panel.lcl), 'limit'],
    ] as const
  ).filter((item): item is readonly [string, number, 'limit' | 'center'] => item[0] !== null && item[1] !== null)
  const ys = spread(
    ends.map(([, value]) => f.y(value) + FONT * 0.35),
    FONT * 1.05,
  )
  ends.forEach(([text, , color], k) => {
    shapes.push({ kind: 'text', part: 'limit-label', x: f.right + 6, y: ys[k], text, color, anchor: 'start', size: FONT * 0.92 })
  })
  return { width: WIDTH, height, label: input.label, fontSize: FONT, shapes, margins: { left: f.left, right: rightRoom } }
}

/** Each panel as its own drawing, the first with the title; stack them for the whole chart. */
export function controlChartPanels(input: ControlChartInput): Drawing[] {
  const drafts = input.panels.map((panel, k) => panelDrawing(input, panel, k === 0))
  if (drafts.length < 2) return drafts.map(drawingOnly)
  // Stacked panels share one time axis: the widest margins on each side for all of them.
  const margins = { left: Math.max(...drafts.map((d) => d.margins.left)), right: Math.max(...drafts.map((d) => d.margins.right)) }
  return input.panels.map((panel, k) => drawingOnly(panelDrawing(input, panel, k === 0, margins)))
}

const drawingOnly = (panel: Drawing & { margins: Margins }): Drawing => ({ width: panel.width, height: panel.height, label: panel.label, fontSize: panel.fontSize, shapes: panel.shapes })
