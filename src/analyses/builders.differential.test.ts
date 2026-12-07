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
import { pick, REGIONALS } from '../data/differentialInputs'
import { createRandom } from '../data/random'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { columnNames, exampleRegional, exampleWorksheet } from '../examples/build'
import { EXAMPLES } from '../examples/examples'
import type { Lang } from '../i18n/i18n'
import { accepted, anyColumn, flip, NAMES, randomSettings, randomSheet, ranksOf } from '../node/differentialBuilders'
import { damage, SEED } from '../node/differentialProjects'
import { differences } from '../node/rustData'
import { runReport } from '../node/rustReport'
import { checkStep } from '../recipes/recipe'
import { capabilityScript } from './capability'
import { barChartScript, pieChartScript } from './categoryGraphs'
import { chunkyScript } from './chunky'
import { analysisRun, COMMANDS, readSettings, rerun } from './commands'
import type { ControlChartKind } from './controlChartResult'
import { controlChartScript } from './controlCharts'
import { descriptiveScript } from './descriptive'
import { distributionPlotScript } from './distributionPlot'
import { graphicalSummaryScript } from './graphicalSummary'
import { groupedScript, histogramScript, timeSeriesScript } from './graphs'
import { normalityScript } from './normality'
import { paretoScript } from './pareto'
import { probabilityPlotScript } from './probabilityPlot'
import { bubbleScript, matrixScript, scatterScript } from './relationGraphs'
import { runChartScript } from './runChart'
import type { AnalysisSource } from './source'
import { dotplotScript, intervalScript } from './spreadGraphs'
import type { AnalysisId, AnalysisRun } from './types'

const IDS = Object.keys(COMMANDS) as AnalysisId[]
const CASES = Number(process.env.BUILDER_CASES ?? 60)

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
