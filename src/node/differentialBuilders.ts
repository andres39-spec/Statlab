// Seeded random worksheets and settings for the differential tests of the analyses' builders and
// readers in Rust (crates/statlab-report/src/scripts/, R6): worksheets with odd column names and
// missing values, the browser's text order for them, and random settings that each command's shape
// and rules let through. Only the tests use them.
import { displayValue } from '../data/format'
import { DISTRIBUTIONS } from '../data/distributionCatalog'
import { DISTRIBUTION_IDS } from '../data/distributionIds'
import { int, pick, typedText } from '../data/differentialInputs'
import type { Random } from '../data/random'
import type { Regional } from '../data/regional'
import type { CellValue, Column, ColumnType, Worksheet } from '../data/worksheet'
import { INDIVIDUAL_METHODS, SUBGROUP_METHODS } from '../analyses/capabilityResult'
import { BAR_LAYOUTS, BAR_PERCENTS, BAR_SOURCES, BAR_STATS, CATEGORY_ORDERS, PIE_LABELS, PIE_SOURCES } from '../analyses/categoryGraphsResult'
import { COMMANDS, readSettings, type SettingsOf } from '../analyses/commands'
import { familyOf, SIGMA_METHODS, type ControlChartKind } from '../analyses/controlChartResult'
import { PLOT_DISTRIBUTIONS, SHADE_AREAS } from '../analyses/distributionResult'
import { NORMALITY_TESTS } from '../analyses/normality'
import { MAX_MATRIX } from '../analyses/relationGraphs'
import { columnRef } from '../analyses/source'
import type { AnalysisId } from '../analyses/types'

// ---- Worksheets ----

export const NAMES = ['Width', 'width', 'Lot "A"', 'back\\slash', 'Größe ñ', 'Ab😀', 'GROUPS', 'by GROUPS', '', '', 'x y', "it's", 'C2', ' padded ', 'tab\tname', 'line\nbreak', '${groups}', 'Temp (°C)']
const TEXTS = ['a', 'A', 'b', 'B', 'Lot 10', 'Lot 9', 'lot 9', ' pad ', 'Ünï', '😀', 'x"y', 'back\\', 'GROUPS', '10', '9', '2', 'é', 'e', 'Machine 1', 'Machine 2', 'None', ' nb', 'ﬁ']

function randomValue(random: Random, type: ColumnType, scale: number, places: number): CellValue {
  if (random.next() < 0.1) return null
  if (type === 'date') return random.next() < 0.8 ? int(random, 19000, 21000) * 86_400_000 : int(random, -1e9, 1e9) * 60_000
  if (type === 'text') return random.next() < 0.85 ? pick(random, TEXTS) : typedText(random).trim() || 'x'
  const kind = random.next()
  if (kind < 0.75) return Math.round((scale + (random.next() - 0.5) * scale * 0.4) * 10 ** places) / 10 ** places
  if (kind < 0.85) return int(random, 0, 5)
  if (kind < 0.9) return pick(random, [0, 0.5, 1e-7, 1e21, 123456.789, -2.5, 0.1 + 0.2])
  return int(random, 1, 3) / 4
}

function randomColumnOf(random: Random, name: string): Column {
  const type: ColumnType = pick(random, ['numeric', 'numeric', 'numeric', 'text', 'text', 'date'])
  const rows = random.next() < 0.05 ? 0 : int(random, 1, 40)
  const scale = pick(random, [1, 10, 100, 0.01, 1000])
  const places = int(random, 0, 4)
  // Some text columns stand for groups (a few values, in runs); others are any text.
  const few = type === 'text' && random.next() < 0.6 ? Array.from({ length: int(random, 1, 4) }, () => pick(random, TEXTS)) : null
  const values = Array.from({ length: rows }, (_, row) => (few ? (random.next() < 0.08 ? null : few[Math.floor((row * few.length) / rows)]) : randomValue(random, type, scale, places)))
  return { name, type, values }
}

export function randomSheet(random: Random): Worksheet {
  const count = int(random, 1, 7)
  const names = Array.from({ length: count }, () => pick(random, NAMES))
  return { columns: names.map((name) => randomColumnOf(random, name)) }
}

/** The browser's text order for every text a builder may sort: the Rust takes it as data. */
const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
export function ranksOf(worksheet: Worksheet, regional: Regional): Record<string, number> {
  const texts = new Set<string>()
  for (const column of worksheet.columns) {
    if (column.type !== 'text') continue
    for (const value of column.values) {
      if (value === null) continue
      texts.add(String(value))
      texts.add(String(value).trim())
      texts.add(displayValue(value, column.type, regional).trim())
    }
  }
  const sorted = [...texts].sort(collator.compare)
  let rank = 0
  return Object.fromEntries(
    sorted.map((text, i) => {
      if (i > 0 && collator.compare(sorted[i - 1], text) !== 0) rank = i
      return [text, rank]
    }),
  )
}

