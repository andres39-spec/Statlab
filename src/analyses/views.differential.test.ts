// @vitest-environment node
//
// The differential check for the result views' Rust (crates/statlab-report/src/views/, R6): every
// result v1 can show is turned into its view (tables, graphs, reading and glossary) by the
// TypeScript of src/analyses/*View.ts and by the Rust's `view.result`, in both languages and every
// regional setting, and the two must agree to the last bit: every word, every number, every
// drawing and both SVGs of each (in the app's colors and in those of files).
//
// The results come from the Rust engine, as the app makes them: the Help › Examples projects, which
// use every command, and seeded random variations of their steps, whose worksheets take values from
// the reference datasets (src/analyses/references/), random samples and odd column names, and
// whose settings take other values their shapes allow.
//
// Where they may differ, and why:
// - Text that holds a lone UTF-16 surrogate keeps it in JavaScript and becomes U+FFFD in Rust,
//   whose strings cannot hold one; the TypeScript's view is compared after the same replacement.
// - Pictures drawn with sin, cos or logarithms (the pie chart and the probability plot, so the
//   views of the normality test, the probability plot, the capability summary and the pie chart)
//   agree to 12 significant digits, as src/charts/charts.differential.test.ts holds those charts:
//   V8's Math functions part from fdlibm's, which the Rust uses, in the last bit, and their SVGs may
//   then round a coordinate the other way at its hundredth. Their tables and words are exact.
import { describe, expect, it } from 'vitest'
import { anyNumber, int, pick, REGIONALS, typedText } from '../data/differentialInputs'
import { createRandom, type Random } from '../data/random'
import type { Regional } from '../data/regional'
import type { Column, Worksheet } from '../data/worksheet'
import { APP_PALETTE, drawingToSvg, PRINT_PALETTE, type Drawing } from '../charts/shapes'
import { columnNames, exampleRegional, exampleWorksheet } from '../examples/build'
import { EXAMPLES } from '../examples/examples'
import type { Lang } from '../i18n/i18n'
import { RESULTS, SEED } from '../node/differentialProjects'
import { differences } from '../node/rustData'
import { runRust } from '../node/rustEngine'
import { runReport } from '../node/rustReport'
import { checkStep } from '../recipes/recipe'
import { analysisRun, COMMANDS } from './commands'
import type { Json } from './shape'
import { finishedStatus, type AnalysisId, type AnalysisResult } from './types'
import { resultView, type ResultView } from './view'
import capability from './references/capability.json'
import categoryGraphs from './references/category-graphs.json'
import controlCharts from './references/control-charts.json'
import graphStatistics from './references/graph-statistics.json'
import normality from './references/normality.json'
import probabilityPlot from './references/probability-plot.json'
import qualityTools from './references/quality-tools.json'

const LANGS: Lang[] = ['en', 'es']
const CASES = 400

/** The kinds whose pictures are drawn with sin, cos or logarithms. */
const TRIG = new Set<AnalysisResult['kind']>(['normality', 'probability-plot', 'capability', 'pie-chart'])

const LONE_SURROGATE = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/g

/** Lone surrogates as U+FFFD, as Rust's strings hold them; everything else as it is (−0, NaN and undefined too). */
function wellFormed<T>(value: T): T {
  if (typeof value === 'string') return value.replace(LONE_SURROGATE, '�') as T
  if (Array.isArray(value)) return value.map(wellFormed) as T
  if (value !== null && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, wellFormed(item)])) as T
  return value
}

/** A value as a project file keeps it, and as the Rust gets it: through JSON. */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T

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

interface Pictures {
  svg: string
  print: string
}

interface RustView {
  view: Record<string, unknown> & { graphs: (Record<string, unknown> & { drawing: unknown; parts: unknown[] })[] }
  svgs: (Pictures & { parts: Pictures[] })[]
}

