// Graph › Scatterplot, Matrix plot and Bubble plot as views: correlations and least-squares lines in
// tables, the graphs, a reading in words and a glossary.
import { formatTick } from '../charts/axes'
import { matrixDrawing } from '../charts/matrixPlot'
import { scatterDrawing } from '../charts/scatter'
import type { Regional } from '../data/regional'
import type { Lang, Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import { formatStatistic } from './descriptive'
import { shortNumber } from './distributionPlotView'
import type { BubblePlotResult, BubbleStats, LineFit, MatrixPlotResult, ScatterplotResult } from './relationGraphsResult'
import { say, type ResultView, type TableData, type ViewGraph, type ViewTable } from './view'

type Cell = { shown: string; value: number | null }

function table(head: string[], labels: number, rows: { names: string[]; cells: Cell[] }[]): TableData {
  return {
    head,
    rows: rows.map((row) => [...row.names, ...row.cells.map((cell) => cell.shown)]),
    numeric: head.map((_, i) => i >= labels),
    sheet: {
      columns: [
        ...head.slice(0, labels).map((name, i) => ({ name, type: 'text' as const, values: rows.map((row) => row.names[i]) })),
        ...head.slice(labels).map((name, i) => ({ name, type: 'numeric' as const, values: rows.map((row) => row.cells[i]?.value ?? null) })),
      ],
    },
  }
}

const r3 = (r: number | null, regional: Regional): Cell => ({ shown: r === null ? '*' : formatTick(r, 3, regional.decimal), value: r })
/** A coefficient to 5 significant digits, keeping trailing zeros so a column of them lines up. */
function coefficient(value: number | null, regional: Regional): Cell {
  if (value === null) return { shown: '*', value }
  const size = Math.abs(value)
  if (size === 0) return { shown: '0', value }
  if (size < 1e-4 || size >= 1e6) return { shown: shortNumber(value, regional), value }
  return { shown: formatTick(value, Math.max(0, 4 - Math.floor(Math.log10(size))), regional.decimal), value }
}
const percent = (rsq: number | null, regional: Regional): Cell => ({ shown: rsq === null ? '*' : `${formatTick(rsq * 100, 1, regional.decimal)}%`, value: rsq === null ? null : rsq * 100 })

/** How strong a straight-line relationship is, from |r| (0.2 or more). */
function strength(r: number): Localized {
  const a = Math.abs(r)
  return a >= 0.9 ? results.relVeryStrong : a >= 0.7 ? results.relStrong : a >= 0.4 ? results.relModerate : results.relWeak
}

/** “r = 0.957: a very strong positive straight-line relationship” */
function correlationWords(r: number, regional: Regional, lang: Lang): string {
  const t = say(lang)
  const kind = t(strength(r))
  if (Math.abs(r) < 0.2) return t(results.relSentenceNone, { r: formatTick(r, 3, regional.decimal) })
  return t(r > 0 ? results.relSentencePositive : results.relSentenceNegative, { r: formatTick(r, 3, regional.decimal), strength: kind })
}

/** “Ra = 0.18128 + 9.4702 Feed” */
function equation(y: string, x: string, fit: LineFit, regional: Regional): string {
  const b0 = shortNumber(fit.intercept!, regional)
  const sign = fit.slope! < 0 ? '−' : '+'
  return `${y} = ${b0} ${sign} ${shortNumber(Math.abs(fit.slope!), regional)} ${x}`
}

function missingRows(missing: number, t: ReturnType<typeof say>): string[] {
  return missing === 1 ? [t(results.relMissingOne)] : missing > 1 ? [t(results.relMissing, { missing: String(missing) })] : []
}

// ——— Scatterplot ———

export function scatterView(result: ScatterplotResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const linear = result.line === 'linear'
  const grouped = result.groupName !== null
  const head = [t(results.relY), t(results.relX), ...(grouped ? [result.groupName!] : []), t(results.statN), t(results.relR), ...(linear ? [t(results.relIntercept), t(results.relSlope), 'S', t(results.relRsq)] : [])]
  const rows = result.pairs.flatMap((pair) =>
    pair.groups.map((group) => ({
      names: [pair.y.name, pair.x.name, ...(grouped ? [group.group ?? ''] : [])],
      cells: [
        { shown: String(group.x.length), value: group.x.length },
        r3(group.fit.r, regional),
        ...(linear ? [coefficient(group.fit.intercept, regional), coefficient(group.fit.slope, regional), { shown: formatStatistic(group.fit.s, 'Mean', pair.y.decimals, regional), value: group.fit.s }, percent(group.fit.rsq, regional)] : []),
      ],
    })),
  )
  const labels = grouped ? 3 : 2
  const tables: ViewTable[] = [
    {
      caption: t(linear ? results.relFitsCaption : results.relCorrelationCaption),
      table: table(head, labels, rows),
      titles: [...Array(labels).fill(undefined), t(results.relNTitle), t(results.relRTitle), ...(linear ? [undefined, t(results.relSlopeTitle), t(results.relSTitle), t(results.relRsqTitle)] : [])],
    },
  ]

  const graphs: ViewGraph[] = []
  const explain: string[] = []
  for (const pair of result.pairs) {
    const shown = pair.groups.filter((group) => group.x.length > 0)
    const title = grouped ? t(results.scatterTitleBy, { y: pair.y.name, x: pair.x.name, group: result.groupName! }) : t(results.scatterTitle, { y: pair.y.name, x: pair.x.name })
    if (!shown.length) {
      explain.push(t(results.relExplainEmpty, { y: pair.y.name, x: pair.x.name }))
      continue
    }
    const value = (v: number, decimals: number) => formatTick(v, decimals, regional.decimal)
    const only = !grouped ? shown[0] : null
    const subtitle = only && linear && only.fit.slope !== null ? [equation(pair.y.name, pair.x.name, only.fit, regional), `S ${formatStatistic(only.fit.s, 'Mean', pair.y.decimals, regional)}`, only.fit.rsq === null ? '' : `${t(results.relRsq)} ${percent(only.fit.rsq, regional).shown}`].filter(Boolean).join(' · ') : undefined
    const n = shown.reduce((sum, group) => sum + group.x.length, 0)
    const drawing = scatterDrawing({
      title,
      subtitle,
      xTitle: pair.x.name,
      yTitle: pair.y.name,
      label: only && only.fit.r !== null ? t(results.scatterLabel, { title, n: String(n), r: formatTick(only.fit.r, 3, regional.decimal) }) : t(results.scatterLabelNoR, { title, n: String(n) }),
      series: shown.map((group) => ({
        name: group.group,
        x: group.x,
        y: group.y,
        tip: (i) => `${t(results.scatterTip, { x: pair.x.name, xv: value(group.x[i], pair.x.decimals), y: pair.y.name, yv: value(group.y[i], pair.y.decimals) })}${group.group === null ? '' : ` (${group.group})`}`,
        line: linear && group.fit.slope !== null && group.fit.intercept !== null ? { intercept: group.fit.intercept, slope: group.fit.slope, tip: equation(pair.y.name, pair.x.name, group.fit, regional) } : null,
        connect: result.line === 'connect',
      })),
      decimal: regional.decimal,
    })
    const key = [t(results.scatterKey), linear ? t(results.scatterKeyLine) : result.line === 'connect' ? t(results.scatterKeyConnect) : '', grouped ? t(results.scatterKeyGroups, { group: result.groupName! }) : ''].filter(Boolean).join(' ')
    graphs.push({ title, drawing, parts: [], key })

    const sentences: string[] = []
    for (const group of shown) {
      const name = group.group === null ? '' : t(results.relInGroup, { group: group.group })
      const head = t(results.relExplainPoints, { n: String(group.x.length), y: pair.y.name, x: pair.x.name, where: name })
      sentences.push(group.fit.r === null ? `${head} ${t(results.relExplainNoR)}` : `${head} ${correlationWords(group.fit.r, regional, lang)}`)
      if (linear && group.fit.slope !== null && group.fit.intercept !== null) {
        sentences.push(t(results.relExplainLine, { equation: equation(pair.y.name, pair.x.name, group.fit, regional), x: pair.x.name, y: pair.y.name, slope: shortNumber(group.fit.slope, regional) }))
        if (group.fit.rsq !== null && group.fit.s !== null) sentences.push(t(results.relExplainFit, { rsq: percent(group.fit.rsq, regional).shown, y: pair.y.name, s: formatStatistic(group.fit.s, 'Mean', pair.y.decimals, regional) }))
      }
    }
    sentences.push(...missingRows(pair.missing, t))
    explain.push(sentences.join(' '))
  }
  if (graphs.length) explain.push(t(results.relExplainRead))
  return {
    tables,
    graphs,
    explain,
    glossary: [
      { term: t(results.relR), text: t(results.relGlossaryR) },
      ...(linear
        ? [
            { term: t(results.relGlossaryLineTerm), text: t(results.relGlossaryLine) },
            { term: t(results.relRsq), text: t(results.relGlossaryRsq) },
            { term: 'S', text: t(results.relGlossaryS) },
          ]
        : []),
    ],
  }
}

// ——— Matrix plot ———

export function matrixView(result: MatrixPlotResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const names = result.variables.map((v) => v.name)
  const k = names.length
  // The correlations below the diagonal, as a triangle.
  const head = ['', ...names.slice(0, k - 1)]
  const correlationTable: TableData = {
    head,
    rows: names.slice(1).map((name, a) => [name, ...names.slice(0, k - 1).map((_, j) => (j <= a ? r3(result.r[a + 1][j], regional).shown : ''))]),
    numeric: head.map((_, i) => i > 0),
    sheet: {
      columns: [
        { name: t(results.graphVariable), type: 'text', values: names.slice(1) },
        ...names.slice(0, k - 1).map((name, j) => ({ name, type: 'numeric' as const, values: names.slice(1).map((_, a) => (j <= a ? result.r[a + 1][j] : null)) })),
      ],
    },
  }
  const tables: ViewTable[] = [{ caption: t(results.matrixCorrelationCaption), table: correlationTable }]
  const pairs = names.flatMap((_, i) => names.slice(0, i).map((__, j) => ({ i, j, r: result.r[i][j], n: result.n[i][j] })))
  const counts = new Set(pairs.map((p) => p.n))
  if (counts.size > 1) {
    tables.push({
      caption: t(results.matrixNCaption),
      table: {
        head,
        rows: names.slice(1).map((name, a) => [name, ...names.slice(0, k - 1).map((_, j) => (j <= a ? String(result.n[a + 1][j]) : ''))]),
        numeric: head.map((_, i) => i > 0),
        sheet: {
          columns: [
            { name: t(results.graphVariable), type: 'text', values: names.slice(1) },
            ...names.slice(0, k - 1).map((name, j) => ({ name, type: 'numeric' as const, values: names.slice(1).map((_, a) => (j <= a ? result.n[a + 1][j] : null)) })),
          ],
        },
      },
    })
  }

  const title = result.groupName === null ? t(results.matrixTitle, { names: names.join(', ') }) : t(results.matrixTitleBy, { names: names.join(', '), group: result.groupName })
  const value = (i: number, v: number) => formatTick(v, result.variables[i].decimals, regional.decimal)
  const strongest = [...pairs].filter((p) => p.r !== null).sort((a, b) => Math.abs(b.r!) - Math.abs(a.r!))
  const drawing = matrixDrawing({
    title,
    label: t(results.matrixLabel, { title, k: String(k), panels: String((k * (k - 1)) / (result.layout === 'lower' ? 2 : 1)) }),
    names,
    values: result.variables.map((v) => v.values),
    groups: result.groups,
    groupNames: result.groupNames,
    layout: result.layout,
    lines: result.fits ? result.fits.map((row) => row.map((cell) => (cell ? cell.map((fit) => (fit.slope !== null && fit.intercept !== null ? { intercept: fit.intercept, slope: fit.slope } : null)) : null))) : null,
    tip: (i, j, row) =>
      `${t(results.matrixTip, { y: names[i], yv: value(i, result.variables[i].values[row]!), x: names[j], xv: value(j, result.variables[j].values[row]!) })}${result.groups ? ` (${result.groupNames[result.groups[row]]})` : ''}`,
    decimal: regional.decimal,
  })
  const key = [t(results.matrixKey), result.line ? t(results.matrixKeyLine) : '', result.groupName ? t(results.scatterKeyGroups, { group: result.groupName }) : ''].filter(Boolean).join(' ')
  const graphs: ViewGraph[] = [{ title, drawing, parts: [], key }]

  const sentences: string[] = []
  if (strongest.length) {
    const top = strongest[0]
    sentences.push(t(results.matrixExplainTop, { a: names[top.j], b: names[top.i], words: correlationWords(top.r!, regional, lang) }))
    const others = strongest.slice(1).filter((p) => Math.abs(p.r!) >= 0.5).slice(0, 4)
    if (others.length) sentences.push(t(results.matrixExplainOthers, { threshold: formatTick(0.5, 1, regional.decimal), list: others.map((p) => `${names[p.j]} – ${names[p.i]} (r = ${formatTick(p.r!, 2, regional.decimal)})`).join(regional.decimal === ',' ? '; ' : ', ') }))
    const weak = strongest.filter((p) => Math.abs(p.r!) < 0.3).length
    const threshold = formatTick(0.3, 1, regional.decimal)
    if (weak === 1) sentences.push(t(results.matrixExplainWeakOne, { threshold }))
    else if (weak > 1) sentences.push(t(results.matrixExplainWeak, { count: String(weak), threshold }))
  } else sentences.push(t(results.matrixExplainNone))
  const explain = [sentences.join(' '), t(results.matrixExplainRead)]
  return {
    tables,
    graphs,
    explain,
    glossary: [
      { term: t(results.matrixGlossaryTerm), text: t(results.matrixGlossary) },
      { term: t(results.relR), text: t(results.relGlossaryR) },
      ...(result.line ? [{ term: t(results.relGlossaryLineTerm), text: t(results.relGlossaryLine) }] : []),
    ],
  }
}

// ——— Bubble plot ———

export function bubbleView(result: BubblePlotResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const variables: BubbleStats[] = [result.x, result.y, result.size]
  const cell = (value: number | null, decimals: number): Cell => ({ shown: formatStatistic(value, 'Mean', decimals, regional), value })
  const n = result.points.length
  const head = [t(results.graphVariable), t(results.statN), t(results.statMean), t(results.statStDev), t(results.statMinimum), t(results.statMaximum)]
  const tableData = table(
    head,
    1,
    variables.map((v) => ({ names: [v.name], cells: [{ shown: String(n), value: n }, cell(v.mean, v.decimals), cell(v.stdev, v.decimals), cell(v.minimum, v.decimals), cell(v.maximum, v.decimals)] })),
  )
  const value = (v: number, decimals: number) => formatTick(v, decimals, regional.decimal)
  const grouped = result.groupName !== null
  const title = grouped ? t(results.bubbleTitleBy, { y: result.y.name, x: result.x.name, group: result.groupName! }) : t(results.bubbleTitle, { y: result.y.name, x: result.x.name })
  const graphs: ViewGraph[] = []
  const tip = (i: number) => {
    const p = result.points[i]
    const where = [p.label, p.group === null ? null : result.groupNames[p.group]].filter(Boolean).join(', ')
    return `${t(results.bubbleTip, { x: result.x.name, xv: value(p.x, result.x.decimals), y: result.y.name, yv: value(p.y, result.y.decimals), size: result.size.name, sv: value(p.size, result.size.decimals) })}${where ? ` (${where})` : ''}`
  }
  if (n > 0) {
    const sets = grouped ? result.groupNames.map((name, g) => ({ name, indices: result.points.flatMap((p, i) => (p.group === g ? [i] : [])) })) : [{ name: null, indices: result.points.map((_, i) => i) }]
    const drawing = scatterDrawing({
      title,
      subtitle: t(results.bubbleSubtitle, { size: result.size.name }),
      xTitle: result.x.name,
      yTitle: result.y.name,
      label: t(results.bubbleLabel, { title, n: String(n), size: result.size.name }),
      series: sets
        .filter((set) => set.indices.length > 0 || grouped)
        .map((set) => ({
          name: set.name,
          x: set.indices.map((i) => result.points[i].x),
          y: set.indices.map((i) => result.points[i].y),
          sizes: set.indices.map((i) => result.points[i].size),
          labels: set.indices.map((i) => result.points[i].label),
          tip: (k: number) => tip(set.indices[k]),
        })),
      decimal: regional.decimal,
      bubbles: { name: result.size.name, format: (v) => shortNumber(v, regional) },
    })
    graphs.push({ title, drawing, parts: [], key: [t(results.bubbleKey, { x: result.x.name, y: result.y.name, size: result.size.name }), grouped ? t(results.bubbleKeyGroups, { group: result.groupName! }) : ''].filter(Boolean).join(' ') })
  }

  const sentences: string[] = []
  if (n === 0) sentences.push(t(results.bubbleExplainEmpty))
  else {
    sentences.push(t(results.bubbleExplainCount, { n: String(n) }))
    if (result.r !== null) sentences.push(`${t(results.bubbleExplainPosition, { x: result.x.name, y: result.y.name })} ${correlationWords(result.r, regional, lang)}`)
    const byLabel = (i: number) => result.points[i].label ?? t(results.bubbleRow, { x: value(result.points[i].x, result.x.decimals), y: value(result.points[i].y, result.y.decimals) })
    let big = 0
    let small = 0
    result.points.forEach((p, i) => {
      if (p.size > result.points[big].size) big = i
      if (p.size < result.points[small].size) small = i
    })
    if (big !== small) {
      sentences.push(
        t(results.bubbleExplainSizes, {
          big: byLabel(big),
          bigSize: value(result.points[big].size, result.size.decimals),
          small: byLabel(small),
          smallSize: value(result.points[small].size, result.size.decimals),
          size: result.size.name,
        }),
      )
    }
  }
  sentences.push(...missingRows(result.missing, t))
  if (result.negative === 1) sentences.push(t(results.bubbleExplainNegativeOne))
  else if (result.negative > 1) sentences.push(t(results.bubbleExplainNegative, { count: String(result.negative) }))
  const explain = [sentences.join(' ')]
  if (n > 0) explain.push(t(results.bubbleExplainRead))
  return {
    tables: [{ caption: t(results.bubbleCaption), table: tableData, titles: [undefined, t(results.statNTitle), undefined, t(results.statStDevTitle)] }],
    graphs,
    explain,
    glossary: [
      { term: t(results.bubbleGlossaryTerm), text: t(results.bubbleGlossary) },
      { term: t(results.relR), text: t(results.relGlossaryR) },
    ],
  }
}
