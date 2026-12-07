// @vitest-environment node
//
// The analyses' builders in Rust (crates/statlab-report/src/scripts/, R6) against v1's TypeScript:
// for every Stat and Graph command, the same settings on the same worksheet give the same Show-code
// Python, byte for byte, and the same Rust engine input, file name, saved settings and meta
// ('build.run'); and a saved result runs again the same way on the worksheet as it is now, or names
// the same missing columns, or is refused as invalid the same way ('build.rerun'). The worksheets are
// seeded random ones, with odd column names (quotes, backslashes, emoji, non-ASCII, "GROUPS") and
// missing values, and the settings random ones that the command's shape and rules let through, so
// that every setting and every branch of the Python is taken; and the Help › Examples projects.
import { describe, expect, it } from 'vitest'
import { displayValue } from '../data/format'
import { DISTRIBUTIONS } from '../data/distributionCatalog'
import { DISTRIBUTION_IDS } from '../data/distributionIds'
import { int, pick, REGIONALS, typedText } from '../data/differentialInputs'
import { createRandom, type Random } from '../data/random'
import type { Regional } from '../data/regional'
import type { CellValue, Column, ColumnType, Worksheet } from '../data/worksheet'
import { columnNames, exampleRegional, exampleWorksheet } from '../examples/build'
import { EXAMPLES } from '../examples/examples'
import type { Lang } from '../i18n/i18n'
import { damage, SEED } from '../node/differentialProjects'
import { differences } from '../node/rustData'
import { runReport } from '../node/rustReport'
import { checkStep } from '../recipes/recipe'
import { capabilityScript } from './capability'
import { INDIVIDUAL_METHODS, SUBGROUP_METHODS } from './capabilityResult'
import { barChartScript, pieChartScript } from './categoryGraphs'
import { BAR_LAYOUTS, BAR_PERCENTS, BAR_SOURCES, BAR_STATS, CATEGORY_ORDERS, PIE_LABELS, PIE_SOURCES } from './categoryGraphsResult'
import { chunkyScript } from './chunky'
import { analysisRun, COMMANDS, readSettings, rerun, type SettingsOf } from './commands'
import { familyOf, SIGMA_METHODS, type ControlChartKind } from './controlChartResult'
import { controlChartScript } from './controlCharts'
import { descriptiveScript } from './descriptive'
import { distributionPlotScript } from './distributionPlot'
import { PLOT_DISTRIBUTIONS, SHADE_AREAS } from './distributionResult'
import { graphicalSummaryScript } from './graphicalSummary'
import { groupedScript, histogramScript, timeSeriesScript } from './graphs'
import { NORMALITY_TESTS, normalityScript } from './normality'
import { paretoScript } from './pareto'
import { probabilityPlotScript } from './probabilityPlot'
import { bubbleScript, matrixScript, MAX_MATRIX, scatterScript } from './relationGraphs'
import { runChartScript } from './runChart'
import { columnRef, type AnalysisSource } from './source'
import { dotplotScript, intervalScript } from './spreadGraphs'
import type { AnalysisId, AnalysisRun } from './types'

const IDS = Object.keys(COMMANDS) as AnalysisId[]
const CASES = Number(process.env.BUILDER_CASES ?? 60)

// ---- Worksheets ----

const NAMES = ['Width', 'width', 'Lot "A"', 'back\\slash', 'Größe ñ', 'Ab😀', 'GROUPS', 'by GROUPS', '', '', 'x y', "it's", 'C2', ' padded ', 'tab\tname', 'line\nbreak', '${groups}', 'Temp (°C)']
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

function randomSheet(random: Random): Worksheet {
  const count = int(random, 1, 7)
  const names = Array.from({ length: count }, () => pick(random, NAMES))
  return { columns: names.map((name) => randomColumnOf(random, name)) }
}