/** Where the TypeScript's view of a result and the Rust's part, in one language and region. */
function viewDifferences(result: AnalysisResult, regional: Regional, lang: Lang): string[] {
  const input = json(result)
  const typescript: ResultView = resultView(input, regional, lang)
  const rust = runReport('view.result', { result: input, regional, lang }) as RustView
  const trig = TRIG.has(result.kind)
  const { graphs, ...rest } = wellFormed(typescript)
  const { graphs: rustGraphs, ...rustRest } = rust.view
  const found = differences(rest, rustRest)
  if (rustGraphs.length !== graphs.length) return [...found, `graphs: ${graphs.length} ≠ ${rustGraphs.length}`]
  typescript.graphs.forEach((graph, g) => {
    const { drawing, parts, ...words } = wellFormed(graph)
    const { drawing: rustDrawing, parts: rustParts, ...rustWords } = rustGraphs[g]
    found.push(...differences(words, rustWords, `graphs[${g}]`))
    found.push(...differences(drawing, rustDrawing, `graphs[${g}].drawing`, trig ? 12 : Infinity))
    found.push(...differences(parts, rustParts, `graphs[${g}].parts`, trig ? 12 : Infinity))
    const pictures: [Drawing, Pictures, string][] = [[graph.drawing, rust.svgs[g], `graphs[${g}]`], ...graph.parts.map((part, p): [Drawing, Pictures, string] => [part, rust.svgs[g].parts[p], `graphs[${g}].parts[${p}]`])]
    for (const [picture, svgs, path] of pictures) {
      for (const [svg, palette, name] of [[svgs?.svg, APP_PALETTE, 'svg'], [svgs?.print, PRINT_PALETTE, 'print']] as const) {
        const expected = wellFormed(drawingToSvg(picture, palette))
        const apart = trig ? svgDifference(expected, svg ?? '') : expected === svg ? null : 'it differs'
        if (apart !== null) found.push(`${path} ${name}: ${apart}`)
      }
    }
  })
  return found
}

// ---- Random variations of the examples' steps --------------------------------------------------

/** Names a column might have: accents, emoji, markup, braces a sentence fills in, and long ones. */
const NAMES = ['Ab😀', 'Diámetro (mm)', '{name}', '{n} {title}', 'İnce', 'x', `<&"'>`, 'Very long name of a column that will never fit in the room it has', 'Turno ñ', 'hielo', 'Index', '😀😀😀', 'Line\n2', '\uD800x']

/** Every list of numbers in the reference files' inputs (not their expected answers). */
function numberLists(value: unknown, out: number[][] = []): number[][] {
  if (Array.isArray(value)) {
    if (value.length >= 2 && value.every((item) => typeof item === 'number')) out.push(value as number[])
    else for (const item of value) numberLists(item, out)
  } else if (value !== null && typeof value === 'object') {
    for (const [key, item] of Object.entries(value)) if (key !== 'expected') numberLists(item, out)
  }
  return out
}
const REFERENCE_LISTS = numberLists([capability, categoryGraphs, controlCharts, graphStatistics, normality, probabilityPlot, qualityTools])

const round = (value: number, digits: number | null) => (digits === null ? value : Number(value.toFixed(digits)))
const finite = (value: number) => (Number.isFinite(value) ? value : 0)

/** A numeric column's values, kept, scaled, taken from a reference dataset, constant, cut short or drawn at random. */
function numericValues(random: Random, values: readonly (number | null)[]): (number | null)[] {
  const n = values.length
  const kind = random.next()
  let out: (number | null)[]
  if (kind < 0.25) out = [...values]
  else if (kind < 0.45) {
    const list = pick(random, REFERENCE_LISTS)
    out = Array.from({ length: n }, (_, i) => list[i % list.length])
  } else if (kind < 0.7) {
    const factor = pick(random, [0.001, 0.1, 1, 3, 1000, 1e6, -1])
    const offset = pick(random, [0, 0, 5, -100])
    const digits = pick(random, [null, 0, 1, 2, 4])
    out = values.map((value) => (value === null ? null : round(value * factor + offset + (random.next() - 0.5) * factor, digits)))
  } else if (kind < 0.78) out = Array.from({ length: n }, () => pick(random, [0, 1, 25.5, -3]))
  else if (kind < 0.86) out = values.slice(0, int(random, 0, 4))
  else {
    const center = random.next() < 0.8 ? (random.next() - 0.5) * 10 ** int(random, -3, 6) : finite(anyNumber(random))
    const spread = 10 ** int(random, -4, 4)
    out = Array.from({ length: n }, () => finite(center + spread * (random.next() - 0.5) * 4))
  }
  return out.map((value) => (random.next() < 0.04 ? null : value))
}

