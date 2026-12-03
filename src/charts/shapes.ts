// Charts as a list of simple shapes in a fixed coordinate box (y down, like SVG). One drawing
// becomes SVG for the screen and for files, and vector graphics in PDF reports (src/report/pdf.ts).

/** Colors by role: CSS variables in the app (so dark mode follows), fixed colors in files. */
export interface ChartPalette {
  box: string
  boxFill: string
  mean: string
  text: string
  muted: string
  axis: string
  /** The background, for outlines that separate a mark from what is behind it. */
  paper: string
  /** Light lines behind the data. */
  grid: string
  /** Fitted curves and lines. */
  curve: string
  /** Data points. */
  point: string
  /** Further series, after the first (which uses `box` and `point`). */
  series2: string
  series3: string
  series4: string
  series5: string
  series6: string
  series7: string
  /** Control charts: the center line, and the control limits with the points that fail a test. */
  center: string
  limit: string
}

export type ColorRole = keyof ChartPalette

/** Colors that tell series apart, in order. */
export const SERIES: readonly ColorRole[] = ['point', 'series2', 'series3', 'series4']

/**
 * Colors for categories that fill bars and slices, in a fixed order: seven, checked together for
 * color-blind separation and contrast in light and dark mode. More categories than these go into
 * Other, in a neutral color, rather than repeating a color.
 */
export const CATEGORY_FILLS: readonly ColorRole[] = ['point', 'series2', 'series3', 'series4', 'series5', 'series6', 'series7']

export const APP_PALETTE: ChartPalette = {
  box: 'var(--accent)',
  boxFill: 'var(--accent-soft)',
  mean: 'var(--danger)',
  text: 'var(--text)',
  muted: 'var(--text-muted)',
  axis: 'var(--border)',
  paper: 'var(--surface)',
  grid: 'var(--chart-grid)',
  curve: 'var(--chart-curve)',
  point: 'var(--accent)',
  series2: 'var(--chart-2)',
  series3: 'var(--chart-3)',
  series4: 'var(--chart-4)',
  series5: 'var(--chart-5)',
  series6: 'var(--chart-6)',
  series7: 'var(--chart-7)',
  center: 'var(--chart-center)',
  limit: 'var(--danger)',
}

export const PRINT_PALETTE: ChartPalette = {
  box: '#1f4fbf',
  boxFill: '#e3eafa',
  mean: '#b42318',
  text: '#1b1f24',
  muted: '#57606b',
  axis: '#b8bec7',
  paper: '#ffffff',
  grid: '#e8eaed',
  curve: '#b42318',
  point: '#1f4fbf',
  series2: '#c2410c',
  series3: '#0d9488',
  series4: '#7e22ce',
  series5: '#a16207',
  series6: '#db2777',
  series7: '#65a30d',
  center: '#15803d',
  limit: '#b42318',
}

interface ShapeBase {
  /** Names a shape for tests and styling; it draws nothing. */
  part?: string
  /** What the mark shows, as a tooltip on screen (an SVG title); not drawn in PDFs. */
  tip?: string
}

export type Shape = ShapeBase &
  (
    | { kind: 'line'; x1: number; y1: number; x2: number; y2: number; color: ColorRole; width: number; dash?: boolean }
    | { kind: 'rect'; x: number; y: number; w: number; h: number; fill: ColorRole | null; color: ColorRole; width: number }
    | { kind: 'polygon'; points: [number, number][]; fill: ColorRole; color: ColorRole; width: number }
    /** An open line through the points, such as a fitted curve or a series over time. */
    | { kind: 'path'; points: [number, number][]; color: ColorRole; width: number; dash?: boolean }
    | { kind: 'circle'; cx: number; cy: number; r: number; fill: ColorRole | null; color: ColorRole; width: number }
    | {
        kind: 'text'
        x: number
        y: number
        text: string
        color: ColorRole
        anchor?: 'start' | 'middle' | 'end'
        bold?: boolean
        /** Text size in drawing units, when not the drawing's own. */
        size?: number
        /** -90 writes upward, as on a vertical axis. */
        rotate?: -90
      }
  )

export interface Drawing {
  width: number
  height: number
  /** What the drawing shows, for screen readers and as alternative text. */
  label: string
  /** Text size in drawing units. */
  fontSize: number
  shapes: Shape[]
}

export const FONT_FAMILY = "system-ui, -apple-system, 'Segoe UI', Roboto, Arial, sans-serif"

