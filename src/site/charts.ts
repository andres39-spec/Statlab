// Draws the charts in the Learn articles as inline SVG, at build time, from the small JSON
// descriptions in ```chart blocks (format in content/learn/README.md). Colors come from CSS
// classes, so the charts follow the page's light and dark themes.
import { normalCdf, normalPdf } from '../data/distributions.ts'
import type { Lang } from '../i18n/i18n'

export class ChartError extends Error {}

const LABELS = {
  en: { ucl: 'UCL', lcl: 'LCL', center: 'CL', median: 'Median', lsl: 'LSL', usl: 'USL', target: 'Target', cumulative: 'Cumulative %', count: 'Count', frequency: 'Frequency', density: 'Density' },
  es: { ucl: 'LCS', lcl: 'LCI', center: 'LC', median: 'Mediana', lsl: 'LIE', usl: 'LSE', target: 'Objetivo', cumulative: '% acumulado', count: 'Conteo', frequency: 'Frecuencia', density: 'Densidad' },
} satisfies Record<Lang, Record<string, string>>

type Labels = (typeof LABELS)['en']

const W = 640
const BASE_H = 300

// ---- Reading the JSON ---------------------------------------------------------------------------

type Spec = Record<string, unknown>

function numbers(spec: Spec, key: string, { min = 1 } = {}): number[] {
  const value = spec[key]
  if (!Array.isArray(value) || value.length < min || !value.every((v) => typeof v === 'number' && Number.isFinite(v))) {
    throw new ChartError(`"${key}" must be a list of at least ${min} numbers`)
  }
  return value as number[]
}

function strings(spec: Spec, key: string, length?: number): string[] {
  const value = spec[key]
  if (!Array.isArray(value) || !value.every((v) => typeof v === 'string' || typeof v === 'number')) {
    throw new ChartError(`"${key}" must be a list of labels`)
  }
  if (length !== undefined && value.length !== length) throw new ChartError(`"${key}" must have ${length} entries, one per value`)
  return value.map(String)
}

function optionalNumber(spec: Spec, key: string): number | undefined {
  const value = spec[key]
  if (value === undefined || value === null) return undefined
  if (typeof value !== 'number' || !Number.isFinite(value)) throw new ChartError(`"${key}" must be a number`)
  return value
}

function optionalString(spec: Spec, key: string): string | undefined {
  const value = spec[key]
  if (value === undefined || value === null) return undefined
  if (typeof value !== 'string') throw new ChartError(`"${key}" must be text`)
  return value
}

/** A list of `n` short labels, with null (or "") where there is none. */
function optionalLabels(spec: Spec, key: string, n: number): (string | null)[] | undefined {
  const value = spec[key]
  if (value === undefined || value === null) return undefined
  if (!Array.isArray(value) || value.length !== n || !value.every((v) => v === null || typeof v === 'string' || typeof v === 'number')) {
    throw new ChartError(`"${key}" must be a list of ${n} labels or nulls, one per point`)
  }
  return value.map((v) => (v === null || v === '' ? null : String(v)))
}

/** The least range an axis shows, from optional min and max keys; the data can widen it. */
function leastRange(spec: Spec, minKey: string, maxKey: string): number[] {
  const min = optionalNumber(spec, minKey)
  const max = optionalNumber(spec, maxKey)
  if (min !== undefined && max !== undefined && min >= max) throw new ChartError(`"${minKey}" must be less than "${maxKey}"`)
  return [min, max].filter((v): v is number => v !== undefined)
}

/** A control limit or center line: one number, or one per point (null where there is none). */
function limit(spec: Spec, key: string, n: number, required: boolean): (number | null)[] | undefined {
  const value = spec[key]
  if (value === undefined || value === null) {
    if (required) throw new ChartError(`"${key}" is required`)
    return undefined
  }
  if (typeof value === 'number' && Number.isFinite(value)) return Array.from({ length: n }, () => value)
  if (Array.isArray(value) && value.length === n && value.every((v) => v === null || (typeof v === 'number' && Number.isFinite(v)))) {
    return value as (number | null)[]
  }
  throw new ChartError(`"${key}" must be a number or a list of ${n} numbers`)
}

// ---- Scales, ticks and text ---------------------------------------------------------------------

const esc = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
const r1 = (v: number) => Math.round(v * 10) / 10

function niceStep(raw: number): number {
  const power = 10 ** Math.floor(Math.log10(raw))
  const f = raw / power
  return (f <= 1 ? 1 : f <= 2 ? 2 : f <= 2.5 ? 2.5 : f <= 5 ? 5 : 10) * power
}

/** Decimals needed to show multiples of `step` exactly. */
function stepDecimals(step: number): number {
  for (let d = 0; d < 10; d++) if (Math.abs(Math.round(step * 10 ** d) - step * 10 ** d) < 1e-6) return d
  return 10
}

interface Axis {
  min: number
  max: number
  ticks: number[]
  decimals: number
}