/** A column with other values of its type. */
function varied(random: Random, column: Column): Column {
  if (column.type === 'numeric') return { ...column, values: numericValues(random, column.values as (number | null)[]) }
  if (column.type !== 'text' || random.next() < 0.4) return column
  const labels = [...new Set(column.values.filter((value) => value !== null))]
  if (random.next() < 0.3) labels.push(pick(random, NAMES), typedText(random))
  return { ...column, values: column.values.map((value) => (random.next() < 0.03 ? null : random.next() < 0.3 ? pick(random, labels) : value)) }
}

/** A setting's value replaced, now and then, by another its shape takes, read from the shape's description. */
function variedSetting(random: Random, doc: string, value: Json): Json {
  if (random.next() < 0.6) return value
  if (doc === 'true | false') return random.next() < 0.5
  const words = doc.split(' | ')
  const choices = words.flatMap((word) => {
    try {
      return [JSON.parse(word) as Json]
    } catch {
      return []
    }
  })
  if (choices.length === words.length) return pick(random, choices)
  const nullable = doc.endsWith(' | null')
  if (nullable && random.next() < 0.3) return null
  const range = /^(whole number|number|percent)(?: from (\S+) to (\S+)| ≥ (\S+)| ≤ (\S+))?(?: \| null)?$/.exec(doc)
  if (!range) return value
  const low = Number(range[2] ?? range[4] ?? -1e6)
  const high = Number(range[3] ?? range[5] ?? 1e6)
  const x = pick(random, [low, high, low + (high - low) * random.next(), typeof value === 'number' ? value * 2 : 1, 0, 1, 2, 3, 6, 95])
  return range[1] === 'whole number' ? Math.round(x) : x
}

interface ShapeLike {
  doc: (inline?: boolean) => string
  fields?: Record<string, ShapeLike>
}

function variedSettings(random: Random, shape: ShapeLike, value: Json): Json {
  if (shape.fields && value !== null && typeof value === 'object' && !Array.isArray(value)) {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, shape.fields?.[key] ? variedSettings(random, shape.fields[key], item) : item]))
  }
  return variedSetting(random, shape.doc(true), value)
}

/** Every Stat and Graph step of the examples, with its worksheet and settings in one language. */
const STEPS = EXAMPLES.flatMap((example) =>
  LANGS.flatMap((lang) =>
    example.items.flatMap((item) => (item.kind === 'step' ? [{ id: item.command, settings: item.settings(columnNames(example, lang), lang), worksheet: exampleWorksheet(example, lang).worksheet, lang }] : [])),
  ),
)

/** A result of one of the steps on a varied worksheet with varied settings, or null when it does not run. */
function randomResult(random: Random): { result: AnalysisResult; id: AnalysisId } | null {
  const step = pick(random, STEPS)
  let worksheet: Worksheet = { columns: step.worksheet.columns.map((column) => varied(random, column)) }
  let settings = JSON.stringify(variedSettings(random, COMMANDS[step.id].shape as unknown as ShapeLike, step.settings))
  // Now and then a column takes an odd name, everywhere the settings name it.
  if (random.next() < 0.3) {
    const index = int(random, 0, worksheet.columns.length - 1)
    const old = worksheet.columns[index].name
    const name = pick(random, NAMES)
    if (!worksheet.columns.some((column) => column.name === name)) {
      worksheet = { columns: worksheet.columns.map((column, i) => (i === index ? { ...column, name } : column)) }
      settings = settings.replaceAll(JSON.stringify(old), JSON.stringify(name))
    }
  }
  let check = checkStep({ command: step.id, settings: JSON.parse(settings) }, worksheet)
  if (!check.ok) check = checkStep({ command: step.id, settings: step.settings }, worksheet)
  if (!check.ok || check.kind !== 'analysis') return null
  const run = analysisRun(check.id, worksheet, check.settings as never, pick(random, REGIONALS))
  let value: unknown
  try {
    value = runRust(run.rust).value
  } catch {
    return null
  }
  const status = finishedStatus(run, value)
  return status.state === 'done' ? { result: status.result, id: check.id } : null
}

