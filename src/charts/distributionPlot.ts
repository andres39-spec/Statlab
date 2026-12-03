// A distribution plot: densities as curves and probabilities of counts as bars, several in their own
// colors with a key under the graph, and optionally one area shaded with its probability written on it.
import { frame, formatTick, textWidth, type Decimal } from './axes'
import { clipLine } from './geometry'
import { SERIES, type ColorRole, type Drawing, type Shape } from './shapes'

export type ShadedArea = 'right' | 'left' | 'both' | 'middle'

export interface PlottedCurve {
  name: string
  discrete: boolean
  x: readonly number[]
  y: readonly (number | null)[]
  /** A tooltip for the curve or for each bar. */
  tip: (x: number, y: number) => string
}

export interface DistributionPlotInput {
  title: string
  subtitle?: string
  label: string
  xTitle: string
  yTitle: string
  curves: readonly PlottedCurve[]
  /** On the first curve: where the area starts and ends, and the probability of each piece. */
  shade?: { area: ShadedArea; cuts: readonly number[]; pieces: readonly string[]; cutLabels: readonly string[] }
  decimal: Decimal
  width?: number
  height?: number
}

const FONT = 12

/** The highest point to show: the peak, unless the density shoots up at an end (an infinite density). */
function peak(curves: readonly PlottedCurve[]): number {
  let top = 0
  for (const curve of curves) {
    const ys = curve.y.filter((y): y is number => y !== null && Number.isFinite(y)).sort((a, b) => a - b)
    if (ys.length === 0) continue
    const highest = ys.at(-1)!
    const typical = ys[Math.floor(0.98 * (ys.length - 1))]
    top = Math.max(top, !curve.discrete && highest > 5 * typical && typical > 0 ? typical * 1.5 : highest)
  }
  return top > 0 ? top : 1
}

/** Whether x lies in the shaded area. */
function inArea(x: number, area: ShadedArea, cuts: readonly number[], discrete: boolean): boolean {
  const [a, b] = [cuts[0], cuts[1] ?? cuts[0]]
  // For counts the cuts are whole numbers or halfway marks; compare with a little room for rounding.
  const e = discrete ? 1e-9 : 0
  switch (area) {
    case 'right':
      return x >= a - e
    case 'left':
      return x <= a + e
    case 'both':
      return x <= a + e || x >= b - e
    case 'middle':
      return x >= a - e && x <= b + e
  }
}

