// Interactive demos in the Learn articles: ```demo blocks hold a small JSON description (format
// in content/learn/README.md). The build draws each demo with its starting settings, so search
// engines and readers without JavaScript get a real chart and summary; demoClient.ts then wires
// up the sliders and redraws with the same code and the same seeded data. No DOM here.
import { normalCdf } from '../data/distributions.ts'
import type { Lang } from '../i18n/i18n'
import { ChartError, drawChart } from './charts.ts'
import * as model from './demoModels.ts'

export class DemoError extends Error {}

export type Values = Record<string, number>

export interface Slider {
  name: string
  label: string
  min: number
  max: number
  step: number
  /** The starting value. */
  value: number
  /** The value with its unit, as the page shows it and screen readers read it. */
  format: (value: number) => string
  /** Another slider this one stays at or below (the bounds of an interval). */
  atMost?: string
  /** Another slider this one stays at or above. */
  atLeast?: string
}

export interface Stat {
  label: string
  value: string
}

export interface DemoView {
  svg: string
  summary: string
  stats: Stat[]
}

export interface Demo {
  type: DemoType
  title: string
  /** The description as read, for the page's data-demo attribute. */
  spec: Record<string, unknown>
  sliders(lang: Lang): Slider[]
  view(values: Values, lang: Lang, id: string): DemoView
}

const UI = {
  settings: { en: 'Demo settings', es: 'Ajustes de la demostración' },
  reset: { en: 'Reset', es: 'Restablecer' },
} satisfies Record<string, Record<Lang, string>>

// ---- Text -----------------------------------------------------------------------------------------

const MINUS = '−'

export const escapeHtml = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
const esc = escapeHtml

/** A number with `d` decimals and a typographic minus, never "−0.00". */
function fixed(v: number, d: number): string {
  const text = v.toFixed(d)
  return /^-0(\.0+)?$/.test(text) ? text.slice(1) : text.replace('-', MINUS)
}

/** Like fixed, with a plus sign on positive values. */
function signed(v: number, d: number): string {
  const text = fixed(v, d)
  return text.startsWith(MINUS) || /^0(\.0+)?$/.test(text) ? text : `+${text}`
}

/** Thousands separated by commas, as in en-US and es-MX. */
function grouped(v: number, d = 0): string {
  const [whole, fraction] = fixed(v, d).split('.')
  const withCommas = whole.replace(/\B(?=(\d{3})+(?!\d))/g, ',')
  return fraction === undefined ? withCommas : `${withCommas}.${fraction}`
}

const percent = (p: number) => (p > 0 && p < 0.005 ? '<1%' : p < 1 && p > 0.995 ? '>99%' : `${Math.round(p * 100)}%`)

/** "a, b, and c" in English; "a, b y c" in Spanish. */
export function formatList(items: readonly string[], lang: Lang): string {
  if (items.length <= 1) return items.join('')
  const and = lang === 'en' ? 'and' : 'y'
  if (items.length === 2) return `${items[0]} ${and} ${items[1]}`
  return `${items.slice(0, -1).join(', ')}${lang === 'en' ? ',' : ''} ${and} ${items[items.length - 1]}`
}

/** 0-based indexes as point numbers from 1, with runs of three or more shortened: "points 1, 5–8, and 10". */
export function formatPoints(indexes: readonly number[], lang: Lang): string {
  const parts: string[] = []
  for (let i = 0; i < indexes.length; ) {
    let j = i
    while (j + 1 < indexes.length && indexes[j + 1] === indexes[j] + 1) j++
    if (j - i >= 2) parts.push(`${indexes[i] + 1}–${indexes[j] + 1}`)
    else for (let k = i; k <= j; k++) parts.push(String(indexes[k] + 1))
    i = j + 1
  }
  const one = indexes.length === 1
  return lang === 'en' ? `${one ? 'point' : 'points'} ${formatList(parts, lang)}` : `${one ? 'el punto' : 'los puntos'} ${formatList(parts, lang)}`
}

/** A value with its unit: "10.20 mm", or the bare value without one. */
const withUnit = (value: string, unit: string) => (unit ? `${value} ${unit}` : value)

/** A label with its unit in parentheses. */
const labelled = (label: string, unit: string) => (unit ? `${label} (${unit})` : label)

// ---- Numbers for sliders ------------------------------------------------------------------------------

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

/** Decimals that show a value measured on this scale (σ, say) to about three significant digits. */
const decimalsFor = (scale: number) => Math.min(6, Math.max(0, 2 - Math.floor(Math.log10(Math.abs(scale) || 1))))

/** Drops floating-point noise: 0.30000000000000004 → 0.3. */
const clean = (v: number) => Number(v.toPrecision(12))

/** Number text for an HTML attribute. */
const attr = (v: number) => String(clean(v))

/** The value nearest `v` on the slider's grid min + k × step. */
const snap = (v: number, min: number, step: number) => clean(min + Math.round((v - min) / step) * step)

/** Whether `v` is on the grid origin + k × step (a range input would move any other value). */
const onGrid = (v: number, origin: number, step: number) => Math.abs(snap(v, origin, step) - v) <= 1e-9 * Math.max(1, Math.abs(v))

