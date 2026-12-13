// @vitest-environment node
//
// The differential check for the charts' Rust (crates/statlab-report, R6): every chart of v1's
// src/charts/ is drawn in the TypeScript and in the Rust from the same seeded random inputs, and
// must give the same shapes, to the last bit, and the same SVG, in the app's colors and in those of
// files. Tooltips and labels that v1 builds with functions use the same fixed function on both
// sides (the arguments as `String` writes them, joined by spaces).
//
// One difference is written in the Rust's notes: text cut in the middle of a UTF-16 pair (an emoji
// clipped to fit) keeps a lone surrogate in JavaScript and becomes U+FFFD in Rust, whose strings
// cannot hold one; the TypeScript's output is compared after the same replacement.
import { describe, expect, it } from 'vitest'
import { createRandom, type Random } from '../data/random'
import { anyNumber, int, pick, typedText } from '../data/differentialInputs'
import { differences } from '../node/rustData'
import { runReport } from '../node/rustReport'
import { frame, niceTicks, type AxisSpec, type Decimal, type FrameOptions } from './axes'
import { barChartDrawing, type BarChartInput } from './barChart'
import { capabilityHistogram, capabilityPlot, lastSubgroupsPlot } from './capability'
import { controlChartPanels, type ControlPanel } from './controlChart'
import { distributionPlotDrawing, type PlottedCurve, type ShadedArea } from './distributionPlot'
import { dotplotDrawing } from './dotplot'
import { fishboneDrawing } from './fishbone'
import { boxplotDrawing, individualValueDrawing, intervalDrawing, type GroupFrameInput } from './groups'
import { histogramDrawing, horizontalBox, intervalPanel } from './histogram'
import { matrixDrawing } from './matrixPlot'
import { paretoDrawing } from './pareto'
import { pieChartDrawing } from './pieChart'
import { probabilityPlotDrawing } from './probabilityPlot'
import { scatterDrawing } from './scatter'
import { APP_PALETTE, CATEGORY_FILLS, PRINT_PALETTE, SERIES, drawingToSvg, stackDrawings, type ColorRole, type Drawing } from './shapes'
import { summaryPlotDrawing } from './summaryPlot'
import { timeSeriesDrawing } from './timeSeries'

const SEED = Number(process.env.SEED ?? 20261207)
const CASES = 400
/** A number within the doubles: an infinite one is not a result the engine gives, and JSON would make it null. */
const bounded = (x: number) => Math.min(Math.max(x, -1.7e308), 1.7e308)

/** The tooltip both sides use: the arguments as `String` writes them, joined by spaces. */
const tip = (...values: number[]) => values.map(String).join(' ')

const LONE_SURROGATE = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/g

/** Lone surrogates as U+FFFD, as Rust's strings hold them; everything else as it is (−0 and NaN too). */
function wellFormed<T>(value: T): T {
  if (typeof value === 'string') return value.replace(LONE_SURROGATE, '\uFFFD') as T
  if (Array.isArray(value)) return value.map(wellFormed) as T
  if (value !== null && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, wellFormed(item)])) as T
  return value
}

/** The input as the Rust gets it: through JSON, which writes −0 as 0. */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T

interface Output {
  drawing: unknown
  svg: string
  print: string
}

const SVG_NUMBER = /-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/g

/** Two SVGs the same but for numbers a hundredth apart: one rounded either side of a half. */
function svgDifference(typescript: string, rust: string): string | null {
  const words = (svg: string) => svg.split(SVG_NUMBER)
  const numbers = (svg: string) => (svg.match(SVG_NUMBER) ?? []).map(Number)
  if (words(typescript).join('|') !== words(rust).join('|')) return 'their text differs'
  const [a, b] = [numbers(typescript), numbers(rust)]
  const far = a.findIndex((x, i) => !(x === b[i] || Math.abs(x - b[i]) <= 0.0100001))
  return a.length !== b.length ? 'their numbers differ in count' : far >= 0 ? `${a[far]} ≠ ${b[far]}` : null
}

/**
 * The TypeScript's drawing must be the Rust's, shape by shape, and so must both SVGs. Charts drawn
 * with sin, cos or logarithms agree to 12 significant digits (`trig`), as R5's formulas do: V8's
 * Math functions part from fdlibm's, which the Rust uses, in the last bit; their SVGs may then round
 * a coordinate the other way at its hundredth.
 */
