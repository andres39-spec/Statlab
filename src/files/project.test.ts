import { describe, expect, it } from 'vitest'
import type { Worksheet } from '../data/worksheet'
import type { SavedEntry } from '../output/entries'
import { DEFAULT_REPORT } from '../report/settings'
import { parseProject, projectToJson, type ProjectContent } from './project'

const ws: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.02, null, 10.05] },
    { name: 'Line', type: 'text', values: ['A'] },
  ],
}

const output: SavedEntry[] = [
  {
    id: 'e-1',
    createdAt: '2026-12-02T09:00:00.000Z',
    author: 'Ana',
    kind: 'analysis',
    analysis: 'stat.basic.descriptive',
    title: { en: 'Descriptive statistics', es: 'Estadísticas descriptivas' },
    code: 'print(1)',
    fileName: 'descriptive_statistics.py',
    status: {
      state: 'done',
      result: {
        kind: 'descriptive',
        rows: [
          {
            name: 'Diameter',
            decimals: 2,
            stats: { N: 2, 'N*': 1, Mean: 10.035, 'SE Mean': 0.015, StDev: 0.0212, Minimum: 10.02, Q1: null, Median: 10.035, Q3: null, Maximum: 10.05 },
          },
        ],
      },
    },
  },
  { id: 'e-2', createdAt: '2026-12-02T09:05:00.000Z', author: 'Luis', kind: 'note', text: 'Checked with the gauge on line 3.' },
  {
    id: 'e-3',
    createdAt: '2026-12-02T09:06:00.000Z',
    kind: 'message',
    title: { en: 'Sort', es: 'Ordenar' },
    text: { en: 'Sorted by {column}.', es: 'Ordenado por {column}.' },
    vars: { column: 'Diameter' },
    tone: 'info',
  },
]

const content: ProjectContent = {
  worksheet: ws,
  info: { title: 'Line 3 bore diameter', description: 'Baseline before the fixture change.' },
  output,
  report: { toggled: ['e-1#code'], paper: 'a4' },
}

const when = new Date(Date.UTC(2026, 11, 2, 9))

describe('project files', () => {
  it('round-trip the worksheet, the output, the details and the report settings', () => {
    const json = projectToJson(content, { now: when, savedBy: 'Ana', app: 'abc1234' })
    const data = JSON.parse(json)
    expect(data).toMatchObject({ format: 'statlab-project', version: 2, savedAt: '2026-12-02T09:00:00.000Z', savedBy: 'Ana', app: 'abc1234' })
    expect(parseProject(json)).toEqual({ ...content, savedAt: '2026-12-02T09:00:00.000Z', savedBy: 'Ana', skipped: 0 })
  })

  it('leave out who saved it when no name was given', () => {
    const data = JSON.parse(projectToJson(content, { now: when, savedBy: '', app: 'dev' }))
    expect(data).not.toHaveProperty('savedBy')
  })

  it('open version 1 files, which hold only the worksheet', () => {
    const v1 = JSON.stringify({ format: 'statlab-project', version: 1, savedAt: '2026-12-01T08:00:00.000Z', worksheet: { version: 1, columns: [] } })
    expect(parseProject(v1)).toEqual({
      worksheet: { columns: [] },
      info: { title: '', description: '' },
      output: [],
      report: DEFAULT_REPORT,
      savedAt: '2026-12-01T08:00:00.000Z',
      savedBy: null,
      skipped: 0,
    })
  })

  it('leave out damaged output entries, count them and keep the rest', () => {
    const data = JSON.parse(projectToJson(content, { now: when, savedBy: 'Ana', app: 'dev' }))
    data.output.push({ id: 'e-4', createdAt: 'yesterday', kind: 'note', text: 'x' })
    data.output.push({ id: 'e-5', createdAt: '2026-12-02T10:00:00Z', kind: 'chart3d' })
    data.output.push({ ...data.output[1] }) // A repeated id.
    data.output[0].status.result.rows[0].stats.Mean = 'big'
    const opened = parseProject(JSON.stringify(data))
    expect('error' in opened).toBe(false)
    if ('error' in opened) return
    expect(opened.output.map((entry) => entry.id)).toEqual(['e-2', 'e-3'])
    expect(opened.skipped).toBe(4)
  })

  it('read a running analysis as interrupted', () => {
    const data = JSON.parse(projectToJson(content, { now: when, savedBy: '', app: 'dev' }))
    data.output[0].status = { state: 'running' }
    const opened = parseProject(JSON.stringify(data))
    if ('error' in opened) throw new Error(opened.error)
    expect(opened.output[0]).toMatchObject({ status: { state: 'failed', reason: 'interrupted' } })
  })

  it('ignore unknown report settings and fall back to defaults', () => {
    const data = JSON.parse(projectToJson(content, { now: when, savedBy: '', app: 'dev' }))
    data.report = { toggled: [1, 'data', 'data'], paper: 'tabloid' }
    data.info = { title: 7 }
    const opened = parseProject(JSON.stringify(data))
    if ('error' in opened) throw new Error(opened.error)
    expect(opened.report).toEqual({ toggled: ['data'], paper: 'auto' })
    expect(opened.info).toEqual({ title: '', description: '' })
  })

  it.each([
    ['text that is not JSON', 'Diameter,Line\n1,A', 'not-a-project'],
    ['JSON that is not a project', '{"hello":"world"}', 'not-a-project'],
    ['a project from a newer version', '{"format":"statlab-project","version":3}', 'newer-version'],
    ['a project with a damaged worksheet', '{"format":"statlab-project","version":2,"worksheet":{"version":1,"columns":[{"name":"x","type":"numeric","values":["?"]}]}}', 'damaged'],
    ['a project without a version', '{"format":"statlab-project","worksheet":{"version":1,"columns":[]}}', 'damaged'],
  ])('reject %s', (_label, text, error) => {
    expect(parseProject(text)).toEqual({ error })
  })
})
