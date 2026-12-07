// @vitest-environment node
// The command line end to end, with Python: a recipe run on a CSV file into every kind of output,
// then run again on the project it wrote. The packages come from node_modules/.statlab/, as STATLAB_CACHE.
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { parseProject, type OpenedProject } from '../files/project'
import type { CliIo } from './cli'
import { runCli } from './cli'
import { systemIo } from './cliIo'

const cache = decodeURIComponent(new URL('../../node_modules/.statlab/', import.meta.url).pathname)
const values = Array.from({ length: 40 }, (_, i) => Number((25 + (((i * 37) % 17) - 8) * 0.002).toFixed(3)))
const csv = `Diameter,Shift\n${values.map((value, i) => `${value},${'ABC'[i % 3]}`).join('\n')}\n`
const recipe = {
  format: 'statlab-recipe',
  version: 1,
  name: 'Lot 12 capability',
  steps: [
    { command: 'stat.basic.descriptive', settings: { columns: ['Diameter'] } },
    { command: 'stat.control-charts.individuals.i-mr', settings: { columns: ['Diameter'] } },
    { command: 'stat.quality.capability.normal', settings: { columns: ['Diameter'], subgroup: { kind: 'number', value: 1 }, lsl: 24.95, usl: 25.05 } },
  ],
}

let dir: string
let out: string[]
let err: string[]
const io = (): CliIo => ({
  ...systemIo(),
  cwd: dir,
  env: { STATLAB_CACHE: cache },
  locale: 'en-US',
  build: 'test',
  now: () => new Date('2026-12-03T12:00:00Z'),
  out: (line) => out.push(line),
  err: (line) => err.push(line),
})
const project = async (name: string): Promise<OpenedProject> => {
  const opened = parseProject(await readFile(join(dir, name), 'utf8'))
  if ('error' in opened) throw new Error(opened.error)
  return opened
}

beforeAll(async () => {
  dir = await mkdtemp(join(tmpdir(), 'statlab-cli-'))
  await writeFile(join(dir, 'lot 12.csv'), csv)
  await writeFile(join(dir, 'weekly.json'), JSON.stringify(recipe))
  await writeFile(join(dir, 'more.json'), JSON.stringify({ steps: [{ command: 'graph.histogram', settings: { columns: ['Diameter'] } }] }))
})

afterAll(async () => {
  await rm(dir, { recursive: true, force: true })
})

describe('statlab run, with Python', () => {
  it('runs every step and writes the report, the project and the code', async () => {
    out = []
    err = []
    const files = ['report.pdf', 'report.html', 'report.md', 'report.zip', 'out/lot.statlab', 'code.ipynb']
    const code = await runCli(['run', 'weekly.json', 'lot 12.csv', ...files.flatMap((file) => ['-o', file])], io())
    expect(err).toEqual([])
    expect(code).toBe(0)
    expect(out.filter((line) => line.startsWith('  ✓ ') && !/^ {2}✓ \d/.test(line))).toEqual([
      '  ✓ Descriptive statistics',
      '  ✓ I-MR chart',
      '  ✓ Normal capability analysis',
    ])
    expect(out.slice(-files.length)).toEqual(files.map((file) => `Wrote ${file}`))

    const saved = await project('out/lot.statlab')
    expect(saved.info.title).toBe('Lot 12 capability')
    const analyses = saved.output.flatMap((entry) => (entry.kind === 'analysis' ? [entry] : []))
    expect(analyses.map((entry) => [entry.analysis, entry.status.state])).toEqual([
      ['stat.basic.descriptive', 'done'],
      ['stat.control-charts.individuals.i-mr', 'done'],
      ['stat.quality.capability.normal', 'done'],
    ])

    const pdf = await readFile(join(dir, 'report.pdf'))
    expect(pdf.subarray(0, 5).toString()).toBe('%PDF-')
    const html = await readFile(join(dir, 'report.html'), 'utf8')
    expect(html).toContain('Lot 12 capability')
    expect(html).toContain('Cpk')
    expect(await readFile(join(dir, 'report.md'), 'utf8')).toMatch(/^# Lot 12 capability/m)
    const zip = await readFile(join(dir, 'report.zip'))
    expect(zip.subarray(0, 2).toString()).toBe('PK')
    expect(zip.includes('lot-12-capability.statlab')).toBe(true)
    const notebook = JSON.parse(await readFile(join(dir, 'code.ipynb'), 'utf8')) as { nbformat: number; cells: { cell_type: string; source: string[] }[] }
    expect(notebook.nbformat).toBe(4)
    expect(notebook.cells.filter((cell) => cell.cell_type === 'code' && cell.source.join('').includes('import numpy'))).toHaveLength(3)
  }, 300_000)

  it('adds to a project’s results when the data is a project, writing the PDF named after it by default', async () => {
    out = []
    err = []
    expect(await runCli(['run', 'more.json', 'out/lot.statlab', '-q'], io())).toBe(0)
    expect(out).toEqual([])
    expect(err).toEqual([])
    const pdf = await readFile(join(dir, 'lot.pdf'))
    expect(pdf.subarray(0, 5).toString()).toBe('%PDF-')
    expect(await runCli(['run', 'more.json', 'out/lot.statlab', '-q', '-o', 'out/lot-2.statlab'], io())).toBe(0)
    const saved = await project('out/lot-2.statlab')
    expect(saved.output.flatMap((entry) => (entry.kind === 'analysis' ? [entry.analysis] : []))).toEqual([
      'stat.basic.descriptive',
      'stat.control-charts.individuals.i-mr',
      'stat.quality.capability.normal',
      'graph.histogram',
    ])
    expect(saved.info.title).toBe('Lot 12 capability')
  }, 300_000)
})
