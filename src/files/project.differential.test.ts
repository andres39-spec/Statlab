// @vitest-environment node
//
// The differential check for project files in Rust (crates/statlab-data, R5): JSON as JavaScript
// reads and writes it, the check of every kind of result, what a result remembers to run again
// (readSource and the data's fingerprint), the saved output, the report settings, and whole
// project files written and read. The results are the Help › Examples projects, which use every
// command, run in the Rust engine; each is then damaged thousands of ways, and v1's TypeScript and
// the Rust must agree on every one. Left out, as the Rust's notes say: lone surrogate escapes
// (U+FFFD in Rust), nesting deeper than 1,000 levels, and times in forms other than ISO 8601 that
// V8's Date.parse guesses at.
import { describe, expect, it } from 'vitest'
import { columnRef, dataFingerprint, findColumn, readSource } from '../analyses/source'
import { isAnalysisResult } from '../analyses/types'
import { int, pick, randomWorksheet } from '../data/differentialInputs'
import { createRandom, type Random } from '../data/random'
import { runData } from '../node/rustData'
import { readEntries, readInfo, saveEntries, type OutputEntry } from '../output/entries'
import { readReportSettings } from '../report/settings'
import { damage, expectSame, KINDS, NOW, ODD, parsed, PROJECTS, RESULTS, SEED, text } from '../node/differentialProjects'
import { parseProject, projectToJson } from './project'

const TIMES = ['2026-12-07T12:34:56.789Z', '2026-12-07', '2026-12-07T12:34Z', '+002026-12-07T00:00:00Z', '2026-02-30T00:00:00Z', 'x'.repeat(41), '', 'yesterday', '2026-13-01T00:00:00Z', '2026-12-07T24:00:00Z']

describe('JSON as JavaScript reads and writes it', () => {
  const pieces = ['0', '-0', '1', '1.5', '-2.5e3', '1e400', '-1e400', '1E-400', '5e-324', '0.1', '9007199254740993', '123456789012345678901234567890', '00', '01', '1.', '.5', '+1', '1e', '1e+', 'NaN', 'Infinity', 'true', 'false', 'null', 'tru', 'nul']
  const strings = ['""', '"a"', '"\\u00e9"', '"\\ud83d\\ude00"', '"\\n\\t\\"\\\\\\/\\b\\f\\r"', '"é😀 "', '"\\u0001"', '"\\x"', '"\\u12"', '"a', "'a'", '"\u0001"', '"line\nbreak"']
  const keys = ['"a"', '"b"', '"1"', '"0"', '"01"', '"10"', '"4294967294"', '"4294967295"', '"-1"', '"__proto__"', '"constructor"', '"length"']
  const spaces = ['', ' ', '\n', '\t', '\r\n', ' ', '\f']

  function randomText(random: Random, depth = 0): string {
    const space = () => (random.next() < 0.9 ? pick(random, spaces.slice(0, 5)) : pick(random, spaces))
    const r = random.next()
    let body: string
    if (depth > 4 || r < 0.35) body = pick(random, pieces)
    else if (r < 0.55) body = pick(random, strings)
    else if (r < 0.78) {
      const items = Array.from({ length: int(random, 0, 4) }, () => randomText(random, depth + 1))
      body = `[${items.join(random.next() < 0.97 ? ',' : ',,')}${random.next() < 0.03 ? ',' : ''}]`
    } else {
      const items = Array.from({ length: int(random, 0, 5) }, () => `${space()}${random.next() < 0.97 ? pick(random, keys) : 'a'}${space()}:${randomText(random, depth + 1)}`)
      body = `{${items.join(',')}${random.next() < 0.03 ? ',' : ''}}`
    }
    return `${space()}${body}${space()}`
  }

  it('reads and writes the same values, and refuses the same texts', () => {
    const random = createRandom(SEED)
    let read = 0
    for (let i = 0; i < 6000; i++) {
      const source = randomText(random)
      let typescript: { text: string } | { error: true }
      try {
        typescript = { text: JSON.stringify(JSON.parse(source)) }
        read++
      } catch {
        typescript = { error: true }
      }
      expect(runData('json.roundTrip', { text: source }), source).toEqual(typescript)
    }
    expect(read).toBeGreaterThan(1500)
  }, 120_000)
})