export function distributionPlotDrawing(input: DistributionPlotInput): Drawing {
  const width = input.width ?? 560
  const plotHeight = input.height ?? 380
  const xs = input.curves.flatMap((curve) => [curve.x[0], curve.x.at(-1)!])
  const discreteOnly = input.curves.every((curve) => curve.discrete)
  const top = peak(input.curves) * 1.12
  const f = frame({
    width,
    height: plotHeight,
    fontSize: FONT,
    title: input.title,
    subtitle: input.subtitle,
    x: { kind: 'linear', lo: Math.min(...xs) - (discreteOnly ? 0.5 : 0), hi: Math.max(...xs) + (discreteOnly ? 0.5 : 0), pad: discreteOnly ? 0 : 0.02, integer: discreteOnly },
    y: { kind: 'linear', lo: 0, hi: top, zero: true, pad: 0 },
    xTitle: input.xTitle,
    yTitle: input.yTitle,
    decimal: input.decimal,
    grid: true,
  })
  const box = { left: f.left, right: f.right, top: f.top, bottom: f.bottom }
  const shapes: Shape[] = [...f.shapes]
  const y = (value: number) => Math.max(f.y(Math.min(value, top)), f.top)

  const shade = input.shade
  input.curves.forEach((curve, k) => {
    const color: ColorRole = SERIES[k % SERIES.length]
    const shaded = k === 0 && shade ? shade : null
    if (curve.discrete) {
      const spacing = curve.x.length > 1 ? Math.abs(f.x(curve.x[1]) - f.x(curve.x[0])) : 20
      const barWidth = Math.min(spacing * 0.6, 24)
      curve.x.forEach((x, i) => {
        const value = curve.y[i]
        if (value === null || value <= 0) return
        const inside = shaded ? inArea(x, shaded.area, shaded.cuts, true) : false
        const tip = curve.tip(x, value)
        if (barWidth >= 2.5) {
          // The first distribution's bars are filled lightly, and solid where shaded; others are outlined, so overlays stay readable.
          const fill: ColorRole | null = inside ? 'box' : k === 0 ? 'boxFill' : null
          shapes.push({ kind: 'rect', part: inside ? 'shaded' : 'bar', x: f.x(x) - barWidth / 2, y: y(value), w: barWidth, h: f.bottom - y(value), fill, color: k === 0 ? 'box' : color, width: 1, tip })
        } else {
          shapes.push({ kind: 'line', part: inside ? 'shaded' : 'bar', x1: f.x(x), y1: f.bottom, x2: f.x(x), y2: y(value), color: inside ? 'mean' : k === 0 ? 'box' : color, width: inside ? 1.5 : 1, tip })
        }
      })
      return
    }
    if (shaded) {
      // Each shaded piece as a polygon under the curve, between consecutive points in the area.
      let run: [number, number][] = []
      const close = () => {
        if (run.length > 1) shapes.push({ kind: 'polygon', part: 'shaded', points: [[run[0][0], f.bottom], ...run, [run.at(-1)![0], f.bottom]], fill: 'boxFill', color: 'boxFill', width: 0 })
        run = []
      }
      curve.x.forEach((x, i) => {
        const value = curve.y[i]
        if (value === null || !inArea(x, shaded.area, shaded.cuts, false)) return close()
        const px = f.x(x)
        if (px < f.left - 1 || px > f.right + 1) return
        run.push([px, y(value)])
      })
      close()
    }
    // The curve, broken where the density is infinite, and kept inside the plot.
    let path: [number, number][] = []
    const flush = () => {
      if (path.length > 1) shapes.push({ kind: 'path', part: 'curve', points: path, color: k === 0 ? 'box' : color, width: 2, tip: curve.tip(NaN, NaN) || undefined })
      path = []
    }
    curve.x.forEach((x, i) => {
      const value = curve.y[i]
      if (value === null) return flush()
      const px = f.x(x)
      if (px < f.left - 0.5 || px > f.right + 0.5) return flush()
      path.push([px, y(value)])
    })
    flush()
  })

  if (shade) {
    const small = FONT * 0.92
    shade.cuts.forEach((cut, i) => {
      const px = f.x(cut)
      if (px < f.left || px > f.right) return
      const line = clipLine([px, f.bottom], [px, f.top + small * 1.6], box)
      if (line) shapes.push({ kind: 'line', part: 'cut', x1: line[0][0], y1: line[0][1], x2: line[1][0], y2: line[1][1], color: 'mean', width: 1, dash: true })
      const label = shade.cutLabels[i] ?? formatTick(cut, 3, input.decimal)
      const anchor = px - textWidth(label, small) / 2 < f.left ? 'start' : px + textWidth(label, small) / 2 > f.right ? 'end' : 'middle'
      shapes.push({ kind: 'text', part: 'cut-label', x: px, y: f.top + small * 0.9, text: label, color: 'mean', anchor, bold: true, size: small })
    })
    // Each piece's probability over its middle, above the curve there.
    const curve = input.curves[0]
    const pieces = shade.area === 'both' ? (['left', 'right'] as const) : ([shade.area] as const)
    pieces.forEach((piece, i) => {
      const cuts = shade.area === 'both' ? [shade.cuts[i]] : shade.cuts
      const inside = curve.x.map((x, j) => ({ x, value: curve.y[j] })).filter(({ x, value }) => value !== null && inArea(x, piece, cuts, curve.discrete) && f.x(x) >= f.left && f.x(x) <= f.right)
      if (inside.length === 0) return
      const highest = Math.max(...inside.map(({ value }) => value as number))
      const middle = (inside[0].x + inside.at(-1)!.x) / 2
      const text = shade.pieces[i] ?? ''
      const half = textWidth(text, FONT) / 2
      // Tails: next to the cut, on the tail's side unless there is no room there; the middle: centered.
      const cut = f.x(cuts[0])
      const outside = piece === 'left' ? cut - half - 6 : cut + half + 6
      const fits = piece === 'left' ? outside - half >= f.left + 2 : outside + half <= f.right - 2
      const at = piece === 'middle' ? f.x(middle) : fits ? outside : piece === 'left' ? cut + half + 6 : cut - half - 6
      const x = Math.min(Math.max(at, f.left + half + 2), f.right - half - 2)
      const yText = Math.max(Math.min(y(highest) - 8, f.bottom - 8), f.top + FONT * 2.4)
      shapes.push({ kind: 'text', part: 'probability', x, y: yText, text, color: 'text', anchor: 'middle', bold: true })
    })
  }

  let height = plotHeight
  if (input.curves.length > 1) {
    let cursor = f.left
    let row = 0
    for (const [k, curve] of input.curves.entries()) {
      const itemWidth = 30 + textWidth(curve.name, FONT) + 18
      if (cursor + itemWidth > width - 8 && cursor > f.left) {
        row++
        cursor = f.left
      }
      const ly = plotHeight + 8 + row * 20
      const color: ColorRole = k === 0 ? 'box' : SERIES[k % SERIES.length]
      shapes.push(
        { kind: 'line', part: 'legend', x1: cursor, y1: ly, x2: cursor + 22, y2: ly, color, width: 2 },
        { kind: 'text', x: cursor + 28, y: ly + 4, text: curve.name, color: 'text', anchor: 'start' },
      )
      cursor += itemWidth
    }
    height = plotHeight + 20 + (row + 1) * 20
  }
  return { width, height, label: input.label, fontSize: FONT, shapes }
}