describe('The result views in Rust against v1', () => {
  it('shows every result of the Help › Examples projects as v1 does, in both languages and every region', () => {
    const kinds = new Set(RESULTS.map((result) => result.kind))
    expect(kinds.size).toBe(22)
    for (const [k, result] of RESULTS.entries()) {
      for (const regional of [...REGIONALS, exampleRegional('en'), exampleRegional('es')]) {
        for (const lang of LANGS) expect(viewDifferences(result, regional, lang), `example result ${k} (${result.kind}) ${lang} ${regional.decimal}`).toEqual([])
      }
    }
  }, 300_000)

  it('shows a saved result with names it does not know, which a project file may hold, as v1 does', () => {
    // v1's checks let through extra names in a result's maps; its views look up only the ones they
    // know, so the Rust must not refuse the others' values. A lone surrogate is U+FFFD in the Rust.
    const odd = (map: Record<string, unknown>) => ({ ...map, Medianx: 'probability-plot', PPL1: [1], extra: { a: 1 }, ['\uD83D']: true })
    let changed = 0
    for (const result of RESULTS) {
      const value = JSON.parse(JSON.stringify(result)) as Record<string, unknown> & { rows?: { stats: Record<string, unknown> }[] }
      if (result.kind === 'descriptive' || result.kind === 'graphical-summary') for (const row of value.rows ?? []) row.stats = odd(row.stats)
      else if (result.kind === 'capability') {
        value.indices = odd(value.indices as Record<string, unknown>)
        value.intervals = { ...(value.intervals as Record<string, unknown>), x: 2.5, Cpk2: [1] }
      } else continue
      changed++
      for (const lang of LANGS) expect(viewDifferences(value as unknown as AnalysisResult, REGIONALS[0], lang), `${result.kind} ${lang}`).toEqual([])
    }
    expect(changed).toBeGreaterThan(2)
  })

  it(`shows ${CASES} seeded random variations of the examples' steps as v1 does`, () => {
    const random = createRandom(SEED)
    const shown = new Map<AnalysisId, number>()
    for (let k = 0; k < CASES; k++) {
      const found = randomResult(random)
      if (!found) continue
      shown.set(found.id, (shown.get(found.id) ?? 0) + 1)
      const regional = pick(random, REGIONALS)
      for (const lang of LANGS) expect(viewDifferences(found.result, regional, lang), `case ${k} (${found.id}) ${lang} ${regional.decimal}`).toEqual([])
    }
    // Most variations run, and every command the examples use is among them.
    expect([...shown.values()].reduce((sum, n) => sum + n, 0)).toBeGreaterThan(CASES / 2)
    expect(shown.size).toBe(new Set(STEPS.map((step) => step.id)).size)
  }, 600_000)

  it("writes lists as Intl.ListFormat does, with Spanish's “e” before an “i” sound", () => {
    const random = createRandom(SEED + 1)
    const WORDS = ['media 4,5', 'escala 2', 'forma 1,25', 'hierro', 'hielo', 'hiato', 'Hi', 'hi', 'Hiena', 'isla', 'Isla', 'İnce', 'ıx', 'i', 'h', 'hI', 'HIa', 'i\nx', 'hi\n', 'hix\ny', '', 'y', 'e', 'mean 410.83', 'standard deviation 7.51', '😀i', ' i']
    for (let k = 0; k < 2000; k++) {
      const items = Array.from({ length: int(random, 0, 5) }, () => (random.next() < 0.7 ? pick(random, WORDS) : typedText(random)))
      for (const lang of LANGS) {
        const expected = new Intl.ListFormat(lang, { type: 'conjunction' }).format(items)
        expect(runReport('view.listFormat', { items, lang }), `${lang} ${JSON.stringify(items)}`).toBe(wellFormed(expected))
      }
    }
  })
})