const escape = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

/** A number for SVG, at most two decimals. */
const n = (value: number) => String(Math.round(value * 100) / 100)

const DASH = ' stroke-dasharray="5 4"'

function shapeToSvg(shape: Shape, p: ChartPalette): string {
  const part = shape.part ? ` data-part="${shape.part}"` : ''
  const stroke = (color: ColorRole, width: number) => (width > 0 ? ` stroke="${p[color]}"${width === 1 ? '' : ` stroke-width="${n(width)}"`}` : '')
  const fill = (role: ColorRole | null) => ` fill="${role ? p[role] : 'none'}"`
  let svg: string
  switch (shape.kind) {
    case 'line':
      svg = `<line${part} x1="${n(shape.x1)}" y1="${n(shape.y1)}" x2="${n(shape.x2)}" y2="${n(shape.y2)}"${stroke(shape.color, shape.width)}${shape.dash ? DASH : ''}/>`
      break
    case 'rect':
      svg = `<rect${part} x="${n(shape.x)}" y="${n(shape.y)}" width="${n(shape.w)}" height="${n(shape.h)}"${fill(shape.fill)}${stroke(shape.color, shape.width)}/>`
      break
    case 'polygon': {
      const d = shape.points.map(([x, y], i) => `${i ? 'L' : 'M'}${n(x)} ${n(y)}`).join('')
      svg = `<path${part} d="${d}Z"${fill(shape.fill)}${stroke(shape.color, shape.width)}/>`
      break
    }
    case 'path': {
      const d = shape.points.map(([x, y], i) => `${i ? 'L' : 'M'}${n(x)} ${n(y)}`).join('')
      svg = `<path${part} d="${d}" fill="none"${stroke(shape.color, shape.width)} stroke-linejoin="round"${shape.dash ? DASH : ''}/>`
      break
    }
    case 'circle':
      svg = `<circle${part} cx="${n(shape.cx)}" cy="${n(shape.cy)}" r="${n(shape.r)}"${fill(shape.fill)}${stroke(shape.color, shape.width)}/>`
      break
    case 'text': {
      const anchor = shape.anchor && shape.anchor !== 'start' ? ` text-anchor="${shape.anchor}"` : ''
      const weight = shape.bold ? ' font-weight="600"' : ''
      const size = shape.size ? ` font-size="${n(shape.size)}"` : ''
      const rotate = shape.rotate ? ` transform="rotate(${shape.rotate} ${n(shape.x)} ${n(shape.y)})"` : ''
      svg = `<text${part} x="${n(shape.x)}" y="${n(shape.y)}" fill="${p[shape.color]}"${anchor}${weight}${size}${rotate}>${escape(shape.text)}</text>`
      break
    }
  }
  return shape.tip ? `<g><title>${escape(shape.tip)}</title>${svg}</g>` : svg
}

/** The drawing as a standalone SVG image, labelled for screen readers. */
export function drawingToSvg(drawing: Drawing, palette: ChartPalette): string {
  const label = escape(drawing.label)
  const { width, height } = drawing
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="${label}" font-family="${FONT_FAMILY.replace(/"/g, '&quot;')}" font-size="${drawing.fontSize}">`,
    `<title>${label}</title>`,
    ...drawing.shapes.map((shape) => shapeToSvg(shape, palette)),
    '</svg>',
  ].join('')
}

const moved = (shape: Shape, dy: number): Shape => {
  switch (shape.kind) {
    case 'line':
      return { ...shape, y1: shape.y1 + dy, y2: shape.y2 + dy }
    case 'polygon':
    case 'path':
      return { ...shape, points: shape.points.map(([x, y]): [number, number] => [x, y + dy]) }
    case 'circle':
      return { ...shape, cy: shape.cy + dy }
    default:
      return { ...shape, y: shape.y + dy }
  }
}

/** Drawings one under the other, as one: the summary plots of several columns in a single image. */
export function stackDrawings(drawings: readonly Drawing[], label: string): Drawing | null {
  if (drawings.length === 0) return null
  if (drawings.length === 1) return { ...drawings[0], label }
  let top = 0
  const shapes: Shape[] = []
  for (const drawing of drawings) {
    shapes.push(...drawing.shapes.map((shape) => moved(shape, top)))
    top += drawing.height
  }
  return { width: Math.max(...drawings.map((d) => d.width)), height: top, label, fontSize: drawings[0].fontSize, shapes }
}