/** The browser's text order for every text a builder may sort: the Rust takes it as data. */
const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
function ranksOf(worksheet: Worksheet, regional: Regional): Record<string, number> {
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

const flip = (random: Random) => random.next() < 0.5
const anyColumn = (random: Random, worksheet: Worksheet) => int(random, 0, worksheet.columns.length - 1)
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
function randomSettings(id: AnalysisId, random: Random, worksheet: Worksheet): unknown {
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
function accepted<I extends AnalysisId>(id: I, settings: unknown, worksheet: Worksheet): SettingsOf[I] | null {
  const json = COMMANDS[id].shape.write(settings as never, (index) => columnRef(worksheet, index))
  const reading = readSettings(id, json, worksheet)
  return 'settings' in reading ? reading.settings : null
}

// ---- v1's builders ----

/** What v1's builder reads its result with (its `meta`, or the descriptive statistics' `variables`). */
function metaOf(id: AnalysisId, worksheet: Worksheet, settings: never, regional: Regional): unknown {
  const s = settings as Record<string, never>
  if (id.startsWith('stat.control-charts.')) return controlChartScript(worksheet, { kind: id.split('.').pop() as ControlChartKind, ...(settings as object) } as never, regional).meta
  switch (id) {
    case 'stat.basic.descriptive':
      return descriptiveScript(worksheet, s.columns).variables
    case 'stat.basic.graphical-summary':
      return graphicalSummaryScript(worksheet, s.columns, s.confidence).meta
    case 'stat.basic.normality':
      return normalityScript(worksheet, s.column, s.test).meta
    case 'graph.histogram':
      return histogramScript(worksheet, s.columns, s.fit).meta
    case 'graph.boxplot':
      return groupedScript('boxplot', worksheet, s.columns, s.group, s.showMean, regional).meta
    case 'graph.individual-value':
      return groupedScript('individual-value', worksheet, s.columns, s.group, s.showMean, regional).meta
    case 'graph.time-series':
      return timeSeriesScript(worksheet, s.columns, s.stamp, s.overlay, regional).meta
    case 'graph.probability':
      return probabilityPlotScript(worksheet, settings).meta
    case 'graph.distribution':
      return distributionPlotScript(settings).meta
    case 'graph.dotplot':
      return dotplotScript(worksheet, s.columns, s.group, regional).meta
    case 'graph.interval': {
      const { columns, group, ...rest } = s
      return intervalScript(worksheet, columns, group, rest as never, regional).meta
    }
    case 'graph.scatterplot':
      return scatterScript(worksheet, settings, regional).meta
    case 'graph.matrix':
      return matrixScript(worksheet, settings, regional).meta
    case 'graph.bubble':
      return bubbleScript(worksheet, settings, regional).meta
    case 'graph.bar':
      return barChartScript(worksheet, settings, regional).meta
    case 'graph.pie':
      return pieChartScript(worksheet, settings, regional).meta
    case 'stat.quality.run-chart':
      return runChartScript(worksheet, settings, regional).meta
    case 'stat.quality.pareto':
      return paretoScript(worksheet, settings, regional).meta
    case 'stat.quality.cause-effect':
      return undefined
    case 'stat.quality.chunky-data':
      return chunkyScript(worksheet, settings, regional).meta
    case 'stat.quality.capability.normal':
      return capabilityScript(worksheet, { analysis: 'normal', ...(settings as object) } as never, regional).meta
    case 'stat.quality.capability.summary':
      return capabilityScript(worksheet, { analysis: 'summary', ...(settings as object) } as never, regional).meta
  }
  throw new Error(`No builder for ${id}`)
}

/** A run as plain data, as the Rust gives it back. */
const plain = (run: AnalysisRun) => ({ script: run.script, rust: run.rust, fileName: run.fileName, source: run.source })

interface RustRun {
  script: { code: string; packages: string[] }
  rust: unknown
  fileName: string
  source: AnalysisSource
  meta: unknown
}

function expectSameRun(typescript: AnalysisRun, meta: unknown, rust: RustRun, label: string) {
  if (rust.script.code !== typescript.script.code) {
    const [a, b] = [typescript.script.code.split('\n'), rust.script.code.split('\n')]
    const line = a.findIndex((text, i) => text !== b[i])
    throw new Error(`${label}: the Python parts at line ${line + 1}\n  v1:   ${JSON.stringify(a[line])}\n  Rust: ${JSON.stringify(b[line])}`)
  }
  const { meta: rustMeta, ...rest } = rust
  const found = [...differences(plain(typescript), rest), ...differences(meta, rustMeta, '.meta')]
  if (found.length > 0) throw new Error(`${label}\n${found.slice(0, 10).join('\n')}`)
}

function compareRun(id: AnalysisId, worksheet: Worksheet, settings: never, regional: Regional, label: string) {
  const typescript = analysisRun(id, worksheet, settings, regional)
  const meta = metaOf(id, worksheet, settings, regional)
  const rust = runReport('build.run', { id, settings, worksheet, regional, ranks: ranksOf(worksheet, regional) }) as RustRun
  expectSameRun(typescript, meta, rust, label)
  return typescript
}

function compareRerun(id: AnalysisId, saved: unknown, worksheet: Worksheet, regional: Regional, label: string) {
  const typescript = rerun(id, { settings: saved as never, columns: [], data: '' }, worksheet, regional)
  const rust = runReport('build.rerun', { id, settings: saved, worksheet, regional, ranks: ranksOf(worksheet, regional) }) as { run?: RustRun }
  if ('run' in typescript) {
    if (!rust.run) throw new Error(`${label}: v1 runs again, the Rust gives ${JSON.stringify(rust)}`)
    expectSameRun(typescript.run, metaOf(id, worksheet, readSettingsOf(id, saved, worksheet), regional), rust.run, label)
  } else {
    const found = differences(typescript, rust)
    if (found.length > 0) throw new Error(`${label}\n${found.slice(0, 10).join('\n')}`)
  }
  return typescript
}

const readSettingsOf = (id: AnalysisId, saved: unknown, worksheet: Worksheet) => (readSettings(id, saved, worksheet) as { settings: never }).settings

// ---- The tests ----

describe("the analyses' builders: Rust against v1", () => {
  it.each(IDS)('builds %s as v1 does, on seeded random worksheets and settings', (id) => {
    const random = createRandom(SEED + IDS.indexOf(id) * 7919)
    let built = 0
    const reruns = { run: 0, missing: 0, invalid: 0 }
    for (let attempt = 0; built < CASES && attempt < CASES * 40; attempt++) {
      const worksheet = randomSheet(random)
      const regional = pick(random, REGIONALS)
      const settings = accepted(id, randomSettings(id, random, worksheet), worksheet)
      if (settings === null) continue
      built++
      const label = `${id}, case ${built}: ${JSON.stringify({ settings, worksheet, regional })}`
      const run = compareRun(id, worksheet, settings as never, regional, label)
      // Run again: on the same worksheet; with a column gone or renamed; and from damaged settings.
      const outcome = (result: object) => ('run' in result ? 'run' : 'missing' in result ? 'missing' : 'invalid') as keyof typeof reruns
      reruns[outcome(compareRerun(id, run.source.settings, worksheet, regional, `${label} (again)`))]++
      if (worksheet.columns.length > 0) {
        const index = anyColumn(random, worksheet)
        const name = pick(random, NAMES)
        const gone = flip(random)
        const changed: Worksheet = { columns: worksheet.columns.flatMap((column, i) => (i !== index ? [column] : gone ? [] : [{ ...column, name }])) }
        reruns[outcome(compareRerun(id, run.source.settings, changed, regional, `${label} (on a changed worksheet)`))]++
      }
      for (let k = 0; k < 2; k++) {
        const damaged = damage(run.source.settings, random)
        reruns[outcome(compareRerun(id, damaged, worksheet, regional, `${label} (damaged: ${JSON.stringify(damaged)})`))]++
      }
    }
    expect(built).toBe(CASES)
    expect(reruns.run).toBeGreaterThan(CASES)
    expect(reruns.invalid + reruns.missing).toBeGreaterThan(0)
  })

  it.each(EXAMPLES.flatMap((example) => (['en', 'es'] as Lang[]).map((lang) => [example.id, lang, example] as const)))('builds the example %s (%s) as v1 does', (_, lang, example) => {
    const { worksheet } = exampleWorksheet(example, lang)
    const column = columnNames(example, lang)
    const regional = exampleRegional(lang)
    for (const item of example.items) {
      if (item.kind !== 'step') continue
      const check = checkStep({ command: item.command, settings: item.settings(column, lang) }, worksheet)
      if (!check.ok || check.kind !== 'analysis') throw new Error(`${example.id}: ${item.command} does not check`)
      const run = compareRun(check.id, worksheet, check.settings as never, regional, `${example.id} (${lang}): ${item.command}`)
      compareRerun(check.id, run.source.settings, worksheet, regional, `${example.id} (${lang}): ${item.command} again`)
    }
  })

  it('writes the bubble plot groups of a column whose name holds "GROUPS"', () => {
    // v1 put the groups in with replace('GROUPS', …), which a group column named "Lot GROUPS" sent
    // into the script's comment, leaving `groups = GROUPS` in the Python.
    const worksheet: Worksheet = {
      columns: [
        { name: 'Y', type: 'numeric', values: [1, 2, 3, 4] },
        { name: 'X', type: 'numeric', values: [2, 3, 5, 7] },
        { name: 'Size', type: 'numeric', values: [1, 1, 2, 2] },
        { name: 'Lot GROUPS', type: 'text', values: ['a', 'b', 'a', 'b'] },
      ],
    }
    const settings = { y: 0, x: 1, size: 2, group: 3, label: -1 }
    const regional = REGIONALS[0]
    const run = compareRun('graph.bubble', worksheet, settings as never, regional, 'bubble plot')
    expect(run.script.code).toContain('\ngroups = [0, 1, 0, 1]\n')
  })

  it('says why it cannot build', () => {
    const worksheet = { columns: [{ name: 'A', type: 'numeric', values: [1, 2] }] }
    expect(() => runReport('build.run', { id: 'stat.nothing', settings: {}, worksheet })).toThrow('Unknown analysis: stat.nothing')
    expect(() => runReport('build.run', { id: 'stat.basic.descriptive', settings: {}, worksheet })).toThrow('The settings lack columns.')
    expect(runReport('build.rerun', { id: 'stat.basic.descriptive', settings: { columns: ['B'] }, worksheet })).toEqual({ missing: ['B'] })
    expect(runReport('build.rerun', { id: 'stat.basic.descriptive', settings: { columns: 'A' }, worksheet })).toEqual({ invalid: true })
  })
})
