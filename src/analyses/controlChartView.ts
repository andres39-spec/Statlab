// Control charts as views: the chart (one or two panels), tables of the estimates, the limits and
// the points that fail each test, a reading in words and a glossary.
import { formatTick } from '../charts/axes'
import { controlChartPanels, type ControlPanel } from '../charts/controlChart'
import { stackDrawings } from '../charts/shapes'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { ui } from '../i18n/strings'
import { familyOf, type ChartFamily, type ControlChartKind, type ControlChartResult, type ControlChartRow, type ControlPanelResult, type ControlStatistic } from './controlChartResult'
import { formatStatistic } from './descriptive'
import { say, type ResultView, type TableData, type ViewTable } from './view'
import { largest, smallest } from '../data/extent'

const CHART_NAME: Record<ControlChartKind, Localized> = {
  'xbar-r': results.ccChartXbarR,
  'xbar-s': results.ccChartXbarS,
  xbar: results.ccChartXbar,
  r: results.ccChartR,
  s: results.ccChartS,
  'i-mr': results.ccChartIMR,
  i: results.ccChartI,
  mr: results.ccChartMR,
  p: results.ccChartP,
  np: results.ccChartNP,
  c: results.ccChartC,
  u: results.ccChartU,
}

const PANEL_NAME: Record<ControlStatistic, Localized> = {
  xbar: results.ccPanelXbar,
  r: results.ccPanelR,
  s: results.ccPanelS,
  i: results.ccPanelI,
  mr: results.ccPanelMR,
  p: results.ccPanelP,
  np: results.ccPanelNP,
  c: results.ccPanelC,
  u: results.ccPanelU,
}

const Y_TITLE: Record<ControlStatistic, Localized> = {
  xbar: results.ccYXbar,
  r: results.ccYR,
  s: results.ccYS,
  i: results.ccYI,
  mr: results.ccYMR,
  p: results.ccYP,
  np: results.ccYNP,
  c: results.ccYC,
  u: results.ccYU,
}

export const TEST_TEXT: Record<number, Localized> = {
  1: ui.ccTest1,
  2: ui.ccTest2,
  3: ui.ccTest3,
  4: ui.ccTest4,
  5: ui.ccTest5,
  6: ui.ccTest6,
  7: ui.ccTest7,
  8: ui.ccTest8,
}

const capitalized = (text: string) => text.charAt(0).toUpperCase() + text.slice(1)

/**
 * Decimals for a panel's numbers: two more than the data for means and ranges, as for other
 * statistics; proportions and rates get at least 4.
 */
function decimalsFor(statistic: ControlStatistic, row: ControlChartRow): number {
  if (statistic === 'p' || statistic === 'u') return Math.max(4, row.decimals + 2)
  if (statistic === 'np' || statistic === 'c') return 2
  return row.decimals + 2
}

/** The values a list takes, written once: "12.5", or "12.1 to 12.9" when they change. */
function spanOf(values: readonly (number | null)[], from: number, to: number, write: (value: number | null) => string, t: ReturnType<typeof say>) {
  const present = values.slice(from, to).filter((value): value is number => value !== null)
  if (present.length === 0) return { shown: '*', value: null as number | null }
  const low = smallest(present)
  const high = largest(present)
  if (write(low) === write(high)) return { shown: write(low), value: low }
  return { shown: t(results.ccRange, { low: write(low), high: write(high) }), value: null }
}

function textTable(head: string[], rows: string[][], numeric: boolean[], values?: (number | null)[][]): TableData {
  return {
    head,
    rows,
    numeric,
    sheet: {
      columns: head.map((name, i) =>
        numeric[i] && values
          ? { name, type: 'numeric' as const, values: values.map((row) => row[i] ?? null) }
          : { name, type: 'text' as const, values: rows.map((row) => row[i]) },
      ),
    },
  }
}

function joinTests(tests: readonly number[], t: ReturnType<typeof say>): string {
  if (tests.length === 1) return t(results.ccTestOne, { test: String(tests[0]) })
  const list = tests.slice(0, -1).join(', ') + t(results.ccAnd) + String(tests.at(-1))
  return t(results.ccTestMany, { tests: list })
}

