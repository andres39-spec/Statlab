// @vitest-environment node
//
// The differential check for the report writers' Rust (crates/statlab-report/src/writers, R6): the
// report's items and document, its HTML, Markdown and PDF, the notebook, the ZIP and the bundle of
// every download are made by v1's TypeScript and by the Rust from the same inputs, and must be the
// same, byte for byte: the Help › Examples projects in both languages, and seeded random projects,
// entries, notes, project details, report settings and documents, with text full of quotes, <&>,
// backslashes, Markdown marks, emoji, right-to-left scripts, accents written in pieces and the
// characters the PDF's fonts lack. The Rust takes each analysis's result view as input, as computed
// here by v1's `resultView` (sometimes with its text changed, through the same view on both sides).
//
// The differences written in the Rust's notes: text cut in the middle of an emoji keeps a lone
// surrogate in JavaScript and becomes U+FFFD in Rust (compared after the same replacement); dates are
// read only in ISO 8601; and the local time is a fixed offset from UTC, given to the Rust, so the
// tests run in UTC and in a zone without summer time.
process.env.TZ = 'UTC'

import { describe, expect, it, vi } from 'vitest'
import type { AnalysisResult } from '../analyses/types'
import type { ResultView } from '../analyses/view'
import { resultView } from '../analyses/view'
import { stackDrawings, type Drawing } from '../charts/shapes'
import { int, pick, randomWorksheet, REGIONALS, typedText } from '../data/differentialInputs'
import { createRandom, type Random } from '../data/random'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { exampleRegional } from '../examples/build'
import type { Lang } from '../i18n/i18n'
import { PROJECTS, RESULTS, SEED } from '../node/differentialProjects'
import { differences } from '../node/rustData'
import { runReport } from '../node/rustReport'
import type { OutputEntry } from '../output/entries'
import { reportBundle, reportZip } from './bundle'
import { buildReport, fileSlug, reportItems, toggle, type Block, type ReportDoc, type ReportInput, type TableData } from './document'
import { reportHtml } from './html'
import { reportMarkdown } from './markdown'
import { notebook, type NotebookResult } from './notebook'
import { reportPdf, winAnsi } from './pdf'
import type { ReportSettings } from './settings'
import { zip } from './zip'

// The views both sides use: v1's own, or one given here for a result (with its text changed).
const hooks = vi.hoisted(() => ({ views: new Map<unknown, unknown>() }))
vi.mock('../analyses/view', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../analyses/view')>()
  return {
    ...actual,
    resultView: (result: AnalysisResult, regional: Regional, lang: Lang) => (hooks.views.get(result) as ResultView | undefined) ?? actual.resultView(result, regional, lang),
  }
})

const LONE_SURROGATE = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/g

/** As JSON gives it, with lone surrogates as U+FFFD, as Rust's strings hold them. */
function wellFormed(value: unknown): unknown {
  if (typeof value === 'string') return value.replace(LONE_SURROGATE, '�')
  if (Array.isArray(value)) return value.map(wellFormed)
  if (value !== null && typeof value === 'object') return Object.fromEntries(Object.entries(value).filter(([, item]) => item !== undefined).map(([key, item]) => [key, wellFormed(item)]))
  return value
}

const expectSame = (typescript: unknown, rust: unknown, label: string) => {
  const found = differences(wellFormed(JSON.parse(JSON.stringify(typescript ?? null))), rust)
  if (found.length > 0) throw new Error(`${label}\n${found.slice(0, 8).join('\n')}`)
}

/** Text as the Rust gives it back, or the first place two long texts part. */
function expectText(typescript: string, rust: unknown, label: string) {
  const expected = wellFormed(typescript) as string
  if (expected === rust) return
  const actual = String(rust)
  let at = 0
  while (at < expected.length && expected[at] === actual[at]) at++
  throw new Error(`${label}: they part at ${at}\nv1:   ${JSON.stringify(expected.slice(Math.max(0, at - 80), at + 80))}\nRust: ${JSON.stringify(actual.slice(Math.max(0, at - 80), at + 80))}`)
}

const base64 = (bytes: Uint8Array) => Buffer.from(bytes).toString('base64')