/** A padded range covering `values`, with about `count` round ticks inside it. */
function axis(values: number[], { count = 5, includeZero = false, pad = 0.06, integer = false } = {}): Axis {
  let min = Math.min(...values, ...(includeZero ? [0] : []))
  let max = Math.max(...values, ...(includeZero ? [0] : []))
  if (min === max) {
    const spread = Math.abs(min) * 0.1 || 1
    min -= spread
    max += spread
  }
  const span = max - min
  if (!(includeZero && min === 0)) min -= span * pad
  max += span * pad
  let step = niceStep((max - min) / count)
  if (integer) step = Math.max(1, Math.round(step))
  const ticks: number[] = []
  for (let t = Math.ceil(min / step - 1e-9) * step; t <= max + step * 1e-9; t += step) ticks.push(Number(t.toFixed(10)))
  return { min, max, ticks, decimals: stepDecimals(step) }
}

const linear = (d0: number, d1: number, r0: number, r1: number) => (v: number) => r0 + ((v - d0) / (d1 - d0)) * (r1 - r0)

/** A value for a label: five significant digits, without trailing zeros. */
const short = (v: number) => String(Number(v.toPrecision(5)))

interface Frame {
  left: number
  right: number
  top: number
  bottom: number
  height: number
}

/** The plot area. Room for category names below the axis makes the chart taller, not the plot shorter. */
function layout({ xLabel, categoryRoom = 0, right = 64, top = 16 }: { xLabel?: string; categoryRoom?: number; right?: number; top?: number }): Frame {
  const height = BASE_H + categoryRoom
  return { left: 60, right: W - right, top, bottom: height - 30 - categoryRoom - (xLabel ? 18 : 0), height }
}

function yAxis(f: Frame, a: Axis, y: (v: number) => number, label?: string, side: 'left' | 'right' = 'left', format?: (v: number) => string): string {
  const out: string[] = []
  for (const t of a.ticks) {
    const py = r1(y(t))
    if (side === 'left') out.push(`<line class="c-grid" x1="${f.left}" x2="${f.right}" y1="${py}" y2="${py}"/>`)
    const text = format ? format(t) : t.toFixed(a.decimals)
    out.push(
      side === 'left'
        ? `<text class="c-tick" x="${f.left - 6}" y="${py}" text-anchor="end" dominant-baseline="middle">${esc(text)}</text>`
        : `<text class="c-tick" x="${f.right + 6}" y="${py}" text-anchor="start" dominant-baseline="middle">${esc(text)}</text>`,
    )
  }
  if (label) {
    const x = side === 'left' ? 14 : W - 8
    const cy = r1((f.top + f.bottom) / 2)
    out.push(`<text class="c-label" x="${x}" y="${cy}" text-anchor="middle" transform="rotate(-90 ${x} ${cy})">${esc(label)}</text>`)
  }
  return out.join('')
}

function frameLines(f: Frame): string {
  return `<line class="c-axis" x1="${f.left}" x2="${f.right}" y1="${f.bottom}" y2="${f.bottom}"/><line class="c-axis" x1="${f.left}" x2="${f.left}" y1="${f.top}" y2="${f.bottom}"/>`
}

function xLabelText(f: Frame, label?: string): string {
  return label ? `<text class="c-label" x="${r1((f.left + f.right) / 2)}" y="${f.height - 8}" text-anchor="middle">${esc(label)}</text>` : ''
}

/** Room below the axis for category names: rotated when they are long or many. */
function categoryRoom(names: string[]): { room: number; rotate: boolean } {
  const longest = Math.max(...names.map((n) => n.length))
  const rotate = longest > 10 || names.length * Math.max(longest, 3) * 7 > W - 140
  return { rotate, room: rotate ? Math.min(110, Math.round(Math.min(longest, 24) * 4.6)) : 0 }
}

function categoryLabels(f: Frame, names: string[], centers: number[], rotate: boolean): string {
  return names
    .map((name, i) => {
      const text = esc(name.length > 24 ? `${name.slice(0, 23)}…` : name)
      const x = r1(centers[i])
      const y = f.bottom + 16
      return rotate
        ? `<text class="c-tick" x="${x}" y="${y - 4}" text-anchor="end" transform="rotate(-35 ${x} ${y - 4})">${text}</text>`
        : `<text class="c-tick" x="${x}" y="${y}" text-anchor="middle">${text}</text>`
    })
    .join('')
}

/** Tick labels for points 1..n (or the given labels), at most about ten of them. */
function indexTicks(f: Frame, n: number, x: (i: number) => number, labels?: string[]): string {
  const step = Math.max(1, Math.ceil(n / 10))
  const out: string[] = []
  for (let i = 0; i < n; i += step) {
    out.push(`<text class="c-tick" x="${r1(x(i))}" y="${f.bottom + 16}" text-anchor="middle">${esc(labels ? labels[i] : String(i + 1))}</text>`)
  }
  return out.join('')
}

const pathOf = (points: [number, number][]) => points.map(([x, y], i) => `${i ? 'L' : 'M'}${r1(x)} ${r1(y)}`).join('')

