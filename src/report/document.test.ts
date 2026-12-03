import { describe, expect, it } from 'vitest'
import type { DescriptiveResult } from '../analyses/descriptive'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { OutputEntry } from '../output/entries'
import { buildReport, DATA_MAX_ROWS, fileSlug, isIncluded, reportItems, toggle, type ReportInput } from './document'
import { DEFAULT_REPORT } from './settings'

const POINT: Regional = { decimal: '.', dateOrder: 'mdy' }
const COMMA: Regional = { decimal: ',', dateOrder: 'dmy' }

const stats = (mean: number) => ({ N: 5, 'N*': 0, Mean: mean, 'SE Mean': 0.0086, StDev: 0.0192, Minimum: 20, Q1: 20.005, Median: 20.02, Q3: 20.04, Maximum: 20.05 })
const result: DescriptiveResult = { kind: 'descriptive', rows: [{ name: 'Bore', decimals: 2, stats: stats(20.022) }] }
const at = '2026-12-02T15:30:00.000Z'
const title = { en: 'Descriptive statistics', es: 'Estadísticas descriptivas' }
const analysis = (id: string, status: Extract<OutputEntry, { kind: 'analysis' }>['status']): OutputEntry => ({
  id,
  createdAt: at,
  author: 'Ana',
  kind: 'analysis',
  analysis: 'stat.basic.descriptive',
  title,
  code: 'import numpy as np\nresult = {}',
  fileName: 'descriptive.py',
  status,
})

const entries: OutputEntry[] = [
  { id: 'm1', createdAt: at, kind: 'message', title: { en: 'Import', es: 'Importar' }, text: { en: 'Imported {name}.', es: 'Se importó {name}.' }, vars: { name: 'bore.csv' }, tone: 'info' },
  { id: 'm2', createdAt: at, kind: 'message', title: { en: 'Save', es: 'Guardar' }, text: { en: 'Saved.', es: 'Guardado.' }, tone: 'info', transient: true },
  analysis('a1', { state: 'done', result }),
  analysis('a2', { state: 'failed', reason: 'python', message: 'boom' }),
  { id: 'n1', createdAt: at, author: 'Luis', kind: 'note', text: 'Bore is centred.\n\nCheck the gauge next week.' },
  { id: 'p1', createdAt: at, kind: 'planned', leaf: { kind: 'leaf', id: 'xbar-r', label: { en: 'Xbar-R', es: 'Xbar-R' }, phase: 'P1' }, trail: [] },
]

const worksheet: Worksheet = { columns: [{ name: 'Bore', type: 'numeric', values: [20.01, 20.03, 20.02, 20.05, 20] }] }

const input = (extra: Partial<ReportInput> = {}): ReportInput => ({
  info: { title: 'Bore study', description: 'Line 4 bores.\n\nGoal: Cpk ≥ 1.33.' },
  entries,
  worksheet,
  author: 'Ana',
  fileName: 'bore.statlab',
  regional: POINT,
  lang: 'en',
  now: new Date('2026-12-03T12:00:00Z'),
  learnLink: (tool) => (tool === 'stat.basic.descriptive' ? { path: '/learn/descriptive-statistics/', title: 'Descriptive statistics' } : undefined),
  ...extra,
})