describe('the checks of saved results', () => {
  it('has a result of every kind from the examples', () => {
    expect(new Set(RESULTS.map((result) => (result as { kind: string }).kind)).size).toBe(KINDS.length)
  })

  it('accepts and refuses the same results, however damaged', () => {
    const random = createRandom(SEED + 1)
    let accepted = 0
    let cases = 0
    for (const result of RESULTS) {
      for (let i = 0; i < 300; i++) {
        let value: unknown = result
        for (let k = int(random, i === 0 ? 0 : 1, 3); k > 0; k--) value = damage(value, random)
        const source = text(value)
        const typescript = isAnalysisResult(parsed(source))
        const rust = runData('results.check', { text: source })
        if (rust !== typescript) throw new Error(`${(result as { kind: string }).kind}: TypeScript ${typescript}, Rust ${String(rust)}\n${source.slice(0, 2000)}`)
        if (typescript) accepted++
        cases++
      }
    }
    expect(accepted).toBeGreaterThan(cases / 20)
    expect(accepted).toBeLessThan(cases * 0.6)
  }, 120_000)
})

describe('what a result remembers to run again', () => {
  it('reads the same sources, however damaged', () => {
    const random = createRandom(SEED + 2)
    const sources = PROJECTS.flatMap((project) => project.output.flatMap((entry) => (entry.kind === 'analysis' && entry.source ? [entry.source] : [])))
    const deep = (depth: number): unknown => (depth === 0 ? 1 : [deep(depth - 1)])
    const extra = [
      { settings: deep(12), columns: ['a'], data: '0123456789abcdef' },
      { settings: deep(13), columns: ['a'], data: '0123456789abcdef' },
      { settings: Array.from({ length: 19_999 }, () => 0), columns: [], data: '0123456789abcdef' },
      { settings: Array.from({ length: 20_000 }, () => 0), columns: [], data: '0123456789abcdef' },
      { settings: {}, columns: ['x'.repeat(200), 'é'.repeat(200)], data: 'ffffffffffffffff' },
      { settings: {}, columns: ['😀'.repeat(100)], data: 'ffffffffffffffff' },
      { settings: {}, columns: ['😀'.repeat(101)], data: 'ffffffffffffffff' },
      { settings: {}, columns: Array.from({ length: 1001 }, () => 'a'), data: 'ffffffffffffffff' },
      { settings: {}, columns: [], data: 'FFFFFFFFFFFFFFFF' },
    ]
    for (const source of [...sources, ...extra]) {
      for (let i = 0; i < 200; i++) {
        const value = i === 0 ? source : damage(source, random)
        const json = text(value)
        expectSame(readSource(parsed(json)), runData('source.read', { text: json }), json.slice(0, 500))
      }
    }
  }, 120_000)

  it('finds the same columns and gives the same fingerprints', () => {
    const random = createRandom(SEED + 3)
    for (let i = 0; i < 400; i++) {
      const worksheet = randomWorksheet(random)
      for (const column of worksheet.columns) column.name = pick(random, ['', '', 'A', 'a', 'C1', 'c2', 'C3', 'Ç', 'ß', 'SS', 'İ', 'Σίσυφος', column.name])
      const refs = Array.from({ length: int(random, 0, 4) }, () => pick(random, ['A', 'a', 'C1', 'C2', 'C3', 'C4', 'c1', 'C1_2', 'ç', 'ss', 'i̇', 'σίσυφοσ', 'missing']))
      expectSame(dataFingerprint(worksheet, refs), runData('source.fingerprint', { worksheet, refs }), `fingerprint ${i}`)
      for (const ref of refs) expect(runData('source.findColumn', { worksheet, ref }), ref).toBe(findColumn(worksheet, ref))
      for (let index = 0; index <= worksheet.columns.length; index++) expect(runData('source.columnRef', { worksheet, index })).toBe(columnRef(worksheet, index))
    }
  }, 120_000)
})