// ---- Chart types --------------------------------------------------------------------------------

function control(spec: Spec, labels: Labels): string {
  const y = numbers(spec, 'y', { min: 2 })
  const n = y.length
  const center = limit(spec, 'center', n, true)!
  const ucl = limit(spec, 'ucl', n, false)
  const lcl = limit(spec, 'lcl', n, false)
  const xLabels = spec.x === undefined ? undefined : strings(spec, 'x', n)
  const xLabel = optionalString(spec, 'xLabel')
  const flags = optionalLabels(spec, 'flags', n)
  const divider = optionalNumber(spec, 'divider')
  if (divider !== undefined && !(Number.isInteger(divider) && divider >= 1 && divider < n)) {
    throw new ChartError(`"divider" must be a whole number from 1 to ${n - 1}: the last point before the line`)
  }
  const phases = spec.phases === undefined ? undefined : strings(spec, 'phases', 2)
  if (phases && divider === undefined) throw new ChartError('"phases" needs a "divider"')
  const all = [...y, ...[center, ucl ?? [], lcl ?? []].flat().filter((v): v is number => v !== null), ...leastRange(spec, 'yMin', 'yMax')]
  const f = layout({ xLabel, right: 78, top: phases ? 30 : 16 })
  const a = axis(all)
  const sy = linear(a.min, a.max, f.bottom, f.top)
  const half = (f.right - f.left - 16) / Math.max(1, n - 1) / 2
  const sx = linear(0, Math.max(1, n - 1), f.left + 8, f.right - 8)

  const line = (values: (number | null)[], cls: string, name: string) => {
    const segments: string[] = []
    let open = false
    values.forEach((v, i) => {
      if (v === null) {
        open = false
        return
      }
      const x0 = r1(i === 0 ? sx(0) : sx(i) - half)
      const x1 = r1(i === n - 1 ? sx(i) : sx(i) + half)
      segments.push(`${open ? 'L' : 'M'}${x0} ${r1(sy(v))}H${x1}`)
      open = true
    })
    const last = [...values].reverse().find((v): v is number => v !== null)
    const label = last === undefined ? '' : `<text class="c-limit-label" x="${f.right + 4}" y="${r1(sy(last))}" dominant-baseline="middle">${esc(`${name}=${short(last)}`)}</text>`
    return `<path class="${cls}" d="${segments.join('')}"/>${label}`
  }

  const out = (i: number) => (ucl?.[i] != null && y[i] > ucl[i]!) || (lcl?.[i] != null && y[i] < lcl[i]!) || flags?.[i] != null
  const points = y.map((v, i) => `<circle class="${out(i) ? 'c-out' : 'c-point'}" cx="${r1(sx(i))}" cy="${r1(sy(v))}" r="3.2"/>`).join('')
  const flagText = (flags ?? [])
    .map((flag, i) => (flag === null ? '' : `<text class="c-flag" x="${r1(sx(i))}" y="${r1(sy(y[i]) - 7)}" text-anchor="middle">${esc(flag)}</text>`))
    .join('')
  let dividerLine = ''
  if (divider !== undefined) {
    const dx = r1((sx(divider - 1) + sx(divider)) / 2)
    dividerLine = `<line class="c-divider" x1="${dx}" x2="${dx}" y1="${f.top - (phases ? 16 : 0)}" y2="${f.bottom}"/>`
    if (phases) {
      dividerLine +=
        `<text class="c-phase" x="${r1(dx - 6)}" y="${f.top - 8}" text-anchor="end">${esc(phases[0])}</text>` +
        `<text class="c-phase" x="${r1(dx + 6)}" y="${f.top - 8}" text-anchor="start">${esc(phases[1])}</text>`
    }
  }
  return [
    yAxis(f, a, sy, optionalString(spec, 'yLabel')),
    frameLines(f),
    dividerLine,
    line(center, 'c-center', labels.center),
    ucl ? line(ucl, 'c-limit', labels.ucl) : '',
    lcl ? line(lcl, 'c-limit', labels.lcl) : '',
    `<path class="c-line" d="${pathOf(y.map((v, i) => [sx(i), sy(v)]))}"/>`,
    points,
    flagText,
    indexTicks(f, n, sx, xLabels),
    xLabelText(f, xLabel),
  ].join('')
}

function median(sorted: number[]): number {
  const m = sorted.length / 2
  return sorted.length % 2 ? sorted[Math.floor(m)] : (sorted[m - 1] + sorted[m]) / 2
}