/** The next nice step below this one: 0.1 → 0.05 → 0.025 → 0.02 → 0.01 → 0.005 … */
function finer(step: number): number {
  const power = 10 ** Math.floor(Math.log10(step) + 1e-9)
  const f = Math.round((step / power) * 1000) / 1000
  return clean((f > 5 ? 5 : f > 2.5 ? 2.5 : f > 2 ? 2 : f > 1 ? 1 : 0.5) * power)
}

/** The most positions a computed slider gets; finer steps would make the arrow keys crawl. */
const MAX_POSITIONS = 5000

/**
 * The coarsest nice step, from `base` down, whose grid from `origin(step)` holds every starting
 * value, so each slider starts exactly where the settings (or their defaults) put it.
 */
function fitStep(base: number, span: number, origin: (step: number) => number, values: Record<string, number>): number {
  let step = base
  for (;;) {
    const misfit = Object.keys(values).find((key) => !onGrid(values[key], origin(step), step))
    if (misfit === undefined) return step
    const next = finer(step)
    if (span / next > MAX_POSITIONS) throw new DemoError(`"${misfit}" has more decimals than its slider can show`)
    step = next
  }
}

// ---- Reading the JSON -----------------------------------------------------------------------------

type Raw = Record<string, unknown>

interface NumberCheck {
  min?: number
  max?: number
  integer?: boolean
  positive?: boolean
  nonzero?: boolean
  /** The value must sit on the grid min + k × step (a slider with a fixed step). */
  step?: number
}

class Reader {
  private readonly raw: Raw

  constructor(raw: Raw) {
    this.raw = raw
  }

  has(key: string): boolean {
    return this.raw[key] !== undefined && this.raw[key] !== null
  }

  number(key: string, fallback: number, check: NumberCheck = {}): number {
    const value = this.has(key) ? this.raw[key] : fallback
    const { min, max } = check
    const steps = check.step === undefined ? '' : ` in steps of ${clean(check.step)}`
    const range = min !== undefined && max !== undefined ? ` from ${clean(min)} to ${clean(max)}${steps}` : ''
    if (typeof value !== 'number' || !Number.isFinite(value)) throw new DemoError(`"${key}" must be a number${range}`)
    if (check.integer && !Number.isInteger(value)) throw new DemoError(`"${key}" must be a whole number${range}`)
    if (check.positive && !(value > 0)) throw new DemoError(`"${key}" must be a number more than 0`)
    if (check.nonzero && value === 0) throw new DemoError(`"${key}" must not be 0`)
    if ((min !== undefined && value < min - 1e-9) || (max !== undefined && value > max + 1e-9)) {
      throw new DemoError(`"${key}" must be a ${check.integer ? 'whole number' : 'number'}${range}`)
    }
    if (check.step !== undefined && min !== undefined && !onGrid(value, min, check.step)) throw new DemoError(`"${key}" must be a number${range}`)
    return value
  }

  text(key: string, fallback = ''): string {
    if (!this.has(key)) return fallback
    const value = this.raw[key]
    if (typeof value !== 'string') throw new DemoError(`"${key}" must be text`)
    return value
  }

  seed(fallback: number): number {
    return this.number('seed', fallback, { integer: true, min: 0, max: 2 ** 32 - 1 })
  }
}

interface Ids {
  chart: string
  summary: string
}

interface Definition<S> {
  /** The settings this type takes, besides "type" and "title". */
  keys: readonly string[]
  parse(read: Reader): S
  sliders(s: S, lang: Lang): Slider[]
  view(s: S, values: Values, lang: Lang, title: string, ids: Ids): DemoView
}

const define = <S>(definition: Definition<S>) => definition

function chart(spec: Record<string, unknown>, lang: Lang, ids: Ids): string {
  try {
    return drawChart(spec, lang, ids.chart, { describedBy: ids.summary }).svg
  } catch (error) {
    if (error instanceof ChartError) throw new DemoError(error.message)
    throw error
  }
}

// ---- control-shift --------------------------------------------------------------------------------

const TEST_NAMES: Record<Lang, Record<model.TestNumber, string>> = {
  en: {
    1: 'a point beyond a control limit',
    2: '9 points in a row on one side of the center line',
    3: '6 points in a row, all increasing or all decreasing',
  },
  es: {
    1: 'un punto fuera de un límite de control',
    2: '9 puntos seguidos del mismo lado de la línea central',
    3: '6 puntos seguidos, todos subiendo o todos bajando',
  },
}

const CHART_WORDS = {
  en: { baseline: 'Baseline: sets the limits', newPoints: 'New points', observation: 'Observation', measurement: 'Measurement', center: 'CL', ucl: 'UCL', lcl: 'LCL' },
  es: { baseline: 'Base: fija los límites', newPoints: 'Puntos nuevos', observation: 'Observación', measurement: 'Medición', center: 'LC', ucl: 'LCS', lcl: 'LCI' },
} satisfies Record<Lang, Record<string, string>>