/** Point i's tests, from the panel's list of failing points per test. */
function failuresByPoint(panel: ControlPanelResult, length: number): number[][] {
  const out: number[][] = Array.from({ length }, () => [])
  for (const { test, points } of panel.tests) for (const point of points) out[point].push(test)
  return out
}

/** A panel ready to draw, with its tooltips and line labels, and the reading of its tests (null when it runs none). */
export function drawnPanel(panel: ControlPanelResult, row: ControlChartRow, family: ChartFamily, regional: Regional, t: ReturnType<typeof say>): { panel: ControlPanel; reading: string | null } {
  const points = row.rows.length
  const decimals = decimalsFor(panel.statistic, row)
  const write = (value: number | null) => (value === null ? '*' : formatTick(value, decimals, regional.decimal))
  const panelName = t(PANEL_NAME[panel.statistic])
  const failed = failuresByPoint(panel, points)
  const pointName = (i: number) => (row.labels ? row.labels[i] || '*' : t(family === 'individuals' ? results.ccPointObservation : results.ccPointSample, { i: String(i + 1) }))
  const rowsText = (i: number) => {
    const [first, last] = row.rows[i]
    return first === last ? t(results.ccRow, { first: String(first) }) : t(results.ccRows, { first: String(first), last: String(last) })
  }
  const last = <T>(list: readonly (T | null)[]) => [...list].reverse().find((value) => value !== null) ?? null
  const line = (name: Localized, value: number | null) => (value === null ? null : t(results.ccLineLabel, { line: t(name), value: write(value) }))
  const drawn: ControlPanel = {
    yTitle: t(Y_TITLE[panel.statistic]),
    values: panel.values,
    center: panel.center,
    ucl: panel.ucl,
    lcl: panel.lcl,
    failures: failed.map((tests) => (tests.length ? [Math.min(...tests)] : [])),
    labels: { ucl: line(results.ccUcl, last(panel.ucl)), center: line(results.ccCl, last(panel.center)), lcl: line(results.ccLcl, last(panel.lcl)) },
    tip: (i, value) => {
      let tip = t(results.ccTip, { At: capitalized(pointName(i)), rows: rowsText(i), value: write(value) })
      const size = row.sizes?.[i]
      if (size !== undefined && size !== null && family === 'subgroups') tip = t(results.ccTipSize, { tip, n: String(size) })
      return failed[i].length ? t(results.ccTipFails, { tip, tests: joinTests(failed[i], t) }) : tip
    },
  }

  // The reading: stable, or which points fail.
  const failing = failed.flatMap((tests, i) => (tests.length ? [i] : []))
  const tests = panel.tests.map((entry) => entry.test)
  if (tests.length === 0) return { panel: drawn, reading: null }
  if (failing.length === 0) {
    const n = panel.values.filter((value) => value !== null).length
    return { panel: drawn, reading: t(results.ccExplainStable, { panel: panelName, name: row.name, tests: joinTests(tests, t), n: String(n) }) }
  }
  const items = failing.slice(0, 8).map((i) => t(results.ccFailPoint, { at: pointName(i), tests: joinTests(failed[i], t) }))
  let list = items.join(regional.decimal === ',' ? '; ' : ', ')
  if (failing.length > 8) list = t(results.ccMore, { list, count: String(failing.length - 8) })
  return {
    panel: drawn,
    reading:
      failing.length === 1
        ? t(results.ccExplainFailsOne, { panel: panelName, name: row.name, list })
        : t(results.ccExplainFails, { panel: panelName, name: row.name, count: String(failing.length), list }),
  }
}

/** How many points of a chart fail at least one test. */
export const failingPoints = (row: ControlChartRow) => row.panels.reduce((sum, panel) => sum + failuresByPoint(panel, row.rows.length).filter((tests) => tests.length > 0).length, 0)