function run(spec: Spec, labels: Labels): string {
  const y = numbers(spec, 'y', { min: 2 })
  const centerValue = optionalNumber(spec, 'center') ?? median([...y].sort((p, q) => p - q))
  const name = spec.center === undefined ? labels.median : labels.center
  const xLabel = optionalString(spec, 'xLabel')
  const f = layout({ xLabel, right: 90 })
  const a = axis([...y, centerValue])
  const sy = linear(a.min, a.max, f.bottom, f.top)
  const sx = linear(0, y.length - 1, f.left + 8, f.right - 8)
  const cy = r1(sy(centerValue))
  return [
    yAxis(f, a, sy, optionalString(spec, 'yLabel')),
    frameLines(f),
    `<line class="c-center" x1="${f.left}" x2="${f.right}" y1="${cy}" y2="${cy}"/>`,
    `<text class="c-limit-label" x="${f.right + 4}" y="${cy}" dominant-baseline="middle">${esc(`${name}=${short(centerValue)}`)}</text>`,
    `<path class="c-line" d="${pathOf(y.map((v, i) => [sx(i), sy(v)]))}"/>`,
    y.map((v, i) => `<circle class="c-point" cx="${r1(sx(i))}" cy="${r1(sy(v))}" r="3.2"/>`).join(''),
    indexTicks(f, y.length, sx),
    xLabelText(f, xLabel),
  ].join('')
}

/** The normal curve to draw over a histogram: given, or fitted to the values (sample standard deviation). */
function normalOverlay(spec: Spec, values: number[]): { mean: number; sd: number } | undefined {
  const value = spec.normal
  if (value === undefined || value === null || value === false) return undefined
  if (value === true) {
    const mean = values.reduce((s, v) => s + v, 0) / values.length
    const sd = Math.sqrt(values.reduce((s, v) => s + (v - mean) ** 2, 0) / (values.length - 1))
    return sd > 0 ? { mean, sd } : undefined
  }
  if (typeof value !== 'object' || Array.isArray(value)) throw new ChartError('"normal" must be true or { "mean", "sd" }')
  const mean = optionalNumber(value as Spec, 'mean')
  const sd = optionalNumber(value as Spec, 'sd')
  if (mean === undefined || sd === undefined || sd <= 0) throw new ChartError('"normal" needs a "mean" and a positive "sd"')
  return { mean, sd }
}

/** Labelled vertical lines: [{ "value": 5, "label": "μ" }]. */
function markers(spec: Spec): { value: number; label: string }[] {
  const value = spec.markers
  if (value === undefined || value === null) return []
  if (!Array.isArray(value)) throw new ChartError('"markers" must be a list of { "value", "label" }')
  return value.map((m, i) => {
    if (typeof m !== 'object' || m === null) throw new ChartError(`marker ${i + 1} must be an object with "value" and "label"`)
    const v = optionalNumber(m as Spec, 'value')
    if (v === undefined) throw new ChartError(`marker ${i + 1} needs a "value"`)
    return { value: v, label: optionalString(m as Spec, 'label') ?? '' }
  })
}

function histogram(spec: Spec, labels: Labels): string {
  const values = numbers(spec, 'values', { min: 2 })
  const lsl = optionalNumber(spec, 'lsl')
  const usl = optionalNumber(spec, 'usl')
  const target = optionalNumber(spec, 'target')
  const asked = optionalNumber(spec, 'bins')
  const bins = asked ?? Math.ceil(Math.log2(values.length) + 1)
  if (!Number.isInteger(bins) || bins < 1 || bins > 60) throw new ChartError('"bins" must be a whole number from 1 to 60')
  const lo = Math.min(...values)
  const hi = Math.max(...values)
  // "bins" asks for exactly that many equal bins from the minimum to the maximum, as an article
  // describes them; otherwise the bins have a round width (0.05, 0.1, 0.2...) and round edges.
  const exact = asked !== undefined && lo !== hi
  const width = exact ? (hi - lo) / bins : lo === hi ? 1 : niceStep((hi - lo) / bins)
  const start = exact ? lo : Math.floor(lo / width + 1e-9) * width
  const count = exact ? bins : Math.max(1, Math.floor((hi - start) / width + 1e-9) + 1)
  const counts = new Array<number>(count).fill(0)
  for (const v of values) counts[Math.min(count - 1, Math.floor((v - start) / width + 1e-9))]++
  const normal = normalOverlay(spec, values)
  const marks = markers(spec)

  const xLabel = optionalString(spec, 'xLabel')
  const f = layout({ xLabel, right: 24, top: 28 })
  const xa = axis(
    [start, start + count * width, ...[lsl, usl, target].filter((v): v is number => v !== undefined), ...marks.map((m) => m.value), ...leastRange(spec, 'xMin', 'xMax')],
    { pad: 0.03 },
  )
  const sx = linear(xa.min, xa.max, f.left, f.right)
  // The normal curve in counts: density × number of values × bin width.
  const curvePoints = normal
    ? Array.from({ length: 121 }, (_, i) => {
        const x = xa.min + ((xa.max - xa.min) * i) / 120
        return [x, (normalPdf(x, normal.mean, normal.sd) ?? 0) * values.length * width] as [number, number]
      })
    : []
  const ya = axis([...counts, ...curvePoints.map(([, c]) => c)], { includeZero: true, integer: true, pad: 0.08 })
  const sy = linear(ya.min, ya.max, f.bottom, f.top)
  const bars = counts
    .map((c, i) => {
      const x0 = sx(start + i * width)
      const x1 = sx(start + (i + 1) * width)
      return c ? `<rect class="c-bar" x="${r1(x0 + 0.5)}" y="${r1(sy(c))}" width="${r1(x1 - x0 - 1)}" height="${r1(sy(0) - sy(c))}"/>` : ''
    })
    .join('')
  const specLine = (v: number | undefined, cls: string, name: string) =>
    v === undefined
      ? ''
      : `<line class="${cls}" x1="${r1(sx(v))}" x2="${r1(sx(v))}" y1="${f.top - 4}" y2="${f.bottom}"/><text class="c-limit-label" x="${r1(sx(v))}" y="${f.top - 10}" text-anchor="middle">${esc(name)}</text>`
  const xTicks = xa.ticks
    .map((t) => `<text class="c-tick" x="${r1(sx(t))}" y="${f.bottom + 16}" text-anchor="middle">${t.toFixed(xa.decimals)}</text>`)
    .join('')
  return [
    yAxis(f, ya, sy, optionalString(spec, 'yLabel') ?? labels.frequency),
    bars,
    frameLines(f),
    curvePoints.length ? `<path class="c-curve" d="${pathOf(curvePoints.map(([x, c]) => [sx(x), sy(c)]))}"/>` : '',
    specLine(lsl, 'c-spec', labels.lsl),
    specLine(usl, 'c-spec', labels.usl),
    specLine(target, 'c-target', labels.target),
    marks.map((m) => specLine(m.value, 'c-marker', m.label)).join(''),
    xTicks,
    xLabelText(f, xLabel),
  ].join('')
}