const controlShift = define({
  keys: ['mean', 'sigma', 'unit', 'xLabel', 'yLabel', 'seed', 'shift', 'spread', 'drift'],
  parse: (read) => ({
    mean: read.number('mean', 50),
    sigma: read.number('sigma', 2, { positive: true }),
    unit: read.text('unit'),
    xLabel: read.text('xLabel'),
    yLabel: read.text('yLabel'),
    seed: read.seed(19),
    shift: read.number('shift', 0, { min: -3, max: 3, step: 0.1 }),
    spread: read.number('spread', 1, { min: 0.5, max: 2.5, step: 0.1 }),
    drift: read.number('drift', 0, { min: 0, max: 0.2, step: 0.01 }),
  }),
  sliders: (s, lang) => [
    { name: 'shift', label: lang === 'en' ? 'Mean shift' : 'Desplazamiento de la media', min: -3, max: 3, step: 0.1, value: snap(s.shift, -3, 0.1), format: (v) => `${signed(v, 1)}σ` },
    { name: 'spread', label: lang === 'en' ? 'Spread' : 'Dispersión', min: 0.5, max: 2.5, step: 0.1, value: snap(s.spread, 0.5, 0.1), format: (v) => `×${fixed(v, 1)}` },
    {
      name: 'drift',
      label: lang === 'en' ? 'Drift per point' : 'Deriva por punto',
      min: 0,
      max: 0.2,
      step: 0.01,
      value: snap(s.drift, 0, 0.01),
      format: (v) => `${fixed(v, 2)}σ`,
    },
  ],
  view(s, values, lang, title, ids) {
    const change = { shift: values.shift, spread: values.spread, drift: values.drift }
    const { values: y, limits, signals } = model.controlShift(s, change)
    const words = CHART_WORDS[lang]
    // Each flagged point shows the lowest test it fails, as control chart software does.
    const flags: (string | null)[] = y.map(() => null)
    for (const signal of signals) for (const p of signal.points) flags[p] ??= String(signal.test)
    const d = decimalsFor(s.sigma)
    const svg = chart(
      {
        type: 'control',
        title,
        y,
        center: limits.center,
        ucl: limits.ucl,
        lcl: limits.lcl,
        flags,
        divider: model.SHIFT_BASELINE,
        phases: [words.baseline, words.newPoints],
        yMin: limits.lcl - 1.5 * limits.sigma,
        yMax: limits.ucl + 1.5 * limits.sigma,
        xLabel: s.xLabel || words.observation,
        yLabel: s.yLabel || labelled(words.measurement, s.unit),
      },
      lang,
      ids,
    )
    const setting =
      lang === 'en'
        ? `New points: mean shift ${signed(change.shift, 1)}σ, spread ×${fixed(change.spread, 1)}, drift ${fixed(change.drift, 2)}σ per point.`
        : `Puntos nuevos: desplazamiento de la media ${signed(change.shift, 1)}σ, dispersión ×${fixed(change.spread, 1)}, deriva ${fixed(change.drift, 2)}σ por punto.`
    const results = signals.length
      ? signals.map((signal) =>
          lang === 'en'
            ? `Test ${signal.test} (${TEST_NAMES.en[signal.test]}) fires on ${formatPoints(signal.points, 'en')}.`
            : `La prueba ${signal.test} (${TEST_NAMES.es[signal.test]}) se activa en ${formatPoints(signal.points, 'es')}.`,
        )
      : [lang === 'en' ? 'No test fires, so the chart gives no signal of a special cause.' : 'Ninguna prueba se activa, así que la gráfica no da señal de una causa especial.']
    return {
      svg,
      summary: [setting, ...results].join(' '),
      stats: [
        { label: words.center, value: withUnit(fixed(limits.center, d), s.unit) },
        { label: words.ucl, value: withUnit(fixed(limits.ucl, d), s.unit) },
        { label: words.lcl, value: withUnit(fixed(limits.lcl, d), s.unit) },
        { label: lang === 'en' ? 'σ estimate (MR̄/1.128)' : 'σ estimada (MR̄/1.128)', value: withUnit(fixed(limits.sigma, d), s.unit) },
      ],
    }
  },
})

// ---- xbar-subgroup ------------------------------------------------------------------------------