export function controlChartView(result: ControlChartResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const family = familyOf(result.chart)
  const chartName = t(CHART_NAME[result.chart])
  const staged = result.rows.some((row) => row.stages.length > 1 || row.stages[0]?.name !== null)
  const known = result.historical.mean.some((value) => value !== null) || result.historical.sigma.some((value) => value !== null)
  const graphs: ResultView['graphs'] = []
  const explain: string[] = []
  const estimateRows: string[][] = []
  const estimateValues: (number | null)[][] = []
  const limitRows: string[][] = []
  const limitValues: (number | null)[][] = []
  const testRows: string[][] = []

  for (const row of result.rows) {
    const points = row.rows.length
    const title = t(results.ccTitle, { chart: chartName, name: row.name })
    if (row.n === 0 || points === 0) {
      explain.push(t(results.ccExplainNoData, { name: row.name }))
      continue
    }
    const stageName = (k: number) => row.stages[k].name ?? t(results.ccAll)

    // Estimates, stage by stage.
    const meanDecimals = family === 'attributes' ? decimalsFor(result.chart as ControlStatistic, row) : row.decimals + 2
    row.stages.forEach((stage, k) => {
      const end = row.stages[k + 1]?.start ?? points
      const isKnown = (list: (number | null)[]) => (list.length > 1 ? list[k] : list[0]) != null
      const mark = (text: string, given: boolean) => (given && text !== '*' ? t(results.ccHistorical, { value: text }) : text)
      const mean = mark(formatStatistic(stage.mean, 'Mean', meanDecimals - 2, regional), isKnown(result.historical.mean))
      const cells = [row.name, stageName(k), String(end - stage.start), mean]
      const values: (number | null)[] = [null, null, end - stage.start, stage.mean]
      if (family !== 'attributes') {
        cells.push(mark(formatStatistic(stage.sigma, 'Mean', row.decimals, regional), isKnown(result.historical.sigma)))
        values.push(stage.sigma)
      }
      estimateRows.push(cells)
      estimateValues.push(values)
    })

    const panels: ControlPanel[] = []
    for (const panel of row.panels) {
      const decimals = decimalsFor(panel.statistic, row)
      const write = (value: number | null) => (value === null ? '*' : formatTick(value, decimals, regional.decimal))
      const panelName = t(PANEL_NAME[panel.statistic])
      // The limits table: each stage's center line and limits (a range when subgroup sizes vary).
      row.stages.forEach((stage, k) => {
        const end = row.stages[k + 1]?.start ?? points
        const cells = [panel.lcl, panel.center, panel.ucl].map((list) => spanOf(list, stage.start, end, write, t))
        limitRows.push([row.name, capitalized(panelName), stageName(k), ...cells.map((cell) => cell.shown)])
        limitValues.push([null, null, null, ...cells.map((cell) => cell.value)])
      })
      for (const { test, points: failing } of panel.tests) {
        const list = failing.map((i) => (row.labels ? row.labels[i] || '*' : String(i + 1))).join(regional.decimal === ',' ? '; ' : ', ')
        testRows.push([row.name, capitalized(panelName), t(ui.ccTestNumber, { test: String(test) }), t(TEST_TEXT[test]), list || t(results.ccNone)])
      }
      const drawn = drawnPanel(panel, row, family, regional, t)
      panels.push(drawn.panel)
      if (drawn.reading) explain.push(drawn.reading)
    }

    // How the limits were built.
    const stage = row.stages[0]
    const mean = formatStatistic(stage.mean, 'Mean', meanDecimals - 2, regional)
    const sigma = formatStatistic(stage.sigma, 'Mean', row.decimals, regional)
    if (row.stages.length === 1) {
      if (family === 'subgroups') {
        const method = result.sigma === 'sbar' ? results.ccMethodSbar : result.sigma === 'pooled' ? results.ccMethodPooled : results.ccMethodRbar
        explain.push(t(results.ccExplainVariables, { mean, sigma, method: t(method) }))
      } else if (family === 'individuals') explain.push(t(results.ccExplainIndividuals, { mean, sigma }))
      else explain.push(t({ p: results.ccExplainP, np: results.ccExplainNP, c: results.ccExplainC, u: results.ccExplainU }[result.chart as 'p' | 'np' | 'c' | 'u'], { rate: mean }))
    } else {
      explain.push(t(results.ccExplainStages, { count: String(row.stages.length), names: row.stages.map((_, k) => stageName(k)).join(', ') }))
    }
    if (row.sizes && family !== 'individuals' && result.chart !== 'c') {
      const sizes = row.sizes.filter((size): size is number => size !== null && size > 0)
      if (new Set(sizes).size > 1) explain.push(t(results.ccExplainUnequal))
    }
    if (row.missing === 1) explain.push(t(results.explainMissingOne))
    else if (row.missing > 1) explain.push(t(results.explainMissing, { missing: String(row.missing) }))

    const drawings = controlChartPanels({
      title,
      label: t(results.ccLabel, {
        title,
        n: String(points),
        center: panels[0].labels.center ?? '*',
        lcl: panels[0].labels.lcl ?? '*',
        ucl: panels[0].labels.ucl ?? '*',
        fails: String(failingPoints(row)),
      }),
      xTitle: t(family === 'individuals' ? results.ccObservation : results.ccSample),
      panels,
      stages: staged ? row.stages.map((s, k) => ({ start: s.start, name: stageName(k) })) : [],
      xLabels: row.labels,
      decimal: regional.decimal,
    })
    graphs.push({
      title,
      drawing: stackDrawings(drawings, title)!,
      parts: drawings.length > 1 ? drawings : [],
      key: [t(results.ccKey), staged ? t(results.ccKeyStages) : ''].filter(Boolean).join(' '),
    })
  }
  if (known) explain.push(t(results.ccExplainKnown))
  if (graphs.length > 0) explain.push(t(results.ccExplainSpec))

  const meanHead =
    family === 'attributes'
      ? t(result.chart === 'p' || result.chart === 'np' ? results.ccProportion : result.chart === 'c' ? results.ccMeanCount : results.ccMeanPerUnit)
      : t(results.statMean)
  const estimateHead = [t(results.analysisVariable), t(results.ccStage), t(results.ccPoints), meanHead, ...(family === 'attributes' ? [] : [t(results.ccSigmaWithin)])]
  const tables: ViewTable[] = [
    {
      caption: t(results.ccEstimates),
      table: textTable(estimateHead, estimateRows, estimateHead.map((_, i) => i >= 2), estimateValues),
      titles: [undefined, undefined, undefined, undefined, t(results.ccSigmaWithinTitle)],
    },
    {
      caption: t(results.ccLimits),
      table: textTable([t(results.analysisVariable), t(results.ccChart), t(results.ccStage), t(results.ccLclHead), t(results.ccCenterHead), t(results.ccUclHead)], limitRows, [false, false, false, true, true, true], limitValues),
    },
  ]
  if (testRows.length > 0) {
    tables.push({
      caption: t(results.ccTests),
      table: textTable([t(results.analysisVariable), t(results.ccChart), t(results.ccTest), t(results.ccLooksFor), t(results.ccFailedAt)], testRows, [false, false, false, false, false]),
    })
  }

  const glossary: ResultView['glossary'] = [
    { term: t(results.ccGlossaryCenterTerm), text: t(results.ccGlossaryCenter) },
    { term: t(results.ccGlossaryLimitsTerm), text: t(results.ccGlossaryLimits) },
    { term: t(results.ccGlossarySpecialTerm), text: t(results.ccGlossarySpecial) },
    { term: t(results.ccGlossaryTestsTerm), text: t(results.ccGlossaryTests) },
  ]
  if (family !== 'attributes') glossary.push({ term: t(results.ccSigmaWithin), text: t(results.ccGlossarySigma) })
  if (family === 'subgroups') glossary.push({ term: t(results.ccGlossarySubgroupTerm), text: t(results.ccGlossarySubgroup) })
  if (family === 'individuals') glossary.push({ term: t(results.ccYMR), text: t(results.ccGlossaryMovingRange) })
  if (staged) glossary.push({ term: t(results.ccStage), text: t(results.ccGlossaryStage) })
  return { tables, graphs, explain, glossary }
}
