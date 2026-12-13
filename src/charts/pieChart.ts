// Pie charts: slices from 12 o'clock clockwise, each with an angle proportional to its share, a
// thin gap of the surface between them, and its name and share written beside it with a short
// leader line (labels on one side are spread apart so they never overlap).
import { clip, textWidth } from './axes'
import type { ColorRole, Drawing, Shape } from './shapes'

export interface PieSliceInput {
  name: string
  value: number
  color: ColorRole
  /** The number written after the name, such as "43.5%". */
  text: string
  tip: string
}

export interface PieChartInput {
  title: string
  subtitle?: string
  /** What the chart shows, for screen readers. */
  label: string
  slices: PieSliceInput[]
}

const WIDTH = 640
const FONT = 12
const RADIUS = 118
/** Points on the arc at least this often, in radians. */
const STEP = Math.PI / 90
const LINE = FONT * 1.25

interface Placed {
  slice: PieSliceInput
  /** The middle of the slice, in radians clockwise from 12 o'clock. */
  middle: number
  right: boolean
  y: number
}

/** Labels on one side, top to bottom, moved apart to at least a line's height (and kept inside `top`..`bottom`). */
function spread(labels: Placed[], top: number, bottom: number) {
  labels.sort((a, b) => a.y - b.y)
  for (let i = 1; i < labels.length; i++) labels[i].y = Math.max(labels[i].y, labels[i - 1].y + LINE)
  const over = (labels.at(-1)?.y ?? 0) - bottom
  if (over > 0) {
    labels[labels.length - 1].y -= over
    for (let i = labels.length - 2; i >= 0; i--) labels[i].y = Math.min(labels[i].y, labels[i + 1].y - LINE)
  }
  for (let i = 0; i < labels.length && labels[i].y < top; i++) labels[i].y = Math.max(labels[i].y, top + i * LINE)
}

export function pieChartDrawing(input: PieChartInput): Drawing {
  const small = FONT * 0.92
  const total = input.slices.reduce((sum, slice) => sum + Math.max(0, slice.value), 0)
  const slices = input.slices.filter((slice) => slice.value > 0)
  // Up to a line of labels may sit above and below the circle.
  const titleRoom = FONT * 2.4 + (input.subtitle ? FONT * 1.3 : 0)
  const cy = titleRoom + LINE * 1.5 + RADIUS
  const cx = WIDTH / 2
  const shapes: Shape[] = [{ kind: 'text', part: 'title', x: WIDTH / 2, y: FONT * 1.3, text: clip(input.title, WIDTH - 8, FONT), color: 'text', anchor: 'middle', bold: true }]
  if (input.subtitle) shapes.push({ kind: 'text', part: 'subtitle', x: WIDTH / 2, y: FONT * 2.6, text: clip(input.subtitle, WIDTH - 8, small), color: 'muted', anchor: 'middle', size: small })
  const at = (angle: number, r: number): [number, number] => [cx + r * Math.sin(angle), cy - r * Math.cos(angle)]

  const placed: Placed[] = []
  let start = 0
  for (const slice of slices) {
    // 2π times a count past about 2.9e307 overflows, and an infinite sweep drew points for ever.
    const turn = (2 * Math.PI * slice.value) / total
    const sweep = total > 0 ? (Number.isFinite(turn) ? turn : 2 * Math.PI * (slice.value / total)) : 0
    if (slices.length === 1) {
      shapes.push({ kind: 'circle', part: 'slice', cx, cy, r: RADIUS, fill: slice.color, color: 'paper', width: 1.5, tip: slice.tip })
    } else {
      const steps = Math.max(2, Math.ceil(sweep / STEP))
      const points: [number, number][] = [[cx, cy]]
      for (let i = 0; i <= steps; i++) points.push(at(start + (sweep * i) / steps, RADIUS))
      shapes.push({ kind: 'polygon', part: 'slice', points, fill: slice.color, color: 'paper', width: 1.5, tip: slice.tip })
    }
    const middle = start + sweep / 2
    placed.push({ slice, middle, right: Math.sin(middle) >= 0, y: at(middle, RADIUS + 14)[1] })
    start += sweep
  }

  // Labels beside the pie, spread apart on each side, each with a leader line from its slice.
  const top = titleRoom + FONT
  for (const right of [true, false]) {
    const side = placed.filter((p) => p.right === right)
    spread(side, top, Number.POSITIVE_INFINITY)
    for (const p of side) {
      const [rimX, rimY] = at(p.middle, RADIUS + 2)
      const [outX] = at(p.middle, RADIUS + 14)
      const x = right ? Math.max(outX, cx + 12) + 8 : Math.min(outX, cx - 12) - 8
      const elbowX = right ? x - 6 : x + 6
      shapes.push({ kind: 'path', part: 'leader', points: [[rimX, rimY], [elbowX, p.y], [x - (right ? 2 : -2), p.y]], color: 'muted', width: 1 })
      const number = ` ${p.slice.text}`
      // The room from the label to the edge of the chart.
      const room = (right ? WIDTH - x : x) - 6
      const name = clip(p.slice.name, room - textWidth(number, small), small)
      shapes.push({ kind: 'text', part: 'slice-label', x, y: p.y + small * 0.35, text: `${name}${number}`, color: 'text', anchor: right ? 'start' : 'end', size: small, tip: p.slice.tip })
    }
  }
  const lowest = Math.max(cy + RADIUS + LINE * 1.5, ...placed.map((p) => p.y + LINE))
  return { width: WIDTH, height: Math.ceil(lowest + 6), label: input.label, fontSize: FONT, shapes }
}