function expectBytes(typescript: Uint8Array, rust: unknown, label: string) {
  if (base64(typescript) === rust) return
  expectText(Buffer.from(typescript).toString('latin1'), Buffer.from(String(rust), 'base64').toString('latin1'), label)
}

// ---- Random text ------------------------------------------------------------------------------

const PIECES = [
  'Bore', 'diameter', 'Línea 3', 'año', 'ñandú', 'Ünïcödé', 'é', 'ñ', 'ą́', 'ệ', 'ő', 'ł', 'Œuvre', 'Ÿ', '€', '™', '…', '“quoted”', '‘single’',
  '"', "'", '<', '>', '&', '&amp;', '\\', '\\\\', '`', '```', '*', '_', '[', ']', '(', ')', '|', '~', '#', '# ', '## ', '- ', '+ ', '1. ', '2) ', '=', '---', '{name}', '$&', '$1', "$'", '$$',
  ' ', '  ', '\t', '\n', '\n\n', '\n \n', '\r\n', ' ', ' ', ' ', ' ', '​', '﻿', '­', '\u0085',
  '😀', '👍🏽', '🇪🇸', '𝔘', 'שלום', 'مرحبا', 'آ', 'آ', '中文', '한국어', '각', 'Ω', 'Ω', 'Å', 'K', 'ﬁ', 'ﬀ',
  '−', '≥', '≤', '≠', '≈', '→', '←', '√', '∞', 'μ', 'µ', 'σ', 'Σ', 'α', 'β', 'Δ', '✓', '✔', '✗', '°', '±', '×', '÷', 'ß', 'ẞ', '\u0000', '\u001f', '\u007f', '\u0090',
  'x'.repeat(120), 'W'.repeat(70), 'https://statlab.cc/learn/', 'Cpk = 1.33', '20,05', '0.0001', '1e-7',
]

function tricky(random: Random, length = int(random, 0, 8)): string {
  return Array.from({ length }, () => (random.next() < 0.2 ? typedText(random) : pick(random, PIECES))).join(pick(random, ['', ' ', ' ', '\n']))
}

const plain = (random: Random) => tricky(random).replace(/[{}]/g, '')

// ---- Unicode, WinAnsi, file names and dates -------------------------------------------------------

const MARKS = ['̀', '́', '̂', '̃', '̈', '̊', '̣', '̧', '̨', '̛', '̴', 'ͅ', '̈́', '̀', 'ְ', 'ּ', 'ً', 'ٓ', 'ٔ', '़', 'ା', 'ୖ', 'ཱ', 'ི', 'ྀ', '〪', '゙', 'ᅡ', 'ᆨ', 'ཱི', '᷎', '⃒']
const BASES = ['a', 'A', 'e', 'o', 'u', 'U', 's', 'ı', 'ö', 'ạ', 'ş', 'Ω', 'α', 'ι', 'ϒ', 'ا', 'و', 'י', 'क', 'ଇ', 'ୋ', 'ཀ', 'か', 'ᄀ', '가', '각', 'ㄱ', '😀', ' ', '̀']

function combining(random: Random): string {
  return Array.from({ length: int(random, 1, 10) }, () => (random.next() < 0.6 ? pick(random, MARKS) : pick(random, BASES))).join('')
}