const xbarSubgroup = define({
  keys: ['mean', 'sigma', 'shift', 'n', 'unit', 'xLabel', 'yLabel', 'seed'],
  parse: (read) => ({
    mean: read.number('mean', 10),
    sigma: read.number('sigma', 1, { positive: true }),
    shift: read.number('shift', 1, { min: -3, max: 3, nonzero: true }),
    n: read.number('n', 2, { integer: true, min: 2, max: model.XBAR_MAX_N }),
    unit: read.text('unit'),
    xLabel: read.text('xLabel'),
    yLabel: read.text('yLabel'),
    seed: read.seed(10),
  }),
  sliders: (s, lang) => [
    { name: 'n', label: lang === 'en' ? 'Subgroup size' : 'Tamaño del subgrupo', min: 2, max: model.XBAR_MAX_N, step: 1, value: s.n, format: (v) => `n = ${v}` },
  ],
  view(s, values, lang, title, ids) {
    const n = values.n
    const m = model.xbarSubgroups(s, n)
    const d = decimalsFor(s.sigma)
    const shift = `${signed(s.shift, 1)}σ`
    const reach = (k: number) => s.mean + k * s.sigma
    const svg = chart(
      {
        type: 'control',
        title,
        y: m.means,
        center: m.center,
        ucl: m.ucl,
        lcl: m.lcl,
        divider: model.XBAR_BASELINE,
        phases: lang === 'en' ? ['Baseline: sets the limits', `After a ${shift} shift`] : ['Base: fija los límites', `Tras un cambio de ${shift}`],
        yMin: reach(-2.5 + Math.min(0, s.shift)),
        yMax: reach(2.5 + Math.max(0, s.shift)),
        xLabel: s.xLabel || (lang === 'en' ? 'Subgroup' : 'Subgrupo'),
        yLabel: s.yLabel || labelled(lang === 'en' ? 'Subgroup mean' : 'Media del subgrupo', s.unit),
      },
      lang,
      ids,
    )
    const chance = model.detectionChance(s.shift, n)
    const width = withUnit(fixed(model.A2[n] * m.rBar, d), s.unit)
    // R̄ with one more decimal, so the product checks by hand.
    const product = `A₂R̄ = ${model.A2[n].toFixed(3)} × ${fixed(m.rBar, d + 1)} = ${width}`
    const falseAlarms = m.beyond.filter((i) => i < model.XBAR_BASELINE).map((i) => String(i + 1))
    const after = model.XBAR_AFTER
    const arl = fixed(1 / chance, 1)
    let summary: string
    if (lang === 'en') {
      summary =
        `With subgroups of n = ${n}, the limits sit ${product} from the center line. ` +
        `The mean shifts by ${shift} after subgroup ${model.XBAR_BASELINE}, and ${m.detected} of the ${after} subgroups after the shift ${m.detected === 1 ? 'falls' : 'fall'} beyond a limit. ` +
        `Each subgroup after the shift has a ${percent(chance)} chance of doing so, so on average the chart needs ${arl} subgroups to catch this shift.`
      if (falseAlarms.length) {
        summary += falseAlarms.length === 1 ? ` Baseline subgroup ${falseAlarms[0]} also falls beyond a limit, a false alarm.` : ` Baseline subgroups ${formatList(falseAlarms, 'en')} also fall beyond a limit, false alarms.`
      }
    } else {
      summary =
        `Con subgrupos de n = ${n}, los límites quedan a ${product} de la línea central. ` +
        `La media cambia ${shift} después del subgrupo ${model.XBAR_BASELINE}, y ${m.detected} de los ${after} subgrupos después del cambio ${m.detected === 1 ? 'cae' : 'caen'} fuera de un límite. ` +
        `Cada subgrupo después del cambio tiene una probabilidad de ${percent(chance)} de hacerlo, así que en promedio la gráfica necesita ${arl} subgrupos para detectar este cambio.`
      if (falseAlarms.length) {
        summary +=
          falseAlarms.length === 1
            ? ` El subgrupo ${falseAlarms[0]} de la base también cae fuera de un límite: una falsa alarma.`
            : ` Los subgrupos ${formatList(falseAlarms, 'es')} de la base también caen fuera de un límite: falsas alarmas.`
      }
    }
    return {
      svg,
      summary,
      stats: [
        { label: 'A₂', value: model.A2[n].toFixed(3) },
        { label: 'd₂', value: model.D2[n].toFixed(3) },
        { label: 'R̄', value: withUnit(fixed(m.rBar, d + 1), s.unit) },
        { label: lang === 'en' ? 'σ estimate (R̄/d₂)' : 'σ estimada (R̄/d₂)', value: withUnit(fixed(m.sigmaHat, d + 1), s.unit) },
        { label: lang === 'en' ? 'Chance per subgroup' : 'Probabilidad por subgrupo', value: percent(chance) },
      ],
    }
  },
})

// ---- capability ---------------------------------------------------------------------------------

const PARTS = 125

/** Parts per million as text: whole numbers with commas from 100, one decimal below 100. */
function ppmText(ppm: number, lang: Lang): string {
  if (ppm >= 100) return grouped(ppm)
  if (ppm >= 1) return fixed(ppm, 1)
  if (ppm >= 0.01) return fixed(ppm, 2)
  return lang === 'en' ? 'less than 0.01' : 'menos de 0.01'
}