function same(label: string, typescript: Drawing | null, rust: unknown, trig = false) {
  if (typescript === null) {
    expect(rust, label).toBeNull()
    return
  }
  const output = rust as Output
  // Numbers compared as they are (NaN and ±∞ are the Rust's null); text after the surrogate rule.
  expect(differences(wellFormed(typescript), output.drawing, '', trig ? 12 : Infinity), label).toEqual([])
  for (const [svg, palette] of [[output.svg, APP_PALETTE], [output.print, PRINT_PALETTE]] as const) {
    const expected = wellFormed(drawingToSvg(typescript, palette))
    if (trig) expect(svgDifference(expected, svg), label).toBeNull()
    else expect(svg, label).toBe(expected)
  }
}

// ---- Inputs -----------------------------------------------------------------------------------

const NAMES = [
  '',
  'A',
  'Diameter',
  'Diámetro (mm)',
  'Line 2',
  'Ab😀',
  'Turno ñ',
  'Temperatura del horno de recocido',
  'x',
  'Very long name of a variable that will never fit in the room it has at all',
  'ß',
  `<&"'>`,
  '😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀',
  'Shift 1',
  'UCL=10.52',
]
const text = (random: Random) => (random.next() < 0.85 ? pick(random, NAMES) : typedText(random))
const decimal = (random: Random): Decimal => pick(random, ['.', ','] as const)
const maybe = <T>(random: Random, make: () => T, p = 0.5): T | undefined => (random.next() < p ? make() : undefined)
const orNull = <T>(random: Random, make: () => T, p = 0.5): T | null => (random.next() < p ? make() : null)
const finite = (value: number) => (Number.isFinite(value) ? value : 0)
const sorted = (values: number[]) => [...values].sort((a, b) => a - b)

interface Scale {
  center: number
  spread: number
}

/** Where a sample's values sit: everyday scales, whole numbers, and now and then far out. */
function scale(random: Random): Scale {
  const kind = random.next()
  if (kind < 0.6) return { center: (random.next() - 0.5) * 10 ** int(random, -3, 6), spread: 10 ** int(random, -4, 5) }
  if (kind < 0.9) return { center: int(random, -100, 100), spread: int(random, 1, 50) }
  const far = () => finite(anyNumber(random))
  return { center: far(), spread: Math.abs(far()) || 1 }
}

/** A value of the sample, rounded now and then so ties happen. */
function value(random: Random, s: Scale): number {
  const x = finite(s.center + s.spread * (random.next() - 0.5) * 4)
  return random.next() < 0.3 ? finite(Math.round(x * 4) / 4) : x
}

const values = (random: Random, s: Scale, n: number) => Array.from({ length: n }, () => value(random, s))
const gappy = (random: Random, s: Scale, n: number, p = 0.1) => Array.from({ length: n }, () => (random.next() < p ? null : value(random, s)))

// ---- Tests ------------------------------------------------------------------------------------