describe('the text helpers', () => {
  it('normalize as JavaScript does (NFC and NFD), every code point and random sequences of marks', () => {
    const texts: string[] = []
    for (let cp = 0; cp <= 0x10ffff; cp++) if (cp < 0xd800 || cp > 0xdfff) texts.push(String.fromCodePoint(cp))
    const random = createRandom(SEED)
    for (let i = 0; i < 20000; i++) texts.push(combining(random))
    for (let start = 0; start < texts.length; start += 50000) {
      const batch = texts.slice(start, start + 50000)
      const rust = runReport('report.normalize', { texts: batch }) as { nfc: string[]; nfd: string[] }
      batch.forEach((text, i) => {
        if (rust.nfc[i] !== text.normalize('NFC') || rust.nfd[i] !== text.normalize('NFD')) {
          throw new Error(`${JSON.stringify(text)}: ${JSON.stringify([rust.nfc[i], rust.nfd[i]])} ≠ ${JSON.stringify([text.normalize('NFC'), text.normalize('NFD')])}`)
        }
      })
    }
  }, 120_000)

  it('write the same WinAnsi codes and file names, for every character and random text', () => {
    const texts: string[] = []
    for (let cp = 0; cp <= 0x10ffff; cp += cp < 0x3000 ? 1 : 7) if (cp < 0xd800 || cp > 0xdfff) texts.push(String.fromCodePoint(cp))
    const random = createRandom(SEED + 1)
    for (let i = 0; i < 5000; i++) texts.push(random.next() < 0.5 ? tricky(random) : combining(random))
    expectSame(texts.map(winAnsi), runReport('report.winAnsi', { texts }), 'winAnsi')
    expectSame(texts.map(fileSlug), runReport('report.fileSlug', { texts }), 'fileSlug')
  }, 60_000)

  it('write dates as Intl.DateTimeFormat does, in English and Spanish', () => {
    const random = createRandom(SEED + 2)
    const times = Array.from({ length: 3000 }, (_, i) =>
      i % 3 === 0 ? Math.round((random.next() - 0.5) * 2 * 8.64e15) : i % 3 === 1 ? Date.UTC(int(random, -3000, 12000), int(random, 0, 11), int(random, 1, 31), int(random, 0, 23), int(random, 0, 59)) : Date.UTC(2026, 0, 1) + int(random, 0, 366 * 24 * 60) * 60_000,
    )
    const styles = { 'medium-short': { dateStyle: 'medium', timeStyle: 'short' }, long: { dateStyle: 'long' }, 'long-short': { dateStyle: 'long', timeStyle: 'short' } } as const
    for (const [zone, offset] of [['UTC', 0], ['+05:30', 330], ['-03:00', -180], ['+14:00', 840]] as const) {
      for (const lang of ['en', 'es'] as Lang[]) {
        for (const [style, options] of Object.entries(styles)) {
          const valid = times.filter((time) => Math.abs(time + offset * 60_000) <= 8.64e15)
          const format = new Intl.DateTimeFormat(lang, { ...options, timeZone: zone })
          expectSame(valid.map((time) => format.format(time)), runReport('report.dateFormat', { times: valid, lang, style, timeZoneOffset: offset }), `${zone} ${lang} ${style}`)
        }
      }
    }
  })
})

// ---- Report inputs --------------------------------------------------------------------------------

interface Case {
  input: ReportInput
  settings: ReportSettings
  /** Each entry's view, for the Rust. */
  views: (ResultView | null)[]
  links: Record<string, { path: string; title: string }>
  label: string
}

const TOOLS = ['stat.basic.descriptive', 'graph.histogram', 'stat.quality.capability', 'stat.control.xbar-r', 'graph.boxplot', 'stat.quality.pareto']

/** A view with some of its text changed, its pieces dropped or repeated, and tables made wide or long. */
function changedView(view: ResultView, random: Random): ResultView {
  const copy = structuredClone(view)
  const text = (old: string) => (random.next() < 0.3 ? tricky(random) : old)
  for (const table of copy.tables) {
    if (random.next() < 0.3) table.caption = pick(random, [undefined, '', tricky(random)])
    table.table.head = table.table.head.map(text)
    table.table.rows = table.table.rows.map((row) => row.map(text))
    if (random.next() < 0.15) table.table.rows = Array.from({ length: int(random, 40, 140) }, (_, i) => table.table.rows[i % Math.max(1, table.table.rows.length)] ?? ['x'])
    if (random.next() < 0.15) {
      const extra = int(random, 5, 30)
      table.table.head = [...table.table.head, ...Array.from({ length: extra }, () => tricky(random, 2))]
      table.table.rows = table.table.rows.map((row) => [...row, ...Array.from({ length: int(random, 0, extra) }, () => tricky(random, 1))])
      table.table.numeric = [...table.table.numeric, ...Array.from({ length: int(random, 0, extra) }, () => random.next() < 0.5)]
    }
  }
  for (const graph of copy.graphs) {
    graph.title = text(graph.title)
    if (random.next() < 0.3) graph.key = pick(random, [undefined, '', tricky(random)])
    graph.drawing.label = text(graph.drawing.label)
    for (const shape of graph.drawing.shapes) if (shape.kind === 'text') shape.text = text(shape.text)
  }
  copy.explain = copy.explain.map(text)
  if (random.next() < 0.1) copy.tables = []
  if (random.next() < 0.1) copy.graphs = []
  if (random.next() < 0.1) copy.explain = []
  if (random.next() < 0.1) copy.graphs = [...copy.graphs, ...copy.graphs]
  if (random.next() < 0.1) copy.tables = [...copy.tables, ...copy.tables]
  return copy
}