const capability = define({
  keys: ['lsl', 'usl', 'target', 'mean', 'sigma', 'unit', 'xLabel', 'seed'],
  parse(read) {
    const lsl = read.number('lsl', 9)
    const usl = read.number('usl', 11)
    if (!(lsl < usl)) throw new DemoError('"lsl" must be less than "usl"')
    const tolerance = usl - lsl
    const target = read.number('target', (lsl + usl) / 2, { min: lsl, max: usl })
    const mean = read.number('mean', target, { min: lsl, max: usl })
    const meanStep = fitStep(niceStep(tolerance / 100), tolerance, () => lsl, { mean })
    // σ runs from tolerance/24 (Cp = 4) to tolerance/3 (Cp = 0.5), rounded inward to the slider's steps.
    const sigmaMinFor = (step: number) => clean(Math.ceil(tolerance / 24 / step - 1e-9) * step)
    const sigmaMaxFor = (step: number) => clean(Math.floor(tolerance / 3 / step + 1e-9) * step)
    const baseStep = niceStep(tolerance / 240)
    read.number('sigma', tolerance / 8, { positive: true })
    const sigma = read.number('sigma', tolerance / 8, { min: sigmaMinFor(baseStep), max: sigmaMaxFor(baseStep) })
    const sigmaStep = fitStep(baseStep, tolerance / 3, sigmaMinFor, { sigma })
    const sigmaMin = sigmaMinFor(sigmaStep)
    const sigmaMax = sigmaMaxFor(sigmaStep)
    return {
      lsl,
      usl,
      target,
      mean,
      sigma,
      meanStep,
      sigmaStep,
      sigmaMin,
      sigmaMax,
      unit: read.text('unit'),
      xLabel: read.text('xLabel'),
      z: model.normalDeviates(read.seed(39), PARTS),
    }
  },
  sliders: (s, lang) => {
    const md = stepDecimals(s.meanStep)
    const sd = stepDecimals(s.sigmaStep)
    return [
      {
        name: 'mean',
        label: lang === 'en' ? 'Process mean' : 'Media del proceso',
        min: s.lsl,
        max: s.usl,
        step: s.meanStep,
        value: snap(s.mean, s.lsl, s.meanStep),
        format: (v) => withUnit(fixed(v, md), s.unit),
      },
      {
        name: 'sigma',
        label: lang === 'en' ? 'Standard deviation (σ)' : 'Desviación estándar (σ)',
        min: s.sigmaMin,
        max: s.sigmaMax,
        step: s.sigmaStep,
        value: snap(s.sigma, s.sigmaMin, s.sigmaStep),
        format: (v) => withUnit(fixed(v, sd), s.unit),
      },
    ]
  },
  view(s, values, lang, title, ids) {
    const mu = values.mean
    const sigma = values.sigma
    const parts = s.z.map((z) => mu + sigma * z)
    const process = model.capability({ lsl: s.lsl, usl: s.usl, mean: mu, sigma })
    const overall = model.capability({ lsl: s.lsl, usl: s.usl, mean: model.mean(parts), sigma: model.standardDeviation(parts) })
    const outside = parts.filter((x) => x < s.lsl || x > s.usl).length
    const tolerance = s.usl - s.lsl
    const md = stepDecimals(s.meanStep)
    const sd = stepDecimals(s.sigmaStep)
    const svg = chart(
      {
        type: 'histogram',
        title,
        values: parts,
        bins: 14,
        lsl: s.lsl,
        usl: s.usl,
        target: s.target,
        normal: { mean: mu, sd: sigma },
        xMin: s.lsl - tolerance / 4,
        xMax: s.usl + tolerance / 4,
        xLabel: s.xLabel || labelled(lang === 'en' ? 'Measurement' : 'Medición', s.unit),
      },
      lang,
      ids,
    )
    const two = (v: number) => fixed(v, 2)
    const ppm = ppmText(process.ppm, lang)
    const offCenter = process.cp - process.cpk >= 0.005
    const distance = withUnit(fixed(Math.abs(mu - (s.lsl + s.usl) / 2), md), s.unit)
    const m = withUnit(fixed(mu, md), s.unit)
    const sg = withUnit(fixed(sigma, sd), s.unit)
    const summary =
      lang === 'en'
        ? `Process mean ${m}, σ = ${sg}: Cp = ${two(process.cp)} and Cpk = ${two(process.cpk)}. The normal model expects ${ppm} parts per million out of specification.` +
          (offCenter ? ` Cpk is lower than Cp because the mean is ${distance} from the middle of the specification.` : '') +
          ` In the ${PARTS} simulated parts, Pp = ${two(overall.cp)} and Ppk = ${two(overall.cpk)}, and ${outside} ${outside === 1 ? 'part falls' : 'parts fall'} outside the limits.`
        : `Media del proceso ${m}, σ = ${sg}: Cp = ${two(process.cp)} y Cpk = ${two(process.cpk)}. El modelo normal espera ${ppm} partes por millón fuera de especificación.` +
          (offCenter ? ` Cpk es menor que Cp porque la media está a ${distance} del centro de la especificación.` : '') +
          ` En las ${PARTS} partes simuladas, Pp = ${two(overall.cp)} y Ppk = ${two(overall.cpk)}, y ${outside} ${outside === 1 ? 'parte queda' : 'partes quedan'} fuera de los límites.`
    return {
      svg,
      summary,
      stats: [
        { label: 'Cp', value: two(process.cp) },
        { label: 'Cpk', value: two(process.cpk) },
        { label: 'Pp', value: two(overall.cp) },
        { label: 'Ppk', value: two(overall.cpk) },
        { label: lang === 'en' ? 'Expected PPM' : 'PPM esperadas', value: ppm },
        { label: lang === 'en' ? `Out of spec (of ${PARTS})` : `Fuera de especificación (de ${PARTS})`, value: String(outside) },
      ],
    }
  },
})