/** A percentage for a probability, with two decimals, and never 0% or 100% for an area that is not. */
function percentText(p: number): string {
  const percent = p * 100
  if (percent > 0 && percent < 0.005) return '<0.01%'
  if (percent < 100 && percent >= 99.995) return '>99.99%'
  return `${percent.toFixed(2)}%`
}

/** A normal curve, with the area between `from` and `to` shaded and labelled with its probability. */
function curve(spec: Spec, labels: Labels): string {
  const mean = optionalNumber(spec, 'mean')
  const sd = optionalNumber(spec, 'sd')
  if (mean === undefined) throw new ChartError('"mean" is required')
  if (sd === undefined || sd <= 0) throw new ChartError('"sd" must be a number more than zero')
  const xMin = optionalNumber(spec, 'xMin') ?? mean - 4 * sd
  const xMax = optionalNumber(spec, 'xMax') ?? mean + 4 * sd
  if (xMin >= xMax) throw new ChartError('"xMin" must be less than "xMax"')
  const from = optionalNumber(spec, 'from')
  const to = optionalNumber(spec, 'to')
  if (from !== undefined && to !== undefined && from > to) throw new ChartError('"from" must not be more than "to"')
  const xLabel = optionalString(spec, 'xLabel')
  const f = layout({ xLabel, right: 24, top: 28 })
  const xa: Axis = { ...axis([xMin, xMax], { pad: 0 }), min: xMin, max: xMax }
  xa.ticks = xa.ticks.filter((t) => t >= xMin - 1e-9 && t <= xMax + 1e-9)
  const sx = linear(xMin, xMax, f.left, f.right)
  const density = (x: number) => normalPdf(x, mean, sd) ?? 0
  const peakAt = Math.min(Math.max(mean, xMin), xMax)
  const ya = axis([0, density(peakAt)], { includeZero: true, pad: 0.1 })
  const sy = linear(ya.min, ya.max, f.bottom, f.top)
  const along = (a: number, b: number, steps: number) => Array.from({ length: steps + 1 }, (_, i) => a + ((b - a) * i) / steps)
  const outline = along(xMin, xMax, 200).map((x) => [sx(x), sy(density(x))] as [number, number])

  let area = ''
  if (from !== undefined || to !== undefined) {
    const a = Math.max(from ?? -Infinity, xMin)
    const b = Math.min(to ?? Infinity, xMax)
    if (a < b) {
      const top = along(a, b, Math.max(2, Math.ceil((200 * (b - a)) / (xMax - xMin)))).map((x) => [sx(x), sy(density(x))] as [number, number])
      area = `<path class="c-area" d="${pathOf([[sx(a), sy(0)], ...top, [sx(b), sy(0)]])}Z"/>`
    }
    const p = (to === undefined ? 1 : normalCdf(to, mean, sd)!) - (from === undefined ? 0 : normalCdf(from, mean, sd)!)
    const mid = a < b ? (a + b) / 2 : Math.min(Math.max(from ?? to ?? mean, xMin), xMax)
    const x = Math.min(Math.max(sx(mid), f.left + 30), f.right - 30)
    // Inside the shaded area when it is tall enough, else just above the curve.
    const height = sy(0) - sy(density(mid))
    const y = Math.max(height > 44 ? sy(density(mid) / 2) : sy(density(mid)) - 12, f.top + 12)
    area += `<text class="c-area-label" x="${r1(x)}" y="${r1(y)}" text-anchor="middle" dominant-baseline="middle">${esc(percentText(p))}</text>`
  }
  const bound = (v: number | undefined) =>
    v === undefined || v < xMin || v > xMax
      ? ''
      : `<line class="c-bound" x1="${r1(sx(v))}" x2="${r1(sx(v))}" y1="${f.top - 4}" y2="${f.bottom}"/><text class="c-limit-label" x="${r1(sx(v))}" y="${f.top - 10}" text-anchor="middle">${esc(short(v))}</text>`
  const xTicks = xa.ticks
    .map((t) => `<text class="c-tick" x="${r1(sx(t))}" y="${f.bottom + 16}" text-anchor="middle">${t.toFixed(xa.decimals)}</text>`)
    .join('')
  return [
    yAxis(f, ya, sy, optionalString(spec, 'yLabel') ?? labels.density),
    area,
    frameLines(f),
    mean >= xMin && mean <= xMax ? `<line class="c-target" x1="${r1(sx(mean))}" x2="${r1(sx(mean))}" y1="${r1(sy(density(mean)))}" y2="${f.bottom}"/>` : '',
    `<path class="c-curve" d="${pathOf(outline)}"/>`,
    bound(from),
    bound(to),
    xTicks,
    xLabelText(f, xLabel),
  ].join('')
}