// ---- Settings ----

export const flip = (random: Random) => random.next() < 0.5
export const anyColumn = (random: Random, worksheet: Worksheet) => int(random, 0, worksheet.columns.length - 1)
const optional = (random: Random, worksheet: Worksheet) => (flip(random) ? -1 : anyColumn(random, worksheet))
const someColumns = (random: Random, worksheet: Worksheet, min = 1, max = 3) => Array.from({ length: int(random, min, max) }, () => anyColumn(random, worksheet))
const subgroup = (random: Random, worksheet: Worksheet) =>
  random.next() < 0.7 ? { kind: 'number' as const, value: pick(random, [1, 1, 2, 3, 4, 5, 2.5, 25]) } : { kind: 'column' as const, column: anyColumn(random, worksheet) }
const tests = (random: Random) => Array.from({ length: int(random, 0, 8) }, () => int(random, 1, 8))
const limit = (random: Random) => pick(random, [null, null, 0, 1, 5, 10, 100, -3, 2.5, 0.25, 1e6])

function chartSettings(random: Random, worksheet: Worksheet, kind: ControlChartKind) {
  const family = familyOf(kind)
  const historical = (good: () => number) => Array.from({ length: pick(random, [0, 0, 1, 2, 3]) }, () => (flip(random) ? null : good()))
  const mean = () => (kind === 'p' || kind === 'np' ? pick(random, [0.1, 0.25, 0.5]) : family === 'attributes' ? pick(random, [1, 2.5, 10]) : pick(random, [0, 5, -2, 100.5, 3]))
  return {
    columns: someColumns(random, worksheet, 1, 4),
    layout: family === 'subgroups' && flip(random) ? 'rows' : 'column',
    subgroup: subgroup(random, worksheet),
    stage: optional(random, worksheet),
    tests: tests(random),
    sigma: pick(random, SIGMA_METHODS),
    historical: { mean: historical(mean), sigma: historical(() => pick(random, [0.5, 1, 2, 0.01])) },
  }
}

function capabilitySettings(random: Random, worksheet: Worksheet) {
  return {
    layout: random.next() < 0.3 ? 'rows' : 'column',
    columns: random.next() < 0.7 ? [anyColumn(random, worksheet)] : someColumns(random, worksheet, 2, 4),
    subgroup: subgroup(random, worksheet),
    lsl: limit(random),
    usl: limit(random),
    target: limit(random),
    subgroupMethod: pick(random, SUBGROUP_METHODS),
    individualMethod: pick(random, INDIVIDUAL_METHODS),
    unbiased: flip(random),
    historical: { mean: flip(random) ? null : pick(random, [0, 5, 10.5, -1]), sigma: flip(random) ? null : pick(random, [0.5, 1, 2]) },
    tolerance: pick(random, [6, 6, 5.15, 4, 0.01, 100]),
    confidence: flip(random) ? null : { level: pick(random, [0.95, 0.9, 0.99, 0.5, 0.999]), sides: pick(random, ['two', 'lower']) },
    zValues: flip(random),
    tests: tests(random),
  }
}

function distributionSettings(random: Random) {
  const one = () => {
    const id = pick(random, DISTRIBUTION_IDS)
    const values = DISTRIBUTIONS[id].params.map((param) => (random.next() < 0.6 ? param.default : param.kind === 'probability' ? pick(random, [0.1, 0.9, 0.5]) : param.kind === 'count' || param.kind === 'whole' ? int(random, 1, 30) : pick(random, [0.5, 2, 3, 10, -1])))
    return { id, values }
  }
  const distributions = Array.from({ length: random.next() < 0.6 ? 1 : int(random, 2, 4) }, one)
  const by = pick(random, ['x', 'probability'] as const)
  const area = pick(random, SHADE_AREAS)
  const two = by === 'x' && (area === 'both' || area === 'middle')
  const values = by === 'x' ? (two ? [pick(random, [-1, 0, 1]), pick(random, [2, 3, 10])] : [pick(random, [0, 1.5, 3, 10])]) : [pick(random, [0.05, 0.1, 0.5, 0.95])]
  return { distributions, shade: random.next() < 0.4 ? null : { by, area, values } }
}

