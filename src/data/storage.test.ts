import { describe, expect, it } from 'vitest'
import { deserialize, newestAutosave, readAutosave, serialize } from './storage'
import type { Worksheet } from './worksheet'

const ws: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.02, null, 10.05] },
    { name: 'Line', type: 'text', values: ['A', null, 'B'] },
    { name: 'When', type: 'date', values: [Date.UTC(2026, 11, 2)] },
    { name: '', type: 'numeric', values: [] },
  ],
}

describe('worksheet storage format', () => {
  it('round-trips through JSON', () => {
    const json = JSON.parse(JSON.stringify(serialize(ws)))
    expect(json.version).toBe(1)
    expect(deserialize(json)).toEqual(ws)
  })

  it.each([
    ['null', null],
    ['a string', 'worksheet'],
    ['an unknown version', { version: 99, columns: [] }],
    ['columns that are not a list', { version: 1, columns: {} }],
    ['an unknown column type', { version: 1, columns: [{ name: '', type: 'complex', values: [] }] }],
    ['text in a numeric column', { version: 1, columns: [{ name: '', type: 'numeric', values: ['1'] }] }],
    ['a number in a text column', { version: 1, columns: [{ name: '', type: 'text', values: [1] }] }],
    ['a non-finite number', { version: 1, columns: [{ name: '', type: 'numeric', values: [Infinity] }] }],
    ['a missing name', { version: 1, columns: [{ type: 'numeric', values: [] }] }],
  ])('rejects %s', (_label, data) => {
    expect(deserialize(data)).toBeNull()
  })
})

describe('autosave records', () => {
  const older: Worksheet = { columns: [{ name: 'A', type: 'numeric', values: [1] }] }
  const newer: Worksheet = { columns: [{ name: 'A', type: 'numeric', values: [1, 2] }] }

  it('read a timestamped record, and a bare worksheet saved before records had times', () => {
    expect(readAutosave({ savedAt: 5, worksheet: serialize(newer) })).toEqual({ savedAt: 5, worksheet: newer })
    expect(readAutosave(serialize(older))).toEqual({ savedAt: 0, worksheet: older })
    expect(readAutosave({ savedAt: 5, worksheet: 'nope' })).toBeNull()
    expect(readAutosave(undefined)).toBeNull()
  })

  it('prefer the newer of the database copy and the backup taken as the page closed', () => {
    const database = { savedAt: 10, worksheet: older }
    const backup = { savedAt: 20, worksheet: newer }
    expect(newestAutosave(database, backup)).toBe(backup)
    expect(newestAutosave(backup, database)).toBe(backup)
    expect(newestAutosave(null, database)).toBe(database)
    expect(newestAutosave(null, null)).toBeNull()
  })
})
