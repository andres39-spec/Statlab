// A matrix plot: a scatterplot of every pair of variables in a grid. Row i plots variable i up the
// side against each column's variable along the bottom; every panel in a row shares its vertical
// scale and every panel in a column its horizontal one, so a point can be followed across the grid.
// The diagonal names the variables. Ticks run along the bottom and the left of the grid.
import { clip, formatTick, niceTicks, textWidth, type Decimal } from './axes'
import { clipLine } from './geometry'
import { groupStyle, legendShapes, marker } from './scatter'
import type { ColorRole, Drawing, Shape } from './shapes'
import { largest, smallest } from '../data/extent'

export interface MatrixInput {
  title: string
  label: string
  names: string[]
  /** Each variable's values, row by row (null for missing). */
  values: (number | null)[][]
  /** Each row's group, and the groups' names; null without groups. */
  groups: number[] | null
  groupNames: string[]
  layout: 'full' | 'lower'
  /** Least-squares lines of row variable i on column variable j, one per group; null for none. */
  lines: (({ intercept: number; slope: number } | null)[] | null)[][] | null
  /** What a point shows: its row in the data, with the two values. */
  tip: (i: number, j: number, row: number) => string
  decimal: Decimal
}

const FONT = 12
const SMALL = FONT * 0.85

/** A variable's scale: round ticks covering its values, and the range drawn. */
function scale(values: readonly (number | null)[]): { lo: number; hi: number; ticks: number[]; decimals: number } {
  const present = values.filter((v): v is number => v !== null)
  let lo = present.length ? smallest(present) : 0
  let hi = present.length ? largest(present) : 1
  if (hi === lo) [lo, hi] = lo === 0 ? [-1, 1] : [lo - Math.abs(lo) * 0.1, hi + Math.abs(hi) * 0.1]
  const pad = (hi - lo) * 0.07
  const { ticks, decimals } = niceTicks(lo, hi, 3)
  return { lo: lo - pad, hi: hi + pad, ticks: ticks.filter((t) => t >= lo - pad && t <= hi + pad), decimals }
}

export function matrixDrawing(input: MatrixInput): Drawing {
  const k = input.names.length
  const scales = input.values.map(scale)
  const lower = input.layout === 'lower'
  const shown = (i: number, j: number) => i !== j && (!lower || i > j)
  // Ticks for the rows and columns that hold panels.
  const rowHasPanels = (i: number) => Array.from({ length: k }, (_, j) => j).some((j) => shown(i, j))
  const colHasPanels = (j: number) => Array.from({ length: k }, (_, i) => i).some((i) => shown(i, j))
  const yLabelWidth = Math.max(0, ...scales.flatMap((s, i) => (rowHasPanels(i) ? s.ticks.map((t) => textWidth(formatTick(t, s.decimals, input.decimal), SMALL)) : [])))
  const left = Math.round(yLabelWidth + 14)
  const top = Math.round(FONT * 2.6)
  const cell = Math.max(64, Math.min(150, Math.floor((900 - left - 16) / k)))
  const gridSize = cell * k
  const width = left + gridSize + 16
  const gridBottom = top + gridSize
  const shapes: Shape[] = [{ kind: 'text', part: 'title', x: width / 2, y: FONT * 1.3, text: clip(input.title, width - 8, FONT), color: 'text', anchor: 'middle', bold: true }]
  const pad = 3
  const px = (j: number, value: number) => left + j * cell + pad + ((value - scales[j].lo) / (scales[j].hi - scales[j].lo)) * (cell - 2 * pad)
  const py = (i: number, value: number) => top + (i + 1) * cell - pad - ((value - scales[i].lo) / (scales[i].hi - scales[i].lo)) * (cell - 2 * pad)
  const grouped = input.groups !== null

  for (let i = 0; i < k; i++) {
    for (let j = 0; j < k; j++) {
      const x0 = left + j * cell
      const y0 = top + i * cell
      if (i === j) {
        shapes.push(
          { kind: 'rect', part: 'diagonal', x: x0, y: y0, w: cell, h: cell, fill: null, color: 'axis', width: 1 },
          { kind: 'text', part: 'name', x: x0 + cell / 2, y: y0 + cell / 2 + FONT * 0.35, text: clip(input.names[i], cell - 8, FONT), color: 'text', anchor: 'middle', bold: true },
        )
        continue
      }
      if (!shown(i, j)) continue
      shapes.push({ kind: 'rect', part: 'panel', x: x0, y: y0, w: cell, h: cell, fill: null, color: 'axis', width: 1 })
      const box = { left: x0 + 1, right: x0 + cell - 1, top: y0 + 1, bottom: y0 + cell - 1 }
      const fits = input.lines?.[i]?.[j]
      if (fits) {
        fits.forEach((fit, g) => {
          if (!fit) return
          // Over the group's own x values in this panel.
          const xs = input.values[j].filter((x, row) => x !== null && input.values[i][row] !== null && (!grouped || input.groups![row] === g)) as number[]
          if (xs.length < 2) return
          const a = smallest(xs)
          const b = largest(xs)
          const segment = clipLine([px(j, a), py(i, fit.intercept + fit.slope * a)], [px(j, b), py(i, fit.intercept + fit.slope * b)], box)
          if (!segment) return
          const color: ColorRole = grouped ? groupStyle(g).color : 'curve'
          shapes.push({ kind: 'line', part: 'fit', x1: segment[0][0], y1: segment[0][1], x2: segment[1][0], y2: segment[1][1], color, width: 1.5 })
        })
      }
      input.values[i].forEach((y, row) => {
        const x = input.values[j][row]
        if (x === null || y === null) return
        const style = grouped ? groupStyle(input.groups![row]) : { color: 'point' as ColorRole, symbol: 'circle' as const }
        shapes.push(marker(style.symbol, px(j, x), py(i, y), 2.4, style.color, input.tip(i, j, row)))
      })
    }
  }

  // Ticks along the bottom of the grid for each column, and along the left for each row.
  for (let j = 0; j < k; j++) {
    if (!colHasPanels(j)) continue
    for (const t of scales[j].ticks) {
      const x = px(j, t)
      shapes.push(
        { kind: 'line', x1: x, y1: gridBottom, x2: x, y2: gridBottom + 3, color: 'axis', width: 1 },
        { kind: 'text', part: 'x-tick', x, y: gridBottom + 3 + SMALL * 1.05, text: formatTick(t, scales[j].decimals, input.decimal), color: 'muted', anchor: 'middle', size: SMALL },
      )
    }
  }
  for (let i = 0; i < k; i++) {
    if (!rowHasPanels(i)) continue
    for (const t of scales[i].ticks) {
      const y = py(i, t)
      shapes.push(
        { kind: 'line', x1: left - 3, y1: y, x2: left, y2: y, color: 'axis', width: 1 },
        { kind: 'text', part: 'y-tick', x: left - 5, y: y + SMALL * 0.35, text: formatTick(t, scales[i].decimals, input.decimal), color: 'muted', anchor: 'end', size: SMALL },
      )
    }
  }

  let height = gridBottom + Math.round(SMALL * 1.9) + 6
  if (grouped) {
    const legend = legendShapes(
      input.groupNames.map((name, g) => ({ name, ...groupStyle(g) })),
      left,
      width - 8,
      height,
      FONT,
    )
    shapes.push(...legend.shapes)
    height += legend.height + 4
  }
  return { width, height, label: input.label, fontSize: FONT, shapes }
}