function categories(spec: Spec, valuesKey: string): { names: string[]; values: number[] } {
  const names = strings(spec, 'categories')
  const values = numbers(spec, valuesKey)
  if (names.length !== values.length) throw new ChartError(`"categories" and "${valuesKey}" must have the same length`)
  return { names, values }
}

function pareto(spec: Spec, labels: Labels): string {
  const { names, values } = categories(spec, 'counts')
  if (values.some((v) => v < 0)) throw new ChartError('"counts" cannot be negative')
  const total = values.reduce((s, v) => s + v, 0)
  if (total <= 0) throw new ChartError('"counts" must add up to more than zero')
  const { room, rotate } = categoryRoom(names)
  const f = layout({ categoryRoom: room, right: 56 })
  const ya: Axis = { ...axis([0, total], { includeZero: true, pad: 0 }), min: 0, max: total }
  ya.ticks = ya.ticks.filter((t) => t <= total)
  const sy = linear(0, total, f.bottom, f.top)
  const band = (f.right - f.left) / names.length
  const centers = names.map((_, i) => f.left + band * (i + 0.5))
  let running = 0
  const cumulative = values.map((v) => (running += v))
  const bars = values
    .map((v, i) => `<rect class="c-bar" x="${r1(f.left + band * i + band * 0.12)}" y="${r1(sy(v))}" width="${r1(band * 0.76)}" height="${r1(sy(0) - sy(v))}"/>`)
    .join('')
  const percent: Axis = { min: 0, max: 100, ticks: [0, 20, 40, 60, 80, 100], decimals: 0 }
  return [
    yAxis(f, ya, sy, optionalString(spec, 'yLabel') ?? labels.count),
    yAxis(f, percent, (p) => sy((p / 100) * total), labels.cumulative, 'right', (p) => `${p}%`),
    bars,
    frameLines(f),
    `<line class="c-axis" x1="${f.right}" x2="${f.right}" y1="${f.top}" y2="${f.bottom}"/>`,
    `<path class="c-line c-line--accent" d="${pathOf(cumulative.map((c, i) => [centers[i], sy(c)]))}"/>`,
    cumulative.map((c, i) => `<circle class="c-point c-point--accent" cx="${r1(centers[i])}" cy="${r1(sy(c))}" r="3"/>`).join(''),
    categoryLabels(f, names, centers, rotate),
  ].join('')
}

function bar(spec: Spec): string {
  const { names, values } = categories(spec, 'values')
  const { room, rotate } = categoryRoom(names)
  const f = layout({ categoryRoom: room, right: 24 })
  const a = axis(values, { includeZero: true, pad: 0.08 })
  const sy = linear(a.min, a.max, f.bottom, f.top)
  const band = (f.right - f.left) / names.length
  const centers = names.map((_, i) => f.left + band * (i + 0.5))
  const zero = sy(0)
  const bars = values
    .map((v, i) => {
      const top = Math.min(sy(v), zero)
      return `<rect class="c-bar" x="${r1(f.left + band * i + band * 0.15)}" y="${r1(top)}" width="${r1(band * 0.7)}" height="${r1(Math.abs(zero - sy(v)))}"/>`
    })
    .join('')
  return [yAxis(f, a, sy, optionalString(spec, 'yLabel')), bars, frameLines(f), categoryLabels(f, names, centers, rotate)].join('')
}