describe('the saved output and the report settings', () => {
  const ENTRIES = PROJECTS.flatMap((project) => project.output)

  it('reads the same entries, however damaged, and counts the same ones left out', () => {
    const random = createRandom(SEED + 4)
    for (let i = 0; i < 3000; i++) {
      const entries = Array.from({ length: int(random, 0, 6) }, () => {
        let entry: unknown = pick(random, ENTRIES)
        if (random.next() < 0.3) entry = { ...(entry as object), id: pick(random, ['e-1', 'e-2', '', 'x'.repeat(100), 'x'.repeat(101)]) }
        if (random.next() < 0.2) entry = { ...(entry as object), [pick(random, ['createdAt', 'updatedAt', 'editedAt'])]: pick(random, TIMES) }
        if (random.next() < 0.1) entry = { ...(entry as object), status: pick(random, [{ state: 'running' }, { state: 'failed', reason: 'python', message: 'x' }, { state: 'failed', reason: 'other', message: 'x' }]) }
        for (let k = int(random, 0, 2); k > 0; k--) entry = damage(entry, random)
        return entry
      })
      const json = text(random.next() < 0.05 ? pick(random, ODD) : entries)
      expectSame(readEntries(parsed(json)), runData('entries.read', { text: json }), json.slice(0, 1000))
    }
  }, 120_000)

  it('saves the same entries', () => {
    const random = createRandom(SEED + 5)
    for (let i = 0; i < 300; i++) {
      const entries = Array.from({ length: int(random, 0, 6) }, (): OutputEntry => {
        const entry = pick(random, ENTRIES) as OutputEntry
        const r = random.next()
        if (r < 0.15 && entry.kind === 'analysis') return { ...entry, status: { state: 'running' } }
        if (r < 0.3 && entry.kind === 'message') return { ...entry, transient: pick(random, [true, false]) }
        return entry
      })
      expectSame(saveEntries(entries), runData('entries.save', { text: JSON.stringify(entries) }), `save ${i}`)
    }
  }, 120_000)

  it('reads the same project details and report settings', () => {
    const random = createRandom(SEED + 6)
    const infos = [{ title: 'T', description: 'D' }, { title: 'x'.repeat(500), description: '' }, { title: 'x'.repeat(501), description: 5 }, [], null, 'x']
    const reports = [{ toggled: ['a', 'b', 'a', 'x'.repeat(200), 'x'.repeat(201), 3], paper: 'a4' }, { toggled: 'a', paper: 'A4' }, { paper: 'letter' }, [], null]
    for (let i = 0; i < 1000; i++) {
      const info = text(damage(pick(random, infos), random))
      expectSame(readInfo(parsed(info)), runData('entries.readInfo', { text: info }), info)
      const report = text(damage(pick(random, reports), random))
      expectSame(readReportSettings(parsed(report)), runData('report.read', { text: report }), report)
    }
    const many = text({ toggled: Array.from({ length: 10_005 }, (_, i) => `k${i}`) })
    expectSame(readReportSettings(parsed(many)), runData('report.read', { text: many }), 'many')
  })
})

describe('project files', () => {
  it('writes the same files, character for character', () => {
    for (const project of PROJECTS) {
      for (const savedBy of ['', '  Ana  ', 'Ana']) {
        const typescript = projectToJson(project, { now: new Date(NOW), savedBy, app: 'abc1234' })
        expect(runData('project.toJson', { ...project, now: NOW, savedBy, app: 'abc1234' })).toBe(typescript)
      }
    }
    for (const now of [0, -1, -62198755200000, 253402300800000, 8.64e15, -8.64e15]) {
      const project = PROJECTS[0]
      expect(runData('project.toJson', { ...project, now, savedBy: '', app: 'x' })).toBe(projectToJson(project, { now: new Date(now), savedBy: '', app: 'x' }))
    }
  })

  it('opens the same projects, however damaged', () => {
    const random = createRandom(SEED + 7)
    for (let i = 0; i < 1500; i++) {
      const project = pick(random, PROJECTS)
      let value: unknown = JSON.parse(projectToJson(project, { now: new Date(NOW), savedBy: pick(random, ['', ' Ana ', 'x'.repeat(250)]), app: 'abc1234' }))
      if (random.next() < 0.3) (value as Record<string, unknown>).savedAt = pick(random, TIMES)
      for (let k = int(random, 0, 3); k > 0; k--) value = damage(value, random)
      let source = text(value)
      if (random.next() < 0.05) source = source.slice(0, int(random, 0, source.length))
      const typescript = parseProject(source)
      expectSame(typescript, runData('project.parse', { text: source }), source.slice(0, 1000))
    }
  }, 300_000)
})