/** The case's views, given to v1's report through `resultView` and to the Rust as input. */
function viewsFor(entries: readonly OutputEntry[], regional: Regional, lang: Lang, random?: Random): (ResultView | null)[] {
  hooks.views.clear()
  return entries.map((entry) => {
    if (entry.kind !== 'analysis' || entry.status.state !== 'done') return null
    const result = entry.status.result
    if (!hooks.views.has(result)) {
      const view = resultView(result, regional, lang)
      hooks.views.set(result, random && random.next() < 0.5 ? changedView(view, random) : view)
    }
    return hooks.views.get(result) as ResultView
  })
}

const rustInput = (c: Case) => ({
  info: c.input.info,
  entries: c.input.entries,
  worksheet: c.input.worksheet,
  author: c.input.author,
  fileName: c.input.fileName,
  regional: c.input.regional,
  lang: c.input.lang,
  now: c.input.now.getTime(),
  timeZoneOffset: -c.input.now.getTimezoneOffset(),
  learnLinks: c.links,
  views: c.views,
})

function exampleCases(): Case[] {
  const cases: Case[] = []
  PROJECTS.forEach((project, index) => {
    for (const lang of ['en', 'es'] as Lang[]) {
      const regional = exampleRegional(index % 2 === 0 ? 'en' : 'es')
      const links = { 'stat.basic.descriptive': { path: '/learn/descriptive-statistics/', title: 'Descriptive statistics' } }
      const input: ReportInput = {
        info: project.info,
        entries: project.output,
        worksheet: project.worksheet,
        author: 'Ana',
        fileName: `${project.info.title}.statlab`,
        regional,
        lang,
        now: new Date(Date.UTC(2026, 11, 7, 9, 30)),
        learnLink: (tool) => links[tool as keyof typeof links],
      }
      for (const settings of [project.report, { toggled: [], paper: 'auto' as const }]) {
        cases.push({ input, settings, views: [], links, label: `${project.info.title} (${lang}, ${settings.toggled.join(',')})` })
      }
    }
  })
  return cases
}

const ISO = (random: Random) =>
  pick(random, [
    new Date(Date.UTC(int(random, 1900, 2100), int(random, 0, 11), int(random, 1, 28), int(random, 0, 23), int(random, 0, 59), int(random, 0, 59))).toISOString(),
    new Date(Date.UTC(2026, 11, int(random, 1, 31), int(random, 0, 23), int(random, 0, 59))).toISOString(),
    '2026-12-07',
    '',
    'yesterday',
    '+010000-01-01T00:00:00.000Z',
  ])

function randomEntry(random: Random, index: number): OutputEntry {
  const id = random.next() < 0.1 ? `e${int(random, 0, 2)}` : `e-${index}-${int(random, 0, 9999)}`
  const base = { id, createdAt: ISO(random), ...(random.next() < 0.7 ? { author: pick(random, ['Ana', ' Luis ', '', 'Ana', tricky(random, 2)]) } : {}) }
  const kind = random.next()
  if (kind < 0.45) {
    const result = pick(random, RESULTS)
    const state = random.next() < 0.9 ? { state: 'done' as const, result } : { state: 'failed' as const, reason: 'python' as const, message: 'boom' }
    return {
      ...base,
      kind: 'analysis',
      analysis: pick(random, TOOLS) as never,
      title: { en: random.next() < 0.5 ? 'Descriptive statistics' : plain(random), es: plain(random) },
      code: random.next() < 0.5 ? `import numpy as np\nvalues = [1, 2]\nresult = {"n": ${int(random, 0, 9)}}\n` : tricky(random, int(random, 0, 30)),
      fileName: 'analysis.py',
      status: state,
      ...(random.next() < 0.3 ? { updatedAt: ISO(random) } : {}),
    }
  }
  if (kind < 0.7) return { ...base, kind: 'note', text: tricky(random, int(random, 0, 20)) }
  if (kind < 0.95) {
    return {
      ...base,
      kind: 'message',
      title: { en: plain(random), es: plain(random) },
      text: { en: `${plain(random)} {name} {formula}`, es: `${plain(random)} {formula} {name}` },
      ...(random.next() < 0.7 ? { vars: { name: plain(random), formula: plain(random) } } : {}),
      tone: 'info',
      ...(random.next() < 0.3 ? { transient: random.next() < 0.7 } : {}),
    }
  }
  return { ...base, kind: 'planned', leaf: { kind: 'leaf', id: 'xbar-r', label: { en: 'Xbar-R', es: 'Xbar-R' }, phase: 'P2' }, trail: [] } as OutputEntry
}

