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
}

export type ColorRole = keyof ChartPalette

export const APP_PALETTE: ChartPalette = {
  box: 'var(--accent)',
  boxFill: 'var(--accent-soft)',
  mean: 'var(--danger)',
  text: 'var(--text)',
  muted: 'var(--text-muted)',
  axis: 'var(--border)',
  paper: 'var(--surface)',
}

export const PRINT_PALETTE: ChartPalette = {
  box: '#1f4fbf',
  boxFill: '#e3eafa',
  mean: '#b42318',
  text: '#1b1f24',
  muted: '#57606b',
  axis: '#b8bec7',
  paper: '#ffffff',
}

/** `part` names a shape for tests and styling; it draws nothing. */
export type Shape =
  | { kind: 'line'; x1: number; y1: number; x2: number; y2: number; color: ColorRole; width: number; part?: string }
  | { kind: 'rect'; x: number; y: number; w: number; h: number; fill: ColorRole; color: ColorRole; width: number; part?: string }
  | { kind: 'polygon'; points: [number, number][]; fill: ColorRole; color: ColorRole; width: number; part?: string }
  | { kind: 'text'; x: number; y: number; text: string; color: ColorRole; anchor?: 'start' | 'middle' | 'end'; bold?: boolean; part?: string }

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

function shapeToSvg(shape: Shape, p: ChartPalette): string {
  const part = shape.part ? ` data-part="${shape.part}"` : ''
  switch (shape.kind) {
    case 'line':
      return `<line${part} x1="${shape.x1}" y1="${shape.y1}" x2="${shape.x2}" y2="${shape.y2}" stroke="${p[shape.color]}"${shape.width === 1 ? '' : ` stroke-width="${shape.width}"`}/>`
    case 'rect':
      return `<rect${part} x="${shape.x}" y="${shape.y}" width="${shape.w}" height="${shape.h}" fill="${p[shape.fill]}" stroke="${p[shape.color]}" stroke-width="${shape.width}"/>`
    case 'polygon': {
      const d = shape.points.map(([x, y], i) => `${i ? 'L' : 'M'}${x} ${y}`).join('')
      return `<path${part} d="${d}Z" fill="${p[shape.fill]}" stroke="${p[shape.color]}" stroke-width="${shape.width}"/>`
    }
    case 'text': {
      const anchor = shape.anchor && shape.anchor !== 'start' ? ` text-anchor="${shape.anchor}"` : ''
      const weight = shape.bold ? ' font-weight="600"' : ''
      return `<text${part} x="${shape.x}" y="${shape.y}" fill="${p[shape.color]}"${anchor}${weight}>${escape(shape.text)}</text>`
    }
  }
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
      return { ...shape, points: shape.points.map(([x, y]): [number, number] => [x, y + dy]) }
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
