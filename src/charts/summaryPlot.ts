// A five-number summary drawn as a box: box from Q1 to Q3 with the median, whiskers to the
// minimum and maximum, and the mean as a diamond. Built as an SVG string so the Output pane and
// exported reports draw the same picture.

/** Colors for the plot: CSS variables in the app (so dark mode follows), fixed colors in files. */
export interface ChartPalette {
  box: string
  boxFill: string
  mean: string
  text: string
  muted: string
  axis: string
}

export const APP_PALETTE: ChartPalette = {
  box: 'var(--accent)',
  boxFill: 'var(--accent-soft)',
  mean: 'var(--danger)',
  text: 'var(--text)',
  muted: 'var(--text-muted)',
  axis: 'var(--border)',
}

export const PRINT_PALETTE: ChartPalette = {
  box: '#1f4fbf',
  boxFill: '#e3eafa',
  mean: '#b42318',
  text: '#1b1f24',
  muted: '#57606b',
  axis: '#b8bec7',
}

export interface FiveNumbers {
  min: number | null
  q1: number | null
  median: number | null
  q3: number | null
  max: number | null
  mean: number | null
}

const WIDTH = 400
const HEIGHT = 92
const SIDE = 16
const BOX_Y = 30
const BOX_H = 22
const AXIS_Y = 66

const escape = (text: string) =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

/** 1, 2 or 5 times a power of ten, at least `raw`. */
function niceStep(raw: number): number {
  const power = 10 ** Math.floor(Math.log10(raw))
  const unit = raw / power
  const e = 1e-9 // (20.05 − 20) / 5 is 0.010000000000000142, still a step of 0.01
  return (unit <= 1 + e ? 1 : unit <= 2 + e ? 2 : unit <= 5 + e ? 5 : 10) * power
}

/** Round tick values from at or below `lo` to at or above `hi`, about five of them, and the decimals they need. */
export function axisTicks(lo: number, hi: number): { ticks: number[]; decimals: number } {
  if (lo === hi) {
    const half = lo === 0 ? 1 : Math.abs(lo) * 0.2
    return axisTicks(lo - half, hi + half)
  }
  const step = niceStep((hi - lo) / 5)
  const decimals = Math.max(0, -Math.floor(Math.log10(step) + 1e-9))
  const first = Math.floor(lo / step + 1e-9)
  const last = Math.ceil(hi / step - 1e-9)
  const ticks: number[] = []
  // Rounding each tick to the step's decimals keeps 0.30000000000000004 out of the labels.
  for (let i = first; i <= last; i++) ticks.push(Number((i * step).toFixed(decimals)) + 0)
  return { ticks, decimals }
}

/**
 * The plot for one variable, or null when a statistic is missing (an empty column). `label`
 * describes it for screen readers; `decimal` is the region's decimal separator.
 */
export function summaryPlot(
  stats: FiveNumbers,
  options: { name: string; label: string; decimal: '.' | ','; palette: ChartPalette },
): string | null {
  const { min, q1, median, q3, max, mean } = stats
  if (min === null || q1 === null || median === null || q3 === null || max === null || mean === null) return null
  const { palette: p, decimal } = options
  const { ticks, decimals } = axisTicks(min, max)
  const lo = ticks[0]
  const hi = ticks[ticks.length - 1]
  const x = (value: number) => SIDE + ((value - lo) / (hi - lo)) * (WIDTH - 2 * SIDE)
  const n = (value: number) => Number(value.toFixed(2))
  const mid = BOX_Y + BOX_H / 2
  const label = escape(options.label)
  const tickText = (value: number) => {
    const text = value.toFixed(decimals)
    return decimal === ',' ? text.replace('.', ',') : text
  }
  const mx = x(mean)
  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${WIDTH} ${HEIGHT}" width="${WIDTH}" height="${HEIGHT}" role="img" aria-label="${label}" font-family="system-ui, -apple-system, 'Segoe UI', Roboto, Arial, sans-serif" font-size="13">`,
    `<title>${label}</title>`,
    `<text x="${SIDE}" y="16" fill="${p.text}" font-weight="600">${escape(options.name)}</text>`,
    `<line x1="${SIDE}" y1="${AXIS_Y}" x2="${WIDTH - SIDE}" y2="${AXIS_Y}" stroke="${p.axis}"/>`,
    ...ticks.flatMap((tick) => [
      `<line x1="${n(x(tick))}" y1="${AXIS_Y}" x2="${n(x(tick))}" y2="${AXIS_Y + 4}" stroke="${p.axis}"/>`,
      `<text data-part="tick" x="${n(x(tick))}" y="${AXIS_Y + 17}" fill="${p.muted}" text-anchor="middle">${tickText(tick)}</text>`,
    ]),
    `<line data-part="whisker" x1="${n(x(min))}" y1="${mid}" x2="${n(x(q1))}" y2="${mid}" stroke="${p.box}" stroke-width="1.5"/>`,
    `<line data-part="whisker" x1="${n(x(q3))}" y1="${mid}" x2="${n(x(max))}" y2="${mid}" stroke="${p.box}" stroke-width="1.5"/>`,
    ...[min, max].map((v) => `<line x1="${n(x(v))}" y1="${mid - 6}" x2="${n(x(v))}" y2="${mid + 6}" stroke="${p.box}" stroke-width="1.5"/>`),
    `<rect data-part="box" x="${n(x(q1))}" y="${BOX_Y}" width="${n(x(q3) - x(q1))}" height="${BOX_H}" fill="${p.boxFill}" stroke="${p.box}" stroke-width="1.5"/>`,
    `<line data-part="median" x1="${n(x(median))}" y1="${BOX_Y}" x2="${n(x(median))}" y2="${BOX_Y + BOX_H}" stroke="${p.box}" stroke-width="2.5"/>`,
    `<path data-part="mean" d="M${n(mx)} ${mid - 6}L${n(mx + 6)} ${mid}L${n(mx)} ${mid + 6}L${n(mx - 6)} ${mid}Z" fill="${p.mean}" stroke="#ffffff" stroke-width="1"/>`,
    '</svg>',
  ]
  return parts.join('')
}