function randomWorksheetFor(random: Random): Worksheet {
  const kind = random.next()
  if (kind < 0.1) return { columns: [] }
  if (kind < 0.2) {
    const columns = int(random, 1, 4)
    const rows = int(random, 300, 700)
    return { columns: Array.from({ length: columns }, (_, c) => ({ name: c === 0 ? tricky(random, 1) : `X${c}`, type: 'numeric' as const, values: Array.from({ length: rows }, (_, r) => r * 0.5 - c) })) }
  }
  if (kind < 0.3) return { columns: Array.from({ length: int(random, 12, 40) }, (_, c) => ({ name: `Column ${c}`, type: 'numeric' as const, values: [c, c * 1.5, null] })) }
  return randomWorksheet(random)
}

function randomCase(random: Random, index: number): Case {
  const entries = Array.from({ length: int(random, 0, 8) }, (_, i) => randomEntry(random, i))
  const lang = pick(random, ['en', 'es'] as Lang[])
  const regional = pick(random, REGIONALS)
  const links: Case['links'] = {}
  for (const tool of TOOLS) if (random.next() < 0.6) links[tool] = { path: pick(random, ['/learn/a/', '/learn/año (2)/', '/learn/x y\\z/']), title: plain(random) || 'Learn' }
  const input: ReportInput = {
    info: { title: random.next() < 0.2 ? pick(random, ['', '  ']) : tricky(random, int(random, 1, 4)), description: random.next() < 0.3 ? '' : tricky(random, int(random, 0, 25)) },
    entries,
    worksheet: randomWorksheetFor(random),
    author: pick(random, ['', 'Ana', ' Ana ', 'Luis', tricky(random, 2)]),
    fileName: pick(random, [null, '', 'bore.statlab', `${plain(random)}.statlab`]),
    regional,
    lang,
    now: new Date(pick(random, [Date.UTC(2026, 11, 7, 23, 59, 59), Date.UTC(int(random, 1970, 2200), int(random, 0, 11), int(random, 1, 28), int(random, 0, 23), int(random, 0, 59)), -1e12])),
    learnLink: (tool) => links[tool],
  }
  const views = viewsFor(entries, regional, lang, random)
  const items = reportItems(input)
  const keys = items.flatMap((item) => [item.key, ...(item.children ?? []).map((child) => child.key)])
  const toggled = keys.filter(() => random.next() < 0.3)
  if (random.next() < 0.2) toggled.push('nothing', 'e0#code')
  return { input, settings: { toggled, paper: pick(random, ['auto', 'letter', 'a4'] as const) }, views, links, label: `random case ${index}` }
}

// ---- The report ---------------------------------------------------------------------------------

async function checkCase(c: Case, random: Random) {
  const { input, settings, label } = c
  const rust = rustInput(c)
  expectSame(reportItems(input), runReport('report.items', { input: rust }), `${label}: items`)
  const doc = buildReport(input, settings)
  expectSame(doc, runReport('report.build', { input: rust, settings }), `${label}: document`)
  const items = reportItems(input)
  const key = pick(random, [...items.map((item) => item.key), 'cover', 'missing'])
  expectSame(toggle(settings, key, items), runReport('report.toggle', { settings, key, items: wellFormed(items) }), `${label}: toggle`)
  await checkWriters(doc, label, input.now)
  const paper = pick(random, ['letter', 'a4'] as const)
  const project = random.next() < 0.5 ? { name: `${fileSlug(input.info.title)}.statlab`, data: new TextEncoder().encode(tricky(random)) } : undefined
  const options = { paper, project: project && { name: project.name, data: base64(project.data) } }
  const files = await reportBundle(input, settings, { paper, project })
  expectSame(files.map((file) => ({ name: file.name, data: base64(file.data) })), runReport('report.bundle', { input: rust, settings, ...options }), `${label}: bundle`)
  expectBytes(await reportZip(input, settings, { paper, project }), runReport('report.reportZip', { input: rust, settings, ...options }), `${label}: ZIP`)
}

