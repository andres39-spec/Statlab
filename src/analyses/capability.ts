// Stat › Quality Tools › Capability analysis: the normal capability analysis and the capability
// summary. Each builds a Python script with the data written in (what Show code shows); Python
// works out σ within and overall, the indices, the parts per million out of specification and, for
// the summary, its control charts and normality test; the app draws the graphs.
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { capabilityCode } from './capabilityPython'
import {
  INDEX_NAMES,
  isBins,
  isIndices,
  isIntervals,
  isNumbers,
  isPpm,
  isZ,
  SUMMARY_PANELS,
  type CapabilityResult,
  type CapabilitySettings,
  type CapabilitySummary,
  type SummaryChart,
  type WithinMethod,
} from './capabilityResult'
import { columnSubgroups, rowSubgroups } from './controlData'
import { isCount, isRecord, isStat, isStats, readPanel, TEST_K, type ControlPanelResult } from './controlChartResult'
import { dataDecimals, variableName } from './descriptive'

export * from './capabilityResult'

export interface CapabilityMeta {
  settings: CapabilitySettings
  name: string
  decimals: number
  /** Under each point of the summary's charts: subgroup IDs, or null for 1, 2, 3… */
  labels: string[] | null
  rows: [number, number][]
  chart: SummaryChart
  method: WithinMethod
}

const TITLES = { normal: 'Capability analysis (normal)', summary: 'Capability summary (normal)' }
const isValue = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value)
const py = (value: number | null) => (value === null ? 'None' : String(value))

/** The Python behind a capability analysis or summary. */
export function capabilityScript(
  worksheet: Worksheet,
  settings: CapabilitySettings,
  regional: Regional,
): { script: PythonScript; meta: CapabilityMeta; input: unknown } {
  const rows = settings.layout === 'rows'
  const data = rows ? rowSubgroups(worksheet, settings.columns) : columnSubgroups(worksheet, settings.columns[0], settings.subgroup, regional)
  const name = rows ? settings.columns.map((index) => variableName(worksheet, index)).join(', ') : variableName(worksheet, settings.columns[0])
  const values = (rows ? settings.columns : settings.columns.slice(0, 1)).flatMap((index) => worksheet.columns[index]?.values ?? [])
  const counts = data.subgroups.map((group) => group.filter(isValue).length)
  const individuals = counts.every((count) => count <= 1)
  const chart: SummaryChart = individuals ? 'i-mr' : Math.max(0, ...counts) <= 8 ? 'xbar-r' : 'xbar-s'
  const method: WithinMethod = individuals ? settings.individualMethod : settings.subgroupMethod
  const decimals = dataDecimals(values)
  const tests = [...new Set(settings.tests)].filter((test) => test in TEST_K).sort((a, b) => a - b)
  const summary = settings.analysis === 'summary'
  const code = capabilityCode({
    title: TITLES[settings.analysis],
    name,
    subgroups: data.subgroups.map((group) => `    [${group.map((value) => (isValue(value) ? String(value) : 'nan')).join(', ')}],`).join('\n'),
    decimals,
    lsl: py(settings.lsl),
    usl: py(settings.usl),
    target: py(settings.target),
    method,
    unbiased: settings.unbiased,
    mean: py(settings.historical.mean),
    sigma: py(settings.historical.sigma),
    tolerance: settings.tolerance,
    confidence: settings.confidence ? String(settings.confidence.level) : 'None',
    sides: settings.confidence?.sides ?? 'two',
    summary: summary ? { chart, tests: `{${tests.map((test) => `${test}: ${TEST_K[test]}`).join(', ')}}` } : null,
  })
  // The same variables for the Rust engine (crates/statlab-engine/src/capability.rs).
  const input = {
    name,
    subgroups: data.subgroups.map((group) => group.map((value) => (isValue(value) ? value : null))),
    decimals,
    lsl: settings.lsl,
    usl: settings.usl,
    target: settings.target,
    method,
    unbiased: settings.unbiased,
    historical: { mean: settings.historical.mean, sigma: settings.historical.sigma },
    tolerance: settings.tolerance,
    confidence: settings.confidence ? settings.confidence.level : null,
    sides: settings.confidence?.sides ?? 'two',
    summary: summary ? { chart, tests: tests.map((test) => [test, TEST_K[test]]) } : null,
  }
  return {
    script: { code, packages: settings.confidence ? ['numpy', 'scipy'] : ['numpy'] },
    meta: { settings: { ...settings, tests: summary ? tests : [] }, name, decimals, labels: data.labels, rows: data.rows, chart, method },
    input,
  }
}