// ---- normal-area --------------------------------------------------------------------------------

/** A probability as a percentage with two decimals, never 0% or 100% for an area that is not. */
function percentText(p: number): string {
  const pct = p * 100
  if (pct > 0 && pct < 0.005) return '<0.01%'
  if (pct < 100 && pct >= 99.995) return '>99.99%'
  return `${pct.toFixed(2)}%`
}

const normalArea = define({
  keys: ['mean', 'sd', 'lower', 'upper', 'min', 'max', 'unit', 'xLabel'],
  parse(read) {
    const mean = read.number('mean', 0)
    const sd = read.number('sd', 1, { positive: true })
    const min = read.number('min', mean - 4 * sd)
    const max = read.number('max', mean + 4 * sd)
    if (!(min < max)) throw new DemoError('"min" must be less than "max"')
    const range = max - min
    // σ runs from range/40 to range/4, rounded inward to the slider's steps.
    const sdMinFor = (step: number) => clean(Math.ceil(range / 40 / step - 1e-9) * step)
    const sdMaxFor = (step: number) => clean(Math.floor(range / 4 / step + 1e-9) * step)
    const baseSdStep = niceStep(range / 400)
    read.number('mean', 0, { min, max })
    read.number('sd', 1, { min: sdMinFor(baseSdStep), max: sdMaxFor(baseSdStep) })
    const lower = read.number('lower', Math.max(min, mean - sd), { min, max })
    const upper = read.number('upper', Math.min(max, mean + sd), { min, max })
    if (lower > upper) throw new DemoError('"lower" must not be more than "upper"')
    const sdStep = fitStep(baseSdStep, range / 4, sdMinFor, { sd })
    const step = fitStep(niceStep(range / 160), range, () => min, { mean, lower, upper })
    const sdMin = sdMinFor(sdStep)
    const sdMax = sdMaxFor(sdStep)
    return { mean, sd, min, max, lower, upper, step, sdStep, sdMin, sdMax, unit: read.text('unit'), xLabel: read.text('xLabel') }
  },
  sliders(s, lang) {
    const format = (v: number) => withUnit(fixed(v, stepDecimals(s.step)), s.unit)
    const formatSd = (v: number) => withUnit(fixed(v, stepDecimals(s.sdStep)), s.unit)
    const en = lang === 'en'
    return [
      { name: 'mean', label: en ? 'Mean (μ)' : 'Media (μ)', min: s.min, max: s.max, step: s.step, value: snap(s.mean, s.min, s.step), format },
      { name: 'sd', label: en ? 'Standard deviation (σ)' : 'Desviación estándar (σ)', min: s.sdMin, max: s.sdMax, step: s.sdStep, value: snap(s.sd, s.sdMin, s.sdStep), format: formatSd },
      { name: 'lower', label: en ? 'Lower bound (a)' : 'Límite inferior (a)', min: s.min, max: s.max, step: s.step, value: snap(s.lower, s.min, s.step), format, atMost: 'upper' },
      { name: 'upper', label: en ? 'Upper bound (b)' : 'Límite superior (b)', min: s.min, max: s.max, step: s.step, value: snap(s.upper, s.min, s.step), format, atLeast: 'lower' },
    ]
  },
  view(s, values, lang, title, ids) {
    const mu = values.mean
    const sd = values.sd
    const a = Math.min(values.lower, values.upper)
    const b = Math.max(values.lower, values.upper)
    const p = model.normalArea(mu, sd, a, b)
    const d = stepDecimals(s.step)
    const svg = chart({ type: 'curve', title, mean: mu, sd, from: a, to: b, xMin: s.min, xMax: s.max, xLabel: s.xLabel || labelled('X', s.unit) }, lang, ids)
    const f = (v: number) => fixed(v, d)
    const sdText = fixed(sd, stepDecimals(s.sdStep))
    const probability = p > 0 && p < 0.00005 ? `< 0.0001` : `= ${fixed(p, 4)}`
    const statement = `P(${f(a)} ≤ X ≤ ${f(b)}) ${probability} (${percentText(p)})`
    const za = fixed((a - mu) / sd, 2)
    const zb = fixed((b - mu) / sd, 2)
    const below = normalCdf(a, mu, sd)!
    const above = normalCdf(-b, -mu, sd)!
    const summary =
      lang === 'en'
        ? `For a normal distribution with mean ${withUnit(f(mu), s.unit)} and σ = ${withUnit(sdText, s.unit)}, ${statement}. In z-scores, the bounds are z = ${za} and z = ${zb}.`
        : `Para una distribución normal con media ${withUnit(f(mu), s.unit)} y σ = ${withUnit(sdText, s.unit)}, ${statement}. En valores z, los límites son z = ${za} y z = ${zb}.`
    return {
      svg,
      summary,
      stats: [
        { label: lang === 'en' ? 'Below a' : 'Debajo de a', value: percentText(below) },
        { label: lang === 'en' ? 'Between a and b' : 'Entre a y b', value: percentText(p) },
        { label: lang === 'en' ? 'Above b' : 'Arriba de b', value: percentText(above) },
      ],
    }
  },
})