async function checkWriters(doc: ReportDoc, label: string, now: Date) {
  for (const paper of ['letter', 'a4'] as const) {
    expectText(reportHtml(doc, paper), runReport('report.html', { doc, paper }), `${label}: HTML on ${paper}`)
    expectBytes(reportPdf(doc, paper, now), runReport('report.pdf', { doc, paper, now: now.getTime() }), `${label}: PDF on ${paper}`)
  }
  expectText(reportHtml(doc, 'a4', 'Nothing is ticked <yet>.'), runReport('report.html', { doc, paper: 'a4', empty: 'Nothing is ticked <yet>.' }), `${label}: empty HTML`)
  for (const images of ['inline', 'files', 'labels'] as const) {
    expectText(reportMarkdown(doc, images), runReport('report.markdown', { doc, images }), `${label}: Markdown with ${images}`)
  }
}

describe('the report', () => {
  it('is the same for every example project, in both languages', async () => {
    const random = createRandom(SEED + 3)
    for (const c of exampleCases()) {
      c.views = viewsFor(c.input.entries, c.input.regional, c.input.lang)
      await checkCase(c, random)
    }
  }, 300_000)

  it('is the same for random projects, entries, notes, details and settings', async () => {
    const random = createRandom(SEED + 4)
    for (let i = 0; i < 300; i++) await checkCase(randomCase(random, i), random)
  }, 300_000)

  it('is the same in a time zone east of UTC', async () => {
    process.env.TZ = 'Etc/GMT-3'
    try {
      expect(new Date(0).getTimezoneOffset()).toBe(-180)
      const random = createRandom(SEED + 5)
      for (let i = 0; i < 60; i++) {
        const c = randomCase(random, i)
        // Times without an offset are local in JavaScript and UTC in the Rust's ISO reader.
        c.input.entries = c.input.entries.map((entry) => ({ ...entry, createdAt: entry.createdAt === '2026-12-07' ? '2026-12-07T00:00:00Z' : entry.createdAt }))
        c.views = viewsFor(c.input.entries, c.input.regional, c.input.lang, random)
        await checkCase(c, random)
      }
    } finally {
      process.env.TZ = 'UTC'
    }
  }, 300_000)
})

// ---- The writers on their own ---------------------------------------------------------------------

function randomTable(random: Random): TableData {
  const columns = random.next() < 0.03 ? 0 : int(random, 1, random.next() < 0.2 ? 40 : 6)
  const head = Array.from({ length: columns }, () => tricky(random, int(random, 0, 3)))
  const rows = Array.from({ length: random.next() < 0.1 ? int(random, 60, 200) : int(random, 0, 8) }, () =>
    Array.from({ length: random.next() < 0.1 ? int(random, 0, columns + 2) : columns }, () => (random.next() < 0.5 ? String(int(random, -1e6, 1e6) / 1000) : tricky(random, int(random, 0, 3)))),
  )
  return { head, rows, numeric: Array.from({ length: random.next() < 0.1 ? int(random, 0, columns + 1) : columns }, () => random.next() < 0.5), sheet: { columns: [] } }
}