function scatter(spec: Spec): string {
  const x = numbers(spec, 'x', { min: 2 })
  const y = numbers(spec, 'y', { min: 2 })
  if (x.length !== y.length) throw new ChartError('"x" and "y" must have the same length')
  const xLabel = optionalString(spec, 'xLabel')
  const f = layout({ xLabel, right: 24 })
  const xa = axis(x)
  const ya = axis(y)
  const sx = linear(xa.min, xa.max, f.left, f.right)
  const sy = linear(ya.min, ya.max, f.bottom, f.top)
  let fit = ''
  if (spec.fit === true) {
    const mx = x.reduce((s, v) => s + v, 0) / x.length
    const my = y.reduce((s, v) => s + v, 0) / y.length
    const sxx = x.reduce((s, v) => s + (v - mx) ** 2, 0)
    if (sxx > 0) {
      const b = x.reduce((s, v, i) => s + (v - mx) * (y[i] - my), 0) / sxx
      const a0 = my - b * mx
      const x0 = Math.min(...x)
      const x1 = Math.max(...x)
      fit = `<path class="c-fit" d="${pathOf([
        [sx(x0), sy(a0 + b * x0)],
        [sx(x1), sy(a0 + b * x1)],
      ])}"/>`
    }
  }
  const xTicks = xa.ticks.map((t) => `<text class="c-tick" x="${r1(sx(t))}" y="${f.bottom + 16}" text-anchor="middle">${t.toFixed(xa.decimals)}</text>`).join('')
  return [
    yAxis(f, ya, sy, optionalString(spec, 'yLabel')),
    frameLines(f),
    fit,
    x.map((v, i) => `<circle class="c-point" cx="${r1(sx(v))}" cy="${r1(sy(y[i]))}" r="3.4"/>`).join(''),
    xTicks,
    xLabelText(f, xLabel),
  ].join('')
}

function lines(spec: Spec): string {
  const series = spec.series
  if (!Array.isArray(series) || series.length < 1 || series.length > 6) throw new ChartError('"series" must be a list of 1 to 6 series')
  const parsed = series.map((s, i) => {
    if (typeof s !== 'object' || s === null) throw new ChartError(`series ${i + 1} must be an object with "name" and "y"`)
    const name = optionalString(s as Spec, 'name') ?? `${i + 1}`
    return { name, y: numbers(s as Spec, 'y', { min: 2 }) }
  })
  const n = parsed[0].y.length
  if (parsed.some((s) => s.y.length !== n)) throw new ChartError('every series must have the same number of points')
  const xLabels = spec.x === undefined ? undefined : strings(spec, 'x', n)
  const xLabel = optionalString(spec, 'xLabel')
  const legend = parsed.length > 1
  const f = layout({ xLabel, right: 24, top: legend ? 34 : 16 })
  const a = axis(parsed.flatMap((s) => s.y))
  const sy = linear(a.min, a.max, f.bottom, f.top)
  const sx = linear(0, n - 1, f.left + 12, f.right - 12)
  const drawn = parsed
    .map(
      (s, k) =>
        `<path class="c-series c-s${k}" d="${pathOf(s.y.map((v, i) => [sx(i), sy(v)]))}"/>` +
        s.y.map((v, i) => `<circle class="c-series-point c-s${k}" cx="${r1(sx(i))}" cy="${r1(sy(v))}" r="3"/>`).join(''),
    )
    .join('')
  let legendText = ''
  if (legend) {
    let lx = f.left
    legendText = parsed
      .map((s, k) => {
        const item = `<line class="c-series c-s${k}" x1="${lx}" x2="${lx + 18}" y1="12" y2="12"/><text class="c-tick" x="${lx + 24}" y="12" dominant-baseline="middle">${esc(s.name)}</text>`
        lx += 36 + s.name.length * 6.5
        return item
      })
      .join('')
  }
  return [yAxis(f, a, sy, optionalString(spec, 'yLabel')), frameLines(f), drawn, legendText, indexTicks(f, n, sx, xLabels), xLabelText(f, xLabel)].join('')
}

/** Quartile at rank (n + 1)p of sorted data, interpolated, kept within the data. */
function quartile(sorted: number[], p: number): number {
  const rank = Math.min(Math.max((sorted.length + 1) * p, 1), sorted.length)
  const low = Math.floor(rank)
  return low >= sorted.length ? sorted[sorted.length - 1] : sorted[low - 1] + (rank - low) * (sorted[low] - sorted[low - 1])
}