// ---- sample-means -------------------------------------------------------------------------------

const SAMPLES = 400
const MAX_SAMPLE = 50

const sampleMeans = define({
  keys: ['mean', 'n', 'unit', 'xLabel', 'seed'],
  parse(read) {
    const mean = read.number('mean', 10, { positive: true })
    return {
      mean,
      n: read.number('n', 1, { integer: true, min: 1, max: MAX_SAMPLE }),
      unit: read.text('unit'),
      xLabel: read.text('xLabel'),
      draws: model.exponentialDraws(read.seed(3), mean, SAMPLES, MAX_SAMPLE),
    }
  },
  sliders: (s, lang) => [
    { name: 'n', label: lang === 'en' ? 'Sample size (n)' : 'Tamaño de muestra (n)', min: 1, max: MAX_SAMPLE, step: 1, value: s.n, format: (v) => `n = ${v}` },
  ],
  view(s, values, lang, title, ids) {
    const n = values.n
    const means = model.sampleMeans(s.draws, n)
    const se = s.mean / Math.sqrt(n)
    const d = decimalsFor(s.mean)
    const mu = fixed(s.mean, d)
    const svg = chart(
      {
        type: 'histogram',
        title,
        values: means,
        bins: 24,
        normal: { mean: s.mean, sd: se },
        markers: [{ value: s.mean, label: `μ = ${mu}` }],
        xMin: 0,
        xMax: 4 * s.mean,
        xLabel: s.xLabel || labelled(lang === 'en' ? 'Sample mean' : 'Media de la muestra', s.unit),
      },
      lang,
      ids,
    )
    const average = withUnit(fixed(model.mean(means), d + 1), s.unit)
    const spread = withUnit(fixed(model.standardDeviation(means), d + 1), s.unit)
    const error = withUnit(fixed(se, d + 1), s.unit)
    const skew = fixed(model.skewness(means), 2)
    const population = `μ = ${withUnit(mu, s.unit)} ${lang === 'en' ? 'and' : 'y'} σ = ${withUnit(mu, s.unit)}`
    const summary =
      lang === 'en'
        ? `${SAMPLES} samples of n = ${n} from a skewed population with ${population}. The sample means average ${average} and their standard deviation is ${spread}, close to the standard error σ/√n = ${mu}/√${n} = ${error}. Their skewness is ${skew} (the population's is 2).`
        : `${SAMPLES} muestras de n = ${n} de una población sesgada con ${population}. Las medias de las muestras promedian ${average} y su desviación estándar es ${spread}, cerca del error estándar σ/√n = ${mu}/√${n} = ${error}. Su asimetría es ${skew} (la de la población es 2).`
    return {
      svg,
      summary,
      stats: [
        { label: lang === 'en' ? 'Standard error σ/√n' : 'Error estándar σ/√n', value: error },
        { label: lang === 'en' ? 'SD of the means' : 'Desv. est. de las medias', value: spread },
        { label: lang === 'en' ? 'Skewness' : 'Asimetría', value: skew },
      ],
    }
  },
})

// ---- correlation --------------------------------------------------------------------------------

const POINTS = 50

const correlation = define({
  keys: ['r', 'xLabel', 'yLabel', 'xMean', 'xSd', 'yMean', 'ySd', 'seed'],
  parse: (read) => ({
    r: read.number('r', 0.5, { min: -0.95, max: 0.95, step: 0.05 }),
    xLabel: read.text('xLabel', 'X'),
    yLabel: read.text('yLabel', 'Y'),
    xMean: read.number('xMean', 0),
    xSd: read.number('xSd', 1, { positive: true }),
    yMean: read.number('yMean', 0),
    ySd: read.number('ySd', 1, { positive: true }),
    seed: read.seed(7),
  }),
  sliders: (s, lang) => [
    { name: 'r', label: lang === 'en' ? 'Correlation (r)' : 'Correlación (r)', min: -0.95, max: 0.95, step: 0.05, value: snap(s.r, -0.95, 0.05), format: (v) => `r = ${fixed(v, 2)}` },
  ],
  view(s, values, lang, title, ids) {
    const pairs = model.correlatedPairs(s.seed, POINTS, values.r)
    const x = pairs.x.map((v) => s.xMean + s.xSd * v)
    const y = pairs.y.map((v) => s.yMean + s.ySd * v)
    const r = model.pearson(x, y)
    const fit = model.leastSquares(x, y)
    const svg = chart({ type: 'scatter', title, x, y, fit: true, xLabel: s.xLabel, yLabel: s.yLabel }, lang, ids)
    const rText = fixed(r, 2)
    const r2 = fixed(r * r, 2)
    const share = `${Math.round(r * r * 100)}%`
    const flat = Math.abs(r) < 0.005
    const summary =
      lang === 'en'
        ? `r = ${rText}: ${flat ? 'Y does not tend to rise or fall with X.' : `as X increases, Y tends to ${r > 0 ? 'increase' : 'decrease'}.`} R² = ${r2}, so the least-squares line explains ${share} of the variation in Y.`
        : `r = ${rText}: ${flat ? 'Y no tiende a subir ni a bajar con X.' : `cuando X aumenta, Y tiende a ${r > 0 ? 'aumentar' : 'disminuir'}.`} R² = ${r2}, así que la recta de mínimos cuadrados explica el ${share} de la variación de Y.`
    const d = decimalsFor(s.ySd)
    const slope = fit.slope
    const line = `Y = ${fixed(fit.intercept, d)} ${slope < 0 ? MINUS : '+'} ${fixed(Math.abs(slope), decimalsFor(s.ySd / s.xSd))} X`
    return {
      svg,
      summary,
      stats: [
        { label: 'r', value: rText },
        { label: 'R²', value: r2 },
        { label: lang === 'en' ? 'Least-squares line' : 'Recta de mínimos cuadrados', value: line },
      ],
    }
  },
})