/** Random settings for a command, in the shape its dialog fills in (columns by index). */
export function randomSettings(id: AnalysisId, random: Random, worksheet: Worksheet): unknown {
  const ws = worksheet
  if (id.startsWith('stat.control-charts.')) return chartSettings(random, ws, id.split('.').pop() as ControlChartKind)
  switch (id) {
    case 'stat.basic.descriptive':
      return { columns: someColumns(random, ws) }
    case 'stat.basic.graphical-summary':
      return { columns: someColumns(random, ws), confidence: pick(random, [0.95, 0.9, 0.99, 0.5, 0.9999, 0.01]) }
    case 'stat.basic.normality':
      return { column: anyColumn(random, ws), test: pick(random, NORMALITY_TESTS) }
    case 'graph.histogram':
      return { columns: someColumns(random, ws), fit: flip(random) }
    case 'graph.boxplot':
    case 'graph.individual-value':
      return { columns: someColumns(random, ws), group: optional(random, ws), showMean: flip(random) }
    case 'graph.time-series':
      return { columns: someColumns(random, ws), stamp: optional(random, ws), overlay: flip(random) }
    case 'graph.probability':
      return { columns: someColumns(random, ws), distribution: pick(random, PLOT_DISTRIBUTIONS), level: pick(random, [null, 95, 90, 99.9, 50]) }
    case 'graph.distribution':
      return distributionSettings(random)
    case 'graph.dotplot':
      return { columns: someColumns(random, ws), group: optional(random, ws) }
    case 'graph.interval':
      return { columns: someColumns(random, ws), group: optional(random, ws), bars: pick(random, ['ci', 'se']), level: pick(random, [95, 90, 99, 50, 99.9]), pooled: flip(random), showData: flip(random) }
    case 'graph.scatterplot':
      return { ys: someColumns(random, ws), x: anyColumn(random, ws), group: optional(random, ws), line: pick(random, ['none', 'linear', 'connect']) }
    case 'graph.matrix':
      return { columns: someColumns(random, ws, 2, Math.min(MAX_MATRIX, 5)), group: optional(random, ws), layout: pick(random, ['full', 'lower']), line: flip(random) }
    case 'graph.bubble':
      return { y: anyColumn(random, ws), x: anyColumn(random, ws), size: anyColumn(random, ws), group: optional(random, ws), label: optional(random, ws) }
    case 'graph.bar':
      return {
        bars: pick(random, BAR_SOURCES),
        ys: someColumns(random, ws, 0, 3),
        stat: pick(random, BAR_STATS),
        categories: someColumns(random, ws, 0, 2),
        layout: pick(random, BAR_LAYOUTS),
        percent: pick(random, BAR_PERCENTS),
        order: pick(random, CATEGORY_ORDERS),
        labels: flip(random),
      }
    case 'graph.pie':
      return {
        pies: pick(random, PIE_SOURCES),
        columns: someColumns(random, ws),
        categories: optional(random, ws),
        by: optional(random, ws),
        order: pick(random, CATEGORY_ORDERS),
        combine: pick(random, [null, 5, 10, 50, 0.01]),
        labels: pick(random, PIE_LABELS),
      }
    case 'stat.quality.run-chart':
      return { layout: random.next() < 0.3 ? 'rows' : 'column', columns: someColumns(random, ws, 1, 4), subgroup: subgroup(random, ws), plot: pick(random, ['mean', 'median']) }
    case 'stat.quality.pareto':
      return { defects: anyColumn(random, ws), frequencies: optional(random, ws), by: optional(random, ws), combine: pick(random, [null, 80, 95, 50, 0.5]) }
    case 'stat.quality.cause-effect':
      return {
        effect: pick(random, ['', 'Scrap', ' Wide parts ', 'Ab😀 "q"', 'back\\']),
        branches: Array.from({ length: int(random, 0, 6) }, () => ({ label: pick(random, ['', '', ' ', 'Machines', 'Größe', '"x"', 'a\\b']), column: optional(random, ws) })),
        dropEmpty: flip(random),
      }
    case 'stat.quality.chunky-data':
      return { layout: random.next() < 0.3 ? 'rows' : 'column', columns: someColumns(random, ws, 1, 4), subgroup: subgroup(random, ws), increment: pick(random, [null, null, 0.01, 0.1, 1, 0.5, 1e-12]) }
    case 'stat.quality.capability.normal':
    case 'stat.quality.capability.summary':
      return capabilitySettings(random, ws)
  }
  throw new Error(`No settings for ${id}`)
}

/** The settings as the command's shape and rules let them through (columns found again by name), or null. */
export function accepted<I extends AnalysisId>(id: I, settings: unknown, worksheet: Worksheet): SettingsOf[I] | null {
  const json = COMMANDS[id].shape.write(settings as never, (index) => columnRef(worksheet, index))
  const reading = readSettings(id, json, worksheet)
  return 'settings' in reading ? reading.settings : null
}