describe('the report', () => {
  it('offers the cover, the data, finished analyses with their parts, notes and saved messages', () => {
    const items = reportItems(input())
    expect(items.map((item) => [item.key, item.label, item.defaultOn])).toEqual([
      ['cover', 'Cover: title, description and authors', true],
      ['data', 'Data (1 column, 5 rows)', true],
      ['m1', 'Import: Imported bore.csv.', false],
      ['a1', 'Descriptive statistics', true],
      ['n1', 'Note: Bore is centred. Check the gauge next week.', true],
    ])
    expect(items[3].children?.map((child) => [child.key, child.defaultOn])).toEqual([
      ['a1#table', true],
      ['a1#graph', true],
      ['a1#explain', true],
      ['a1#code', false],
    ])
  })

  it('leaves large data out unless asked', () => {
    const big: Worksheet = { columns: Array.from({ length: 4 }, (_, i) => ({ name: `X${i}`, type: 'numeric' as const, values: Array.from({ length: 300 }, (_, r) => r) })) }
    const data = reportItems(input({ worksheet: big })).find((item) => item.key === 'data')!
    expect(data.defaultOn).toBe(false)
    const settings = toggle(DEFAULT_REPORT, 'data', reportItems(input({ worksheet: big })))
    expect(isIncluded(data, settings)).toBe(true)
    const long = input({ worksheet: { columns: [{ ...big.columns[0], values: Array.from({ length: 700 }, (_, r) => r) }] } })
    expect(reportItems(long).find((item) => item.key === 'data')?.defaultOn).toBe(true)
    const doc = buildReport(long, DEFAULT_REPORT)
    const table = doc.blocks.find((block) => block.kind === 'table')
    expect(table?.kind === 'table' && table.table.rows.length).toBe(DATA_MAX_ROWS)
    expect(table?.kind === 'table' && table.note).toBe('The first 500 of 700 rows. The full data are in the project file, and in data.csv in the ZIP download.')
  })

  it('builds the default report in Output order, without the code', () => {
    const doc = buildReport(input(), DEFAULT_REPORT)
    expect(doc.title).toBe('Bore study')
    expect(doc.footer).toBe('Bore study · December 3, 2026')
    const outline = doc.blocks.map((block) =>
      block.kind === 'table' ? `table ${block.table.head.length}×${block.table.rows.length}` : block.kind === 'drawing' ? `drawing ${block.name}` : `${block.kind}: ${'text' in block ? block.text : ''}`,
    )
    expect(outline).toEqual([
      'title: Bore study',
      'paragraph: Line 4 bores.',
      'paragraph: Goal: Cpk ≥ 1.33.',
      'meta: Prepared by Ana, Luis · December 3, 2026',
      'meta: Project file: bore.statlab',
      'heading: Data',
      'table 1×5',
      'heading: Descriptive statistics',
      expect.stringMatching(/^meta: by Ana · Dec 2, 2026/),
      'table 11×1',
      'drawing 01-descriptive-statistics',
      'meta: Box from Q1 to Q3 with a line at the median; a diamond at the mean; whiskers to the minimum and maximum.',
      'heading: What these results say',
      expect.stringMatching(/^paragraph: Bore has 5 values\. The mean \(average\) is 20\.0220/),
      'link: Descriptive statistics',
      'heading: Note',
      expect.stringMatching(/^meta: by Luis/),
      'paragraph: Bore is centred.',
      'paragraph: Check the gauge next week.',
      'meta: Made with StatLab (statlab.cc), free software provided as is, without warranty. Check important results independently.',
    ])
    const link = doc.blocks.find((block) => block.kind === 'link')
    expect(link).toMatchObject({ lead: 'Learn more:', url: 'https://statlab.cc/learn/descriptive-statistics/' })
  })

  it('follows what the reader ticks', () => {
    let settings = DEFAULT_REPORT
    const items = reportItems(input())
    for (const key of ['cover', 'a1#code', 'a1#graph', 'm1', 'n1']) settings = toggle(settings, key, items)
    const kinds = buildReport(input(), settings).blocks.map((block) => block.kind)
    expect(kinds).not.toContain('title')
    expect(kinds).not.toContain('drawing')
    expect(kinds).toContain('code')
    const texts = buildReport(input(), settings).blocks.map((block) => ('text' in block ? block.text : ''))
    expect(texts).toContain('Imported bore.csv.')
    expect(texts).not.toContain('Bore is centred.')
    // Leaving out an analysis leaves out all its parts.
    const without = buildReport(input(), toggle(settings, 'a1', items)).blocks
    expect(without.some((block) => block.kind === 'code' || block.kind === 'link')).toBe(false)
    // Keys of entries that are gone are dropped.
    expect(toggle({ ...settings, toggled: [...settings.toggled, 'gone'] }, 'a1', items).toggled).not.toContain('gone')
  })

  it('writes everything in the chosen language with the region’s numbers', () => {
    const doc = buildReport(input({ lang: 'es', regional: COMMA, info: { title: '', description: '' } }), DEFAULT_REPORT)
    expect(doc.title).toBe('Reporte de StatLab')
    const table = doc.blocks.filter((block) => block.kind === 'table')[1]
    expect(table.kind === 'table' && table.table.head.slice(0, 4)).toEqual(['Variable', 'N', 'N*', 'Media'])
    expect(table.kind === 'table' && table.table.rows[0][3]).toBe('20,0220')
    expect(table.kind === 'table' && table.table.sheet.columns[3].values).toEqual([20.022])
    expect(doc.blocks).toContainEqual({ kind: 'meta', text: 'Preparado por Ana, Luis · 3 de diciembre de 2026' })
  })

  it('names files with plain words', () => {
    expect(fileSlug('Estadísticas descriptivas: línea 4')).toBe('estadisticas-descriptivas-linea-4')
    expect(fileSlug('***')).toBe('report')
  })
})
