import { describe, expect, it } from 'vitest'
import { newEntryId, readEntries, saveEntries, type OutputEntry } from './entries'

const base = { createdAt: '2026-12-02T09:00:00.000Z' }
const message = { kind: 'message', title: { en: 'T', es: 'T' }, text: { en: 'x', es: 'x' }, tone: 'info' } as const

describe('output entries', () => {
  it('save results, notes and what was done, but not file messages or planned tools', () => {
    const entries: OutputEntry[] = [
      { ...base, id: 'a', ...message },
      { ...base, id: 'b', ...message, transient: true },
      { ...base, id: 'c', kind: 'planned', leaf: { kind: 'leaf', id: 'x', label: { en: 'X', es: 'X' }, phase: 'P2' }, trail: [] },
      { ...base, id: 'd', kind: 'note', text: 'hello' },
    ]
    expect(saveEntries(entries).map((entry) => entry.id)).toEqual(['a', 'd'])
  })

  it('save an analysis still running as interrupted', () => {
    const running: OutputEntry = {
      ...base,
      id: 'r',
      kind: 'analysis',
      analysis: 'stat.basic.descriptive',
      title: { en: 'D', es: 'D' },
      code: '',
      fileName: 'd.py',
      status: { state: 'running' },
    }
    expect(saveEntries([running])[0]).toMatchObject({ status: { state: 'failed', reason: 'interrupted' } })
  })

  it('read entries back, leaving out what is damaged', () => {
    const saved = saveEntries([{ ...base, id: 'n', kind: 'note', text: 'Checked', author: 'Ana', editedAt: '2026-12-02T10:00:00Z' }])
    const json = JSON.parse(JSON.stringify(saved))
    expect(readEntries(json)).toEqual({ entries: saved, skipped: 0 })
    expect(readEntries([...json, { ...json[0], id: 'm', text: 5 }, null, 'note'])).toEqual({ entries: saved, skipped: 3 })
    expect(readEntries({ not: 'a list' })).toEqual({ entries: [], skipped: 0 })
  })

  it('read back what a result needs to follow its data, and drop only that if it is damaged', () => {
    const result: OutputEntry = {
      ...base,
      id: 'a',
      kind: 'analysis',
      analysis: 'stat.basic.descriptive',
      title: { en: 'D', es: 'D' },
      code: 'result = {}',
      fileName: 'd.py',
      status: { state: 'failed', reason: 'python', message: 'ValueError' },
      source: { settings: { columns: ['Diameter'] }, columns: ['Diameter'], data: '0123456789abcdef' },
      updatedAt: '2026-12-03T10:00:00.000Z',
    }
    const json = JSON.parse(JSON.stringify(saveEntries([result])))
    expect(readEntries(json)).toEqual({ entries: [result], skipped: 0 })
    const { source: _source, ...without } = result
    expect(readEntries([{ ...json[0], source: { settings: {}, columns: 'Diameter', data: 'x' } }])).toEqual({ entries: [without], skipped: 0 })
    expect(readEntries([{ ...json[0], updatedAt: 'yesterday' }])).toEqual({ entries: [], skipped: 1 })
  })

  it('give every entry its own id', () => {
    const ids = new Set(Array.from({ length: 100 }, newEntryId))
    expect(ids.size).toBe(100)
  })
})
