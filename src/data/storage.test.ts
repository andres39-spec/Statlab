import { describe, expect, it } from 'vitest'
import { deserialize, serialize } from './storage'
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
