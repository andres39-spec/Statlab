// Stat › Control Charts: Xbar-R, Xbar-S, Xbar, R, S, I-MR, I, MR, P, NP, C and U charts with the
// tests for special causes, stages and historical values. Each builds a Python script with the
// data written in (what Show code shows); Python works out the limits and the tests, and the app
// draws the charts (src/charts/controlChart.ts).
import { parseNumber } from '../data/parse'
import type { Regional } from '../data/regional'
import type { CellValue, Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { attributeSizes, columnSubgroups, rowSubgroups, stagesOf, type Stage } from './controlData'
import { dataDecimals, pythonValues, variableName } from './descriptive'
import { controlCode } from './controlPython'
import {
  familyOf,
  isCount,
  isRecord,
  isStat,
  isStats,
  isPoints,
  PANELS,
  TEST_K,
  testsFor,
  type ControlChartKind,
  type ControlChartResult,
  type ControlChartRow,
  type ControlChartSettings,
  type ControlPanelResult,
  type ControlStageResult,
  type ControlStatistic,
} from './controlChartResult'

export * from './controlChartResult'

interface PreparedChart {
  name: string
  decimals: number
  labels: string[] | null
  rows: [number, number][]
  stages: Stage[]
  /** The data as written into the script. */
  literal: string
  points: number
}

export interface ControlChartMeta {
  settings: ControlChartSettings
  stageName: string | null
  charts: Omit<PreparedChart, 'literal'>[]
}

const pyList = (values: readonly CellValue[]) => `[\n${pythonValues(values)}\n        ]`
const pyNumbers = (values: readonly (number | null)[]) => `[${(values.length ? values : [null]).map((value) => (value === null ? 'None' : String(value))).join(', ')}]`

/** Each chart's data: subgroups, individual values, or counts with sizes. */
function prepare(worksheet: Worksheet, settings: ControlChartSettings, regional: Regional): PreparedChart[] {
  const family = familyOf(settings.kind)
  const stageFor = (rows: [number, number][]) => stagesOf(worksheet, settings.stage, rows.map(([first]) => first), regional)
  const starts = (stages: Stage[]) => `[${(stages.length ? stages.map((s) => s.start) : [0]).join(', ')}]`
  if (family === 'subgroups') {
    const sets =
      settings.layout === 'rows'
        ? [{ name: settings.columns.map((index) => variableName(worksheet, index)).join(', '), values: settings.columns.flatMap((index) => worksheet.columns[index]?.values ?? []), data: rowSubgroups(worksheet, settings.columns) }]
        : settings.columns.map((index) => ({ name: variableName(worksheet, index), values: worksheet.columns[index]?.values ?? [], data: columnSubgroups(worksheet, index, settings.subgroup, regional) }))
    return sets.map(({ name, values, data }) => {
      const stages = stageFor(data.rows)
      const groups = data.subgroups.map((group) => `            [${group.map((value) => (typeof value === 'number' && Number.isFinite(value) ? String(value) : 'nan')).join(', ')}],`).join('\n')
      return {
        name,
        decimals: dataDecimals(values),
        labels: data.labels,
        rows: data.rows,
        stages,
        points: data.subgroups.length,
        literal: `    ${JSON.stringify(name)}: {\n        "subgroups": [\n${groups}\n        ],\n        "stages": ${starts(stages)},\n    },`,
      }
    })
  }
  return settings.columns.map((index) => {
    const name = variableName(worksheet, index)
    const values = worksheet.columns[index]?.values ?? []
    const rows = values.map((_, row): [number, number] => [row + 1, row + 1])
    const stages = stageFor(rows)
    const needsSizes = family === 'attributes' && settings.kind !== 'c'
    const sizes = needsSizes ? `\n        "sizes": ${pyList(attributeSizes(worksheet, values.length, settings.subgroup))},` : ''
    const key = family === 'individuals' ? 'values' : 'counts'
    return {
      name,
      decimals: dataDecimals(values),
      labels: null,
      rows,
      stages,
      points: values.length,
      literal: `    ${JSON.stringify(name)}: {\n        "${key}": ${pyList(values)},${sizes}\n        "stages": ${starts(stages)},\n    },`,
    }
  })
}

const TITLES: Record<ControlChartKind, string> = {
  'xbar-r': 'Xbar-R chart',
  'xbar-s': 'Xbar-S chart',
  xbar: 'Xbar chart',
  r: 'R chart',
  s: 'S chart',
  'i-mr': 'I-MR chart',
  i: 'Individuals chart',
  mr: 'Moving range chart',
  p: 'P chart',
  np: 'NP chart',
  c: 'C chart',
  u: 'U chart',
}

/** The Python behind a control chart. */
export function controlChartScript(worksheet: Worksheet, settings: ControlChartSettings, regional: Regional): { script: PythonScript; meta: ControlChartMeta } {
  const charts = prepare(worksheet, settings, regional)
  const family = familyOf(settings.kind)
  const tests = [...new Set(settings.tests)].filter((test) => test in TEST_K).sort((a, b) => a - b)
  const code = controlCode({
    title: TITLES[settings.kind],
    chart: settings.kind,
    family,
    panels: PANELS[settings.kind],
    data: charts.map((chart) => chart.literal).join('\n'),
    tests: `{${tests.map((test) => `${test}: ${TEST_K[test]}`).join(', ')}}`,
    sigma: settings.sigma,
    mean: pyNumbers(settings.historical.mean),
    sd: pyNumbers(settings.historical.sigma),
  })
  return {
    script: { code, packages: ['numpy'] },
    meta: {
      settings: { ...settings, tests },
      stageName: settings.stage >= 0 ? variableName(worksheet, settings.stage) : null,
      charts: charts.map(({ name, decimals, labels, rows, stages, points }) => ({ name, decimals, labels, rows, stages, points })),
    },
  }
}


function readPanel(value: unknown, statistic: ControlStatistic, length: number, chosen: readonly number[]): ControlPanelResult | null {
  if (!isRecord(value)) return null
  const { values, center, ucl, lcl, tests } = value
  if (!isStats(values, length) || !isStats(center, length) || !isStats(ucl, length) || !isStats(lcl, length) || !isRecord(tests)) return null
  const runs = chosen.filter((test) => testsFor(statistic).includes(test))
  const failed: ControlPanelResult['tests'] = []
  for (const test of runs) {
    const points = tests[String(test)]
    if (!isPoints(points, length)) return null
    failed.push({ test, points })
  }
  return { statistic, values, center, ucl, lcl, tests: failed }
}

export function readControlChart(value: unknown, meta: ControlChartMeta): ControlChartResult | null {
  if (!isRecord(value)) return null
  const { settings } = meta
  const rows: ControlChartRow[] = []
  for (const chart of meta.charts) {
    const row = value[chart.name]
    if (!isRecord(row) || !isCount(row.N) || !isCount(row['N*']) || !Array.isArray(row.stages) || !isRecord(row.panels)) return null
    if (!(row.sizes === null || isStats(row.sizes, chart.points))) return null
    const stageNames = chart.stages.length ? chart.stages : [{ start: 0, name: null }]
    if (row.stages.length !== stageNames.length) return null
    const stages: ControlStageResult[] = []
    for (const [k, stage] of (row.stages as unknown[]).entries()) {
      if (!isRecord(stage) || stage.start !== stageNames[k].start || !isStat(stage.mean) || !isStat(stage.sigma)) return null
      stages.push({ start: stage.start, name: stageNames[k].name, mean: stage.mean, sigma: stage.sigma })
    }
    const panels: ControlPanelResult[] = []
    for (const statistic of PANELS[settings.kind]) {
      const panel = readPanel(row.panels[statistic], statistic, chart.points, settings.tests)
      if (!panel) return null
      panels.push(panel)
    }
    rows.push({
      name: chart.name,
      decimals: chart.decimals,
      n: row.N,
      missing: row['N*'],
      labels: chart.labels,
      sizes: row.sizes,
      rows: chart.rows,
      stages,
      panels,
    })
  }
  return {
    kind: 'control-chart',
    chart: settings.kind,
    tests: settings.tests,
    sigma: familyOf(settings.kind) === 'subgroups' ? settings.sigma : null,
    historical: settings.historical,
    stageName: meta.stageName,
    rows,
  }
}


/**
 * Known values as typed in a dialog: empty for none, or numbers separated by spaces (also by
 * semicolons, and by commas where the decimal mark is a point), with * for a stage to estimate.
 * Null if something else is written.
 */
export function parseKnown(text: string, decimal: Regional['decimal']): (number | null)[] | null {
  const tokens = text.trim().split(decimal === ',' ? /[\s;]+/ : /[\s;,]+/).filter(Boolean)
  const values: (number | null)[] = []
  for (const token of tokens) {
    if (token === '*') {
      values.push(null)
      continue
    }
    const value = parseNumber(token, decimal)
    if (value === null) return null
    values.push(value)
  }
  return values
}

/** How many stages the first chart has (1 without a stage column). */
export function stageCount(worksheet: Worksheet, settings: ControlChartSettings, regional: Regional): number {
  if (settings.stage < 0 || settings.columns.length === 0) return 1
  const family = familyOf(settings.kind)
  const firstRows =
    family !== 'subgroups'
      ? (worksheet.columns[settings.columns[0]]?.values ?? []).map((_, row) => row + 1)
      : (settings.layout === 'rows' ? rowSubgroups(worksheet, settings.columns) : columnSubgroups(worksheet, settings.columns[0], settings.subgroup, regional)).rows.map(([first]) => first)
  return Math.max(1, stagesOf(worksheet, settings.stage, firstRows, regional).length)
}