function randomDoc(random: Random, drawings: Drawing[]): ReportDoc {
  const blocks: Block[] = Array.from({ length: int(random, 0, 25) }, (): Block => {
    const kind = random.next()
    if (kind < 0.08) return { kind: 'title', text: tricky(random) }
    if (kind < 0.25) return { kind: 'heading', text: tricky(random, int(random, 0, 12)), level: pick(random, [2, 3] as const) }
    if (kind < 0.35) return { kind: 'meta', text: tricky(random) }
    if (kind < 0.55) return { kind: 'paragraph', text: tricky(random, int(random, 0, 60)) }
    if (kind < 0.7) return { kind: 'table', table: randomTable(random), ...(random.next() < 0.3 ? { note: tricky(random) } : {}) }
    if (kind < 0.85) {
      const drawing = pick(random, drawings)
      const parts = random.next() < 0.3 ? [drawing, pick(random, drawings)] : []
      return { kind: 'drawing', drawing: random.next() < 0.2 ? { ...drawing, label: tricky(random) } : drawing, parts, name: fileSlug(tricky(random)) }
    }
    if (kind < 0.93) return { kind: 'code', text: tricky(random, int(random, 0, 80)), name: 'code' }
    return { kind: 'link', lead: tricky(random, 2), text: tricky(random, int(random, 1, 20)), url: pick(random, ['https://statlab.cc/learn/a/', 'https://statlab.cc/learn/año (2)/', 'https://x.test/a\\b c']) }
  })
  return { title: tricky(random), lang: pick(random, ['en', 'es'] as Lang[]), blocks, footer: tricky(random) }
}

/** Every graph of the examples' views, and the summary plots stacked. */
function exampleDrawings(): Drawing[] {
  const drawings: Drawing[] = []
  for (const result of RESULTS) for (const lang of ['en', 'es'] as Lang[]) for (const graph of resultView(result, exampleRegional(lang), lang).graphs) drawings.push(graph.drawing, ...graph.parts)
  const stacked = stackDrawings(drawings.slice(0, 3), 'Stacked')
  return stacked ? [...drawings, stacked] : drawings
}

describe('the writers', () => {
  it('lay out random documents the same: HTML, Markdown and PDF', async () => {
    hooks.views.clear()
    const random = createRandom(SEED + 6)
    const drawings = exampleDrawings()
    for (let i = 0; i < 300; i++) {
      const doc = randomDoc(random, drawings)
      await checkWriters(doc, `random document ${i}`, new Date(pick(random, [Date.UTC(2026, 11, 7), -1, 8.64e15, int(random, -1e13, 1e13)])))
    }
  }, 300_000)

  it('write the same notebooks', () => {
    const random = createRandom(SEED + 7)
    for (let i = 0; i < 400; i++) {
      const results: NotebookResult[] = Array.from({ length: pick(random, [0, 1, 1, 2, 5]) }, () => ({
        title: tricky(random, int(random, 0, 3)),
        ...(random.next() < 0.6 ? { author: pick(random, ['', 'Ana', tricky(random, 2)]) } : {}),
        when: ISO(random),
        code: pick(random, ['result = 1', 'result = 1\n', '', '\n', 'a\n\nb\n\n', tricky(random, int(random, 0, 30))]),
      }))
      const lang = pick(random, ['en', 'es'] as Lang[])
      const title = pick(random, [undefined, '', tricky(random)])
      expectText(notebook(results, lang, title), runReport('report.notebook', { results, lang, title }), `notebook ${i}`)
    }
  })

  it('write the same ZIP archives', () => {
    const random = createRandom(SEED + 8)
    for (const zone of ['UTC', 'Etc/GMT+5']) {
      process.env.TZ = zone
      try {
        for (let i = 0; i < 100; i++) {
          const files = Array.from({ length: int(random, 0, 6) }, () => ({ name: pick(random, ['report.pdf', 'gráficas/a.svg', 'code/😀.py', tricky(random, 2)]), data: new TextEncoder().encode(tricky(random, int(random, 0, 40))) }))
          const date = new Date(pick(random, [Date.UTC(2026, 11, 3, 14, 30, 11), Date.UTC(1975, 5, 1), Date.UTC(int(random, 1980, 2107), int(random, 0, 11), int(random, 1, 28), int(random, 0, 23), int(random, 0, 59), int(random, 0, 59)), Date.UTC(2300, 0, 1)]))
          const rust = runReport('report.zip', { files: files.map((file) => ({ name: file.name, data: base64(file.data) })), date: date.getTime(), timeZoneOffset: -date.getTimezoneOffset() })
          expectBytes(zip(files, date), rust, `zip ${zone} ${i}`)
        }
      } finally {
        process.env.TZ = 'UTC'
      }
    }
  })
})