function boxplot(spec: Spec): string {
  const groups = spec.groups
  if (!Array.isArray(groups) || groups.length < 1) throw new ChartError('"groups" must be a list of { "name", "values" }')
  const parsed = groups.map((g, i) => {
    if (typeof g !== 'object' || g === null) throw new ChartError(`group ${i + 1} must be an object with "name" and "values"`)
    return { name: optionalString(g as Spec, 'name') ?? `${i + 1}`, values: numbers(g as Spec, 'values', { min: 3 }) }
  })
  const names = parsed.map((g) => g.name)
  const { room, rotate } = categoryRoom(names)
  const f = layout({ categoryRoom: room, right: 24 })
  const a = axis(parsed.flatMap((g) => g.values))
  const sy = linear(a.min, a.max, f.bottom, f.top)
  const band = (f.right - f.left) / parsed.length
  const centers = parsed.map((_, i) => f.left + band * (i + 0.5))
  const boxes = parsed
    .map((g, i) => {
      const sorted = [...g.values].sort((p, q) => p - q)
      const q1 = quartile(sorted, 0.25)
      const q2 = quartile(sorted, 0.5)
      const q3 = quartile(sorted, 0.75)
      const iqr = q3 - q1
      const inside = sorted.filter((v) => v >= q1 - 1.5 * iqr && v <= q3 + 1.5 * iqr)
      const lowW = inside[0]
      const highW = inside[inside.length - 1]
      const cx = centers[i]
      const half = Math.min(36, band * 0.3)
      const outliers = sorted.filter((v) => v < lowW || v > highW)
      return [
        `<line class="c-whisker" x1="${r1(cx)}" x2="${r1(cx)}" y1="${r1(sy(highW))}" y2="${r1(sy(q3))}"/>`,
        `<line class="c-whisker" x1="${r1(cx)}" x2="${r1(cx)}" y1="${r1(sy(q1))}" y2="${r1(sy(lowW))}"/>`,
        `<line class="c-whisker" x1="${r1(cx - half / 2)}" x2="${r1(cx + half / 2)}" y1="${r1(sy(highW))}" y2="${r1(sy(highW))}"/>`,
        `<line class="c-whisker" x1="${r1(cx - half / 2)}" x2="${r1(cx + half / 2)}" y1="${r1(sy(lowW))}" y2="${r1(sy(lowW))}"/>`,
        `<rect class="c-box" x="${r1(cx - half)}" y="${r1(sy(q3))}" width="${r1(half * 2)}" height="${r1(Math.max(1, sy(q1) - sy(q3)))}"/>`,
        `<line class="c-median" x1="${r1(cx - half)}" x2="${r1(cx + half)}" y1="${r1(sy(q2))}" y2="${r1(sy(q2))}"/>`,
        outliers.map((v) => `<circle class="c-out" cx="${r1(cx)}" cy="${r1(sy(v))}" r="3"/>`).join(''),
      ].join('')
    })
    .join('')
  return [yAxis(f, a, sy, optionalString(spec, 'yLabel')), frameLines(f), boxes, categoryLabels(f, names, centers, rotate)].join('')
}

const TYPES = {
  control,
  run,
  histogram,
  pareto,
  bar: (spec: Spec) => bar(spec),
  scatter: (spec: Spec) => scatter(spec),
  lines: (spec: Spec) => lines(spec),
  boxplot: (spec: Spec) => boxplot(spec),
  curve,
} satisfies Record<string, (spec: Spec, labels: Labels) => string>

export const CHART_TYPES = Object.keys(TYPES)

/** The chart's height in px for its spec: taller when category names need room. */
function heightFor(spec: Spec): number {
  if (spec.type === 'pareto' || spec.type === 'bar') return BASE_H + categoryRoom(strings(spec, 'categories')).room
  if (spec.type === 'boxplot' && Array.isArray(spec.groups)) {
    return BASE_H + categoryRoom((spec.groups as Spec[]).map((g, i) => (typeof g?.name === 'string' ? g.name : `${i + 1}`))).room
  }
  return BASE_H
}

export interface ChartOptions {
  /** The id of an element that describes the chart, such as a demo's summary. */
  describedBy?: string
}

/**
 * Draws a chart from its description: an object, as in a ```chart block. `id` must be unique on
 * the page (it labels the SVG). Throws ChartError when the description is not valid.
 */
export function drawChart(spec: unknown, lang: Lang, id: string, options: ChartOptions = {}): { svg: string; title: string } {
  if (typeof spec !== 'object' || spec === null || Array.isArray(spec)) throw new ChartError('must be a JSON object')
  const s = spec as Spec
  const type = s.type
  if (typeof type !== 'string' || !(type in TYPES)) throw new ChartError(`"type" must be one of ${CHART_TYPES.join(', ')}`)
  const title = optionalString(s, 'title')
  if (!title) throw new ChartError('"title" is required')
  const body = TYPES[type as keyof typeof TYPES](s, LABELS[lang])
  const height = heightFor(s)
  const described = options.describedBy ? ` aria-describedby="${esc(options.describedBy)}"` : ''
  const svg = `<svg class="chart__svg" viewBox="0 0 ${W} ${height}" role="img" aria-labelledby="${id}"${described}><title id="${id}">${esc(title)}</title>${body}</svg>`
  return { svg, title }
}

/** Draws a chart from its JSON text. Throws ChartError when the description is not valid. */
export function renderChart(json: string, lang: Lang, id: string): { svg: string; title: string } {
  let spec: unknown
  try {
    spec = JSON.parse(json)
  } catch (error) {
    throw new ChartError(`not valid JSON (${(error as Error).message})`)
  }
  return drawChart(spec, lang, id)
}