describe("the charts' Rust", { timeout: 120_000 }, () => {
  it(`agrees on ${CASES} seeded random tick scales and frames`, () => {
    const random = createRandom(SEED)
    for (let k = 0; k < CASES; k++) {
      const s = scale(random)
      const [lo, hi] = random.next() < 0.1 ? [value(random, s), value(random, s)].map((v, i, all) => (i ? all[0] : v)) : sorted([value(random, s), value(random, s)])
      const count = pick(random, [3, 4, 5, 6, 8, 10, 2.5])
      const integer = random.next() < 0.3
      expect(differences(niceTicks(lo, hi, count, integer), runReport('chart.niceTicks', { lo, hi, count, integer })), `ticks ${k}`).toEqual([])

      const axis = (): AxisSpec => {
        const kind = random.next()
        if (kind < 0.5) return { kind: 'linear', lo, hi, ...(random.next() < 0.7 ? { pad: pick(random, [0, 0.02, 0.06, 0.1]) } : {}), zero: random.next() < 0.3, integer }
        if (kind < 0.75) return { kind: 'band', labels: Array.from({ length: int(random, 0, 20) }, () => text(random)) }
        return { kind: 'custom', lo, hi, ticks: Array.from({ length: int(random, 0, 8) }, () => ({ at: value(random, s), label: text(random) })) }
      }
      const options: FrameOptions = json({
        width: pick(random, [400, 560, 640, 680]),
        height: pick(random, [92, 260, 340, 400]),
        fontSize: pick(random, [12, 13]),
        title: maybe(random, () => text(random)),
        subtitle: maybe(random, () => text(random)),
        x: axis(),
        y: axis(),
        xTitle: maybe(random, () => text(random)),
        yTitle: maybe(random, () => text(random)),
        decimal: decimal(random),
        grid: maybe(random, () => random.next() < 0.5),
        rightRoom: maybe(random, () => int(random, 0, 120)),
        leftRoom: maybe(random, () => int(random, 0, 120)),
        topRoom: maybe(random, () => int(random, 0, 30)),
        bottomRoom: maybe(random, () => int(random, 0, 130)),
      })
      const probes = [lo, hi, 0, 1, value(random, s)]
      const f = frame(options)
      const typescript = { shapes: f.shapes, xBand: f.xBand, left: f.left, right: f.right, top: f.top, bottom: f.bottom, xs: probes.map(f.x), ys: probes.map(f.y) }
      expect(differences(wellFormed(typescript), runReport('chart.frame', { ...options, probes })), `frame ${k}`).toEqual([])
    }
  })

  it(`agrees on ${CASES} seeded random histograms, boxes and interval panels`, () => {
    const random = createRandom(SEED + 1)
    for (let k = 0; k < CASES; k++) {
      const s = scale(random)
      const bins = int(random, 1, 30)
      const start = value(random, s)
      const width = s.spread * pick(random, [0.1, 0.25, 0.5, 1, 2])
      const edges = Array.from({ length: bins + 1 }, (_, i) => finite(start + i * width))
      const counts = Array.from({ length: bins }, () => (random.next() < 0.2 ? 0 : int(random, 1, 60)))
      const input = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        xTitle: maybe(random, () => text(random)),
        yTitle: text(random),
        label: text(random),
        bins: { edges, counts },
        fit: orNull(random, () => ({ mean: value(random, s), stdev: pick(random, [s.spread, s.spread / 3, 0, -1]), n: counts.reduce((a, b) => a + b, 0) })),
        decimal: decimal(random),
        width: maybe(random, () => pick(random, [400, 560, 640])),
        height: maybe(random, () => pick(random, [240, 340])),
      })
      same(`histogram ${k}`, histogramDrawing({ ...input, fit: input.fit ?? null, tip }), runReport('chart.histogram', input))

      const five = sorted(values(random, s, 5))
      const box = json({
        offset: int(random, 0, 100),
        scale: pick(random, [0.5, 1, 3.7, -2]),
        y: int(random, 0, 300),
        half: pick(random, [6, 9.5, 12]),
        low: five[0],
        q1: five[1],
        median: five[2],
        q3: five[3],
        high: five[4],
        mean: orNull(random, () => value(random, s)),
        outliers: values(random, s, int(random, 0, 6)),
      })
      const x = (v: number) => box.offset + box.scale * v
      expect(differences(horizontalBox(x, box.y, box.half, box, (v) => tip(v)), runReport('chart.horizontalBox', box)), `box ${k}`).toEqual([])

      const panel = json({
        title: text(random),
        width: pick(random, [400, 560]),
        decimal: decimal(random),
        intervals: Array.from({ length: int(random, 1, 4) }, () => {
          const [low, center, high] = sorted(values(random, s, 3))
          return { label: text(random), low, center, high, tip: text(random) }
        }),
      })
      same(`interval panel ${k}`, intervalPanel(panel), runReport('chart.intervalPanel', panel))
    }
  })

  it(`agrees on ${CASES} seeded random boxplots, individual value plots and interval plots`, () => {
    const random = createRandom(SEED + 2)
    for (let k = 0; k < CASES; k++) {
      const s = scale(random)
      const groups = int(random, 1, 25)
      const group = (): GroupFrameInput => {
        const [lo, hi] = sorted([value(random, s), value(random, s)])
        return {
          title: text(random),
          subtitle: maybe(random, () => text(random)),
          xTitle: maybe(random, () => text(random)),
          yTitle: maybe(random, () => text(random)),
          label: text(random),
          labels: Array.from({ length: groups }, () => text(random)),
          lo,
          hi,
          decimal: decimal(random),
        }
      }
      const boxplot = json({
        ...group(),
        boxes: Array.from({ length: groups }, () =>
          orNull(
            random,
            () => {
              const five = sorted(values(random, s, 5))
              return {
                low: five[0],
                q1: five[1],
                median: five[2],
                q3: five[3],
                high: five[4],
                mean: orNull(random, () => value(random, s), 0.8),
                outliers: values(random, s, int(random, 0, 5)),
                tip: text(random),
                meanTip: text(random),
              }
            },
            0.85,
          ),
        ),
      })
      const boxes = boxplot.boxes.map((b) => b && { ...b, outlierTip: (v: number) => tip(v) })
      same(`boxplot ${k}`, boxplotDrawing({ ...boxplot, boxes }), runReport('chart.boxplot', boxplot))

      const points = json({
        ...group(),
        groups: Array.from({ length: groups }, () => ({
          values: sorted(values(random, s, int(random, 0, 40))),
          mean: orNull(random, () => value(random, s), 0.8),
          meanTip: text(random),
        })),
      })
      same(`individual values ${k}`, individualValueDrawing({ ...points, groups: points.groups.map((g) => ({ ...g, tip: (v: number) => tip(v) })) }), runReport('chart.individualValue', points))

      const intervals = json({
        ...group(),
        marks: Array.from({ length: groups }, () =>
          orNull(
            random,
            () => {
              const [lower, mean, upper] = sorted(values(random, s, 3))
              return {
                mean,
                lower: random.next() < 0.85 ? lower : null,
                upper: random.next() < 0.85 ? upper : null,
                values: maybe(random, () => sorted(values(random, s, int(random, 0, 30)))),
                tip: text(random),
                valueTip: random.next() < 0.5,
              }
            },
            0.9,
          ),
        ),
      })
      const marks = intervals.marks.map((m) => m && { ...m, valueTip: m.valueTip ? (v: number) => tip(v) : undefined })
      same(`interval plot ${k}`, intervalDrawing({ ...intervals, marks }), runReport('chart.interval', intervals))
    }
  })

  it(`agrees on ${CASES} seeded random dotplots and summary plots`, () => {
    const random = createRandom(SEED + 3)
    for (let k = 0; k < CASES; k++) {
      const s = scale(random)
      const width = s.spread * pick(random, [0.05, 0.1, 0.5, 1])
      const input = json({
        title: text(random),
        xTitle: text(random),
        label: text(random),
        width,
        decimal: decimal(random),
        rows: Array.from({ length: int(random, 1, 7) }, () => {
          const stacks = int(random, 1, 40)
          const start = value(random, s)
          return {
            name: text(random),
            centers: Array.from({ length: stacks }, (_, i) => finite(start + i * width * int(random, 1, 3))),
            counts: Array.from({ length: stacks }, () => int(random, 1, pick(random, [3, 10, 60, 600]))),
          }
        }),
      })
      const typescript = dotplotDrawing({ ...input, rows: input.rows.map((row) => ({ ...row, tip })) })
      const rust = runReport('chart.dotplot', input) as Output & { perDot: number }
      same(`dotplot ${k}`, typescript.drawing, rust)
      // NaN, as in the drawings, is the Rust's null.
      expect(rust.perDot, `dotplot ${k}`).toBe(Number.isFinite(typescript.perDot) ? typescript.perDot : null)

      const five = sorted(values(random, s, 6))
      const stats = json({
        min: five[0],
        q1: five[1],
        median: five[2],
        q3: five[4],
        max: five[5],
        mean: five[3],
        ...(random.next() < 0.1 ? { [pick(random, ['min', 'q1', 'median', 'q3', 'max', 'mean'])]: null } : {}),
      })
      const options = json({ name: text(random), label: text(random), decimal: decimal(random) })
      same(`summary plot ${k}`, summaryPlotDrawing(stats, options), runReport('chart.summaryPlot', { ...stats, ...options }))
    }
  })

  it(`agrees on ${CASES} seeded random time series plots`, () => {
    const random = createRandom(SEED + 4)
    for (let k = 0; k < CASES; k++) {
      const s = scale(random)
      const length = pick(random, [0, 1, 2, 5, 30, 149, 150, 151, 260])
      const input = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        xTitle: text(random),
        yTitle: maybe(random, () => text(random)),
        label: text(random),
        decimal: decimal(random),
        stamps: orNull(random, () => Array.from({ length }, () => (random.next() < 0.1 ? '' : text(random)))),
        series: Array.from({ length: int(random, 1, 6) }, () => ({ name: text(random), values: gappy(random, s, length - int(random, 0, 2), pick(random, [0, 0.1, 0.5, 0.9])) })),
      })
      same(`time series ${k}`, timeSeriesDrawing({ ...input, series: input.series.map((line) => ({ ...line, tip })) }), runReport('chart.timeSeries', input))
    }
  })

  it(`agrees on ${CASES} seeded random scatterplots, bubble plots and matrix plots`, () => {
    const random = createRandom(SEED + 5)
    for (let k = 0; k < CASES; k++) {
      const [sx, sy] = [scale(random), scale(random)]
      const bubble = random.next() < 0.3
      const count = int(random, 1, 7)
      const input = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        xTitle: text(random),
        yTitle: text(random),
        label: text(random),
        decimal: decimal(random),
        bubbles: bubble ? text(random) : undefined,
        series: Array.from({ length: count }, (_, i) => {
          const n = int(random, i === 0 ? 1 : 0, 50)
          return {
            name: count === 1 && random.next() < 0.6 ? null : text(random),
            x: values(random, sx, n),
            y: values(random, sy, n),
            sizes: bubble ? Array.from({ length: n }, () => pick(random, [0, 1, 2.5, 10, 1e6, random.next() * 100])) : undefined,
            labels: bubble ? maybe(random, () => Array.from({ length: n }, () => (random.next() < 0.3 ? null : text(random)))) : undefined,
            line: orNull(random, () => ({ intercept: value(random, sy), slope: pick(random, [0, 1, -2.5, bounded(sy.spread / sx.spread)]), tip: text(random) }), 0.4),
            connect: random.next() < 0.2,
          }
        }),
      })
      const typescript = scatterDrawing({
        ...input,
        series: input.series.map((series) => ({ ...series, tip: (i: number) => tip(i) })),
        bubbles: input.bubbles === undefined ? undefined : { name: input.bubbles, format: (v: number) => tip(v) },
      })
      same(`scatter ${k}`, typescript, runReport('chart.scatter', input))

      const variables = int(random, 2, 6)
      const rows = int(random, 1, 40)
      const grouped = random.next() < 0.5
      const groupCount = int(random, 1, 9)
      const matrix = json({
        title: text(random),
        label: text(random),
        names: Array.from({ length: variables }, () => text(random)),
        values: Array.from({ length: variables }, () => gappy(random, scale(random), rows)),
        groups: grouped ? Array.from({ length: rows }, () => int(random, 0, groupCount - 1)) : null,
        groupNames: grouped ? Array.from({ length: groupCount }, () => text(random)) : [],
        layout: pick(random, ['full', 'lower'] as const),
        lines: orNull(random, () =>
          Array.from({ length: variables }, () =>
            Array.from({ length: variables }, () =>
              orNull(random, () => Array.from({ length: grouped ? groupCount : 1 }, () => orNull(random, () => ({ intercept: value(random, sy), slope: random.next() * 4 - 2 }), 0.8))),
            ),
          ),
        ),
        decimal: decimal(random),
      })
      same(`matrix ${k}`, matrixDrawing({ ...matrix, tip: (i, j, row) => tip(i, j, row) }), runReport('chart.matrix', matrix))
    }
  })

  it(`agrees on ${CASES} seeded random bar charts, pie charts and Pareto charts`, () => {
    const random = createRandom(SEED + 6)
    for (let k = 0; k < CASES; k++) {
      const s = random.next() < 0.7 ? { center: int(random, 0, 50), spread: int(random, 1, 30) } : scale(random)
      const categories = Array.from({ length: int(random, 1, 16) }, () => text(random))
      const series = orNull(random, () => Array.from({ length: int(random, 1, 7) }, (_, i) => ({ name: text(random), color: CATEGORY_FILLS[i] })))
      const k1 = series?.length ?? 1
      const input: BarChartInput = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        label: text(random),
        xTitle: maybe(random, () => text(random)),
        yTitle: text(random),
        categories,
        series,
        legendTitle: maybe(random, () => text(random)),
        stacked: random.next() < 0.4,
        values: categories.map(() => Array.from({ length: k1 }, () => (random.next() < 0.1 ? null : random.next() < 0.1 ? 0 : value(random, s)))),
        tips: categories.map(() => Array.from({ length: k1 }, () => text(random))),
        texts: orNull(random, () => categories.map(() => Array.from({ length: k1 }, () => (random.next() < 0.2 ? null : pick(random, ['', '12', '43.5%', '1,234.5', text(random)]))))),
        integer: random.next() < 0.5,
        decimal: decimal(random),
      })
      same(`bar chart ${k}`, barChartDrawing(input), runReport('chart.barChart', input))

      const pie = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        label: text(random),
        slices: Array.from({ length: int(random, 1, 12) }, (_, i) => ({
          name: text(random),
          value: pick(random, [0, -1, 1, 2, 5, 0.001, 100, random.next() * 50, 1e6, 3e307, 1.7e308]),
          color: (CATEGORY_FILLS[i] ?? 'muted') as ColorRole,
          text: pick(random, ['43.5%', '1%', '0,2%', text(random)]),
          tip: text(random),
        })),
      })
      same(`pie chart ${k}`, pieChartDrawing(pie), runReport('chart.pieChart', pie), true)

      const counts = sorted(Array.from({ length: int(random, 1, 20) }, () => (random.next() < 0.8 ? int(random, 0, 200) : random.next() * 50))).reverse()
      const total = random.next() < 0.1 ? 0 : counts.reduce((a, b) => a + b, 0)
      let running = 0
      const pareto = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        label: text(random),
        yTitle: text(random),
        percentTitle: text(random),
        total,
        decimal: decimal(random),
        bars: counts.map((count, i) => {
          running += count
          return { label: text(random), count, cumulative: total > 0 ? (100 * running) / total : null, other: i === counts.length - 1 && random.next() < 0.5, tip: text(random), cumulativeTip: text(random) }
        }),
      })
      same(`Pareto ${k}`, paretoDrawing(pareto), runReport('chart.pareto', pareto))
    }
  })

  it('draws a pie of counts so large that 2π times one overflows, where it drew for ever', () => {
    for (const values of [[1e308, 5, 7], [3e307, 3e307], [1.7e308, 1.7e308, 1]]) {
      const pie = json({
        title: 'Defects',
        label: 'Defects',
        slices: values.map((value, i) => ({ name: `s${i}`, value, color: CATEGORY_FILLS[i] as ColorRole, text: '1%', tip: '' })),
      })
      const drawing = pieChartDrawing(pie)
      const slices = drawing.shapes.filter((shape) => shape.part === 'slice')
      expect(slices.length).toBe(values.length)
      for (const slice of slices) if (slice.kind === 'polygon') expect(slice.points.flat().every(Number.isFinite)).toBe(true)
      same(`huge pie ${values}`, drawing, runReport('chart.pieChart', pie), true)
    }
  })

  it(`agrees on ${CASES} seeded random control charts and fishbones`, () => {
    const random = createRandom(SEED + 7)
    for (let k = 0; k < CASES; k++) {
      const s = scale(random)
      const n = pick(random, [0, 1, 2, 10, 25, 60, 200])
      const stageStarts = n > 0 ? [0, ...sorted([...new Set(Array.from({ length: int(random, 0, 3) }, () => int(random, 1, Math.max(1, n - 1))))])] : []
      const stages = random.next() < 0.4 ? stageStarts.map((start) => ({ start, name: text(random) })) : []
      const limits = (): (number | null)[] => {
        let current = value(random, s)
        return Array.from({ length: n }, (_, i) => {
          if (stageStarts.includes(i) || random.next() < 0.1) current = value(random, s)
          return random.next() < 0.05 ? null : current
        })
      }
      const panel = (): Omit<ControlPanel, 'tip'> => ({
        yTitle: text(random),
        values: gappy(random, s, n, 0.05),
        center: limits(),
        ucl: limits(),
        lcl: limits(),
        failures: Array.from({ length: n }, () => (random.next() < 0.1 ? sorted(Array.from({ length: int(random, 1, 3) }, () => int(random, 1, 8))) : [])),
        labels: { ucl: orNull(random, () => text(random), 0.8), center: orNull(random, () => text(random), 0.8), lcl: orNull(random, () => text(random), 0.8) },
        observations: maybe(random, () => Array.from({ length: n }, () => gappy(random, s, int(random, 0, 5))), 0.2),
        levels: maybe(random, () => values(random, s, int(random, 0, 8)), 0.15),
      })
      const input = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        label: text(random),
        xTitle: text(random),
        panels: Array.from({ length: int(random, 1, 2) }, panel),
        stages,
        xLabels: orNull(random, () => Array.from({ length: n }, () => (random.next() < 0.1 ? '' : text(random))), 0.3),
        decimal: decimal(random),
      })
      const typescript = controlChartPanels({ ...input, panels: input.panels.map((p) => ({ ...p, tip })) })
      const rust = runReport('chart.controlChart', input) as Output[]
      expect(rust.length, `control chart ${k}`).toBe(typescript.length)
      typescript.forEach((drawing, i) => same(`control chart ${k} panel ${i}`, drawing, rust[i]))
      const stacked = stackDrawings(typescript, input.label)
      // Panels with NaN or ∞ come back from JSON with null, which the Rust does not read as a
      // number; the app stacks the panels it has just drawn and never sends a drawing back.
      if (!JSON.stringify(rust.map((r) => r.drawing)).includes('null'))
        expect(differences(wellFormed(stacked), (runReport('chart.stack', { drawings: rust.map((r) => r.drawing), label: input.label }) as Output).drawing), `stack ${k}`).toEqual([])

      const fishbone = json({
        title: text(random),
        label: text(random),
        effect: random.next() < 0.2 ? '' : pick(random, [text(random), 'Too many scratches on the painted door panels of line 2 during the night shift']),
        placeholder: text(random),
        branches: Array.from({ length: int(random, 0, 8) }, () => ({ label: text(random), causes: Array.from({ length: pick(random, [0, 1, 3, 12, 13, 20]) }, () => text(random)) })),
      })
      same(`fishbone ${k}`, fishboneDrawing({ ...fishbone, more: (count) => `+${count} more` }), runReport('chart.fishbone', fishbone))
    }
  })

  it(`agrees on ${CASES} seeded random capability graphs`, () => {
    const random = createRandom(SEED + 8)
    for (let k = 0; k < CASES; k++) {
      const s = scale(random)
      const bins = int(random, 0, 25)
      const start = value(random, s)
      const width = s.spread * pick(random, [0.2, 0.5, 1])
      const edges = bins ? Array.from({ length: bins + 1 }, (_, i) => finite(start + i * width)) : []
      const counts = Array.from({ length: bins }, () => (random.next() < 0.2 ? 0 : int(random, 1, 40)))
      const spec = () => ({ lsl: orNull(random, () => value(random, s), 0.8), usl: orNull(random, () => value(random, s), 0.8), target: orNull(random, () => value(random, s), 0.4) })
      const sigma = () => orNull(random, () => pick(random, [s.spread, s.spread / 2, 0, -1]), 0.85)
      const histogram = json({
        ...spec(),
        title: text(random),
        xTitle: maybe(random, () => text(random)),
        yTitle: text(random),
        label: text(random),
        bins: { edges, counts },
        n: counts.reduce((a, b) => a + b, 0),
        mean: orNull(random, () => value(random, s), 0.9),
        within: sigma(),
        overall: sigma(),
        names: { lsl: text(random), usl: text(random), target: text(random), within: text(random), overall: text(random) },
        decimal: decimal(random),
        width: maybe(random, () => pick(random, [400, 560])),
        height: maybe(random, () => pick(random, [240, 360])),
      })
      same(`capability histogram ${k}`, capabilityHistogram({ ...histogram, tip }), runReport('chart.capabilityHistogram', histogram))

      const plot = json({
        ...spec(),
        title: text(random),
        label: text(random),
        mean: orNull(random, () => value(random, s), 0.9),
        within: sigma(),
        overall: sigma(),
        half: pick(random, [3, 2.5, 4]),
        names: { within: text(random), overall: text(random), specs: text(random) },
        tip: { within: text(random), overall: text(random), specs: text(random) },
        decimal: decimal(random),
        width: maybe(random, () => pick(random, [400, 560])),
      })
      same(`capability plot ${k}`, capabilityPlot(plot), runReport('chart.capabilityPlot', plot))

      const groups = int(random, 0, 25)
      const last = json({
        title: text(random),
        xTitle: text(random),
        yTitle: text(random),
        label: text(random),
        first: int(random, 1, 80),
        subgroups: Array.from({ length: groups }, () => values(random, s, random.next() < 0.1 ? 0 : int(random, 1, 5))),
        individuals: random.next() < 0.4,
        center: orNull(random, () => value(random, s)),
        xLabels: maybe(random, () => orNull(random, () => Array.from({ length: int(random, 0, 120) }, () => (random.next() < 0.1 ? '' : text(random))))),
        decimal: decimal(random),
        width: maybe(random, () => pick(random, [400, 560])),
        height: maybe(random, () => pick(random, [200, 260])),
        leftRoom: maybe(random, () => int(random, 30, 90)),
      })
      same(`last subgroups ${k}`, lastSubgroupsPlot({ ...last, tip }), runReport('chart.lastSubgroups', last))
    }
  })

  it(`agrees on ${CASES} seeded random probability plots`, () => {
    const random = createRandom(SEED + 9)
    for (let k = 0; k < CASES; k++) {
      const logX = random.next() < 0.4
      const s = logX ? { center: 10 ** int(random, -3, 6), spread: 0 } : scale(random)
      const n = int(random, 1, 60)
      const data = sorted(
        Array.from({ length: n }, () => (logX ? (random.next() < 0.03 ? pick(random, [0, -1]) : bounded(s.center * 10 ** ((random.next() - 0.5) * pick(random, [0.5, 2, 8, 14])))) : value(random, s))),
      )
      const percent = data.map((_, i) => (100 * (i + 1 - 0.3)) / (n + 0.4))
      const linePercents = [0.1, 1, 5, 10, 30, 50, 70, 90, 95, 99, 99.9]
      const fitAt = (p: number) => bounded(logX ? s.center * 10 ** ((p - 50) / 30) : s.center + (s.spread * (p - 50)) / 25)
      const input = json({
        title: text(random),
        subtitle: text(random),
        xTitle: text(random),
        yTitle: text(random),
        label: text(random),
        sorted: data,
        percent,
        scale: maybe(random, () => pick(random, ['normal', 'weibull'] as const)),
        logX,
        mean: maybe(random, () => orNull(random, () => value(random, s), 0.8)),
        stdev: maybe(random, () => orNull(random, () => pick(random, [s.spread, 0, -1]), 0.8)),
        line: orNull(random, () => ({
          percent: linePercents,
          fit: linePercents.map(fitAt),
          lower: linePercents.map((p) => (random.next() < 0.1 ? null : bounded(fitAt(p) * 0.9))),
          upper: linePercents.map((p) => (random.next() < 0.1 ? null : bounded(fitAt(p) * 1.1))),
        })),
        band: random.next() < 0.5,
        decimal: decimal(random),
        width: maybe(random, () => pick(random, [400, 560])),
        height: maybe(random, () => pick(random, [300, 400])),
      })
      same(`probability plot ${k}`, probabilityPlotDrawing({ ...input, tip }), runReport('chart.probabilityPlot', input), true)
    }
  })

  it(`agrees on ${CASES} seeded random distribution plots`, () => {
    const random = createRandom(SEED + 10)
    for (let k = 0; k < CASES; k++) {
      const discrete = random.next() < 0.4
      const curve = (): Omit<PlottedCurve, 'tip'> => {
        if (discrete || random.next() < 0.2) {
          const start = int(random, 0, 20)
          const count = pick(random, [1, 2, 10, 40, 300])
          return {
            name: text(random),
            discrete: true,
            x: Array.from({ length: count }, (_, i) => start + i),
            y: Array.from({ length: count }, () => (random.next() < 0.05 ? null : random.next() < 0.1 ? 0 : random.next() * 0.3)),
          }
        }
        const [lo, width] = [int(random, -10, 5), pick(random, [1, 5, 20])]
        const points = pick(random, [50, 201])
        return {
          name: text(random),
          discrete: false,
          x: Array.from({ length: points }, (_, i) => lo + (width * i) / (points - 1)),
          y: Array.from({ length: points }, (_, i) => (random.next() < 0.02 ? null : i === 0 && random.next() < 0.3 ? pick(random, [50, 1e9]) : random.next() * 0.5)),
        }
      }
      const curves = Array.from({ length: int(random, 1, 4) }, curve)
      const area = pick(random, ['right', 'left', 'both', 'middle'] as const satisfies readonly ShadedArea[])
      const two = area === 'both' || area === 'middle'
      const [a, b] = sorted([curves[0].x[0] + random.next() * 10, curves[0].x[0] + random.next() * 12])
      const input = json({
        title: text(random),
        subtitle: maybe(random, () => text(random)),
        label: text(random),
        xTitle: text(random),
        yTitle: text(random),
        curves,
        shade: maybe(random, () => ({
          area,
          cuts: two ? [a, b] : [a],
          pieces: Array.from({ length: int(random, 0, area === 'both' ? 2 : 1) }, () => pick(random, ['0.0500', '0,9500', text(random)])),
          cutLabels: Array.from({ length: int(random, 0, two ? 2 : 1) }, () => text(random)),
        })),
        decimal: decimal(random),
        width: maybe(random, () => pick(random, [400, 560])),
        height: maybe(random, () => pick(random, [300, 380])),
      })
      const typescript = distributionPlotDrawing({ ...input, curves: input.curves.map((c) => ({ ...c, tip })) })
      same(`distribution plot ${k}`, typescript, runReport('chart.distributionPlot', input))
    }
  })

  it('writes a drawing as SVG as v1 does, in both palettes', () => {
    const random = createRandom(SEED + 11)
    for (let k = 0; k < 50; k++) {
      const s = scale(random)
      const drawing = pieChartDrawing({ title: text(random), label: text(random), slices: [{ name: text(random), value: value(random, s), color: 'point', text: '1', tip: text(random) }] })
      for (const palette of ['app', 'print'] as const) {
        const typescript = drawingToSvg(json(drawing), palette === 'app' ? APP_PALETTE : PRINT_PALETTE)
        expect(runReport('chart.svg', { drawing: json(drawing), palette }), `svg ${k}`).toBe(wellFormed(typescript))
      }
    }
  })
})

// SERIES is used by the charts; kept imported so a change to it shows here.
void SERIES