// ---- The demo types -------------------------------------------------------------------------------

const DEFINITIONS = {
  'control-shift': controlShift,
  'xbar-subgroup': xbarSubgroup,
  capability,
  'normal-area': normalArea,
  'sample-means': sampleMeans,
  correlation,
}

export type DemoType = keyof typeof DEFINITIONS
export const DEMO_TYPES = Object.keys(DEFINITIONS) as DemoType[]

/** Reads a demo's JSON (text, or an object already parsed). Throws DemoError naming what is wrong. */
export function parseDemo(json: string | unknown): Demo {
  let raw: unknown = json
  if (typeof json === 'string') {
    try {
      raw = JSON.parse(json)
    } catch (error) {
      throw new DemoError(`not valid JSON (${(error as Error).message})`)
    }
  }
  if (typeof raw !== 'object' || raw === null || Array.isArray(raw)) throw new DemoError('must be a JSON object')
  const spec = raw as Raw
  const type = spec.type
  if (typeof type !== 'string' || !Object.hasOwn(DEFINITIONS, type)) throw new DemoError(`"type" must be one of ${DEMO_TYPES.join(', ')}`)
  const definition = DEFINITIONS[type as DemoType] as Definition<unknown>
  const title = spec.title
  if (typeof title !== 'string' || !title.trim()) throw new DemoError('"title" is required')
  const allowed = ['type', 'title', ...definition.keys]
  for (const key of Object.keys(spec)) {
    if (!allowed.includes(key)) throw new DemoError(`unknown setting "${key}" for a ${type} demo; the settings are ${allowed.slice(1).join(', ')}`)
  }
  const settings = definition.parse(new Reader(spec))
  return {
    type: type as DemoType,
    title,
    spec,
    sliders: (lang) => definition.sliders(settings, lang),
    view: (values, lang, id) => definition.view(settings, values, lang, title, { chart: `${id}-chart`, summary: `${id}-summary` }),
  }
}

/** The inside of a demo's <dl> of numbers. */
export const statsHtml = (stats: readonly Stat[]) => stats.map((s) => `<div><dt>${esc(s.label)}</dt><dd>${esc(s.value)}</dd></div>`).join('')

/**
 * The HTML of a demo with its starting settings: the chart, the sliders (hidden until the script
 * starts them), the numbers and the summary. `id` must be unique on the page.
 */
export function renderDemo(json: string, lang: Lang, id: string): { html: string; title: string } {
  const demo = parseDemo(json)
  const sliders = demo.sliders(lang)
  const view = demo.view(Object.fromEntries(sliders.map((s) => [s.name, s.value])), lang, id)
  const controls = sliders
    .map((s) => {
      const input = `${id}-${s.name}`
      const shown = esc(s.format(s.value))
      return (
        `<div class="demo__control"><label for="${input}">${esc(s.label)}</label>` +
        `<input type="range" id="${input}" name="${s.name}" min="${attr(s.min)}" max="${attr(s.max)}" step="${attr(s.step)}" value="${attr(s.value)}" aria-valuetext="${shown}">` +
        `<output for="${input}" id="${input}-value" aria-live="off">${shown}</output></div>`
      )
    })
    .join('\n')
  const html = `<figure class="demo demo--${demo.type}" id="${id}" data-lang="${lang}" data-demo="${esc(JSON.stringify(demo.spec))}">
<figcaption class="demo__title">${esc(demo.title)}</figcaption>
<div class="demo__chart">${view.svg}</div>
<div class="demo__controls" role="group" aria-label="${esc(UI.settings[lang])}" hidden>
${controls}
<button type="button" class="demo__reset">${esc(UI.reset[lang])}</button>
</div>
<dl class="demo__stats">${statsHtml(view.stats)}</dl>
<p class="demo__summary" id="${id}-summary" aria-live="polite">${esc(view.summary)}</p>
</figure>
`
  return { html, title: demo.title }
}