function readSummary(value: unknown, meta: CapabilityMeta, n: number, missing: number): CapabilitySummary | null {
  if (!isRecord(value) || !isRecord(value.panels) || !Array.isArray(value.stages) || value.stages.length !== 1) return null
  const points = meta.rows.length
  const panels: ControlPanelResult[] = []
  for (const statistic of SUMMARY_PANELS[meta.chart]) {
    const panel = readPanel(value.panels[statistic], statistic, points, meta.settings.tests)
    if (!panel) return null
    panels.push(panel)
  }
  const [stage] = value.stages as unknown[]
  if (!isRecord(stage) || stage.start !== 0 || !isStat(stage.mean) || !isStat(stage.sigma)) return null
  if (!(value.sizes === null || isStats(value.sizes, points))) return null
  const { A2: a2, P: p, bound, sorted, percent, last } = value
  if (!isStat(a2) || !isStat(p) || !(bound === null || bound === '<')) return null
  if (!isNumbers(sorted) || !isNumbers(percent) || sorted.length !== n || percent.length !== n) return null
  if (!isRecord(last) || !isCount(last.start) || !Array.isArray(last.subgroups) || !last.subgroups.every(isNumbers)) return null
  return {
    chart: meta.chart,
    tests: meta.settings.tests,
    row: {
      name: meta.name,
      decimals: meta.decimals,
      n,
      missing,
      labels: meta.labels,
      sizes: value.sizes,
      rows: meta.rows,
      stages: [{ start: 0, name: null, mean: stage.mean, sigma: stage.sigma }],
      panels,
    },
    normality: { a2: a2 === null || p === null ? null : a2, p: a2 === null || p === null ? null : { value: p, bound } },
    sorted,
    percent,
    last: { start: last.start, subgroups: last.subgroups },
  }
}

/** The engine's result; null if it is not what the script returns. */
export function readCapability(value: unknown, meta: CapabilityMeta): CapabilityResult | null {
  if (!isRecord(value)) return null
  const { N: n, 'N*': missing, subgroups, individuals, mean, sigma, dof, indices, intervals, z, ppm, bins } = value
  if (!isCount(n) || !isCount(missing) || !isCount(subgroups) || typeof individuals !== 'boolean' || !isStat(mean)) return null
  if (!isRecord(sigma) || !isStat(sigma.within) || !isStat(sigma.overall) || !isRecord(dof) || !isStat(dof.within) || !isStat(dof.overall)) return null
  if (!isIndices(indices) || !(intervals === null || isIntervals(intervals))) return null
  if (!isRecord(z) || !isZ(z.within) || !isZ(z.overall) || !isRecord(ppm) || !isPpm(ppm.observed) || !isPpm(ppm.within) || !isPpm(ppm.overall) || !isBins(bins)) return null
  const { settings } = meta
  let summary: CapabilitySummary | null = null
  if (settings.analysis === 'summary') {
    summary = readSummary(value.summary, meta, n, missing)
    if (!summary) return null
  }
  return {
    kind: 'capability',
    analysis: settings.analysis,
    name: meta.name,
    decimals: meta.decimals,
    lsl: settings.lsl,
    usl: settings.usl,
    target: settings.target,
    method: meta.method,
    unbiased: settings.unbiased,
    historical: settings.historical,
    tolerance: settings.tolerance,
    confidence: settings.confidence,
    zValues: settings.zValues,
    n,
    missing,
    subgroups,
    individuals,
    mean,
    sigma: { within: sigma.within, overall: sigma.overall },
    dof: { within: dof.within, overall: dof.overall },
    indices: Object.fromEntries(INDEX_NAMES.map((name) => [name, indices[name]])) as CapabilityResult['indices'],
    intervals,
    z: { within: z.within, overall: z.overall },
    ppm: { observed: ppm.observed, within: ppm.within, overall: ppm.overall },
    bins,
    summary,
  }
}
