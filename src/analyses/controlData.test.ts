import { describe, expect, it } from 'vitest'
import { DEFAULT_REGIONAL as regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { attributeSizes, columnSubgroups, rowSubgroups, stagesOf } from './controlData'

const sheet: Worksheet = {
  columns: [
    { name: 'Width', type: 'numeric', values: [1, 2, 3, 4, null, 6, 7] },
    { name: 'Lot', type: 'text', values: ['A', 'A', 'B', 'B', 'B', 'A', 'A'] },
    { name: 'Phase', type: 'text', values: ['Before', 'Before', 'Before', 'After', 'After', 'After', 'After'] },
    { name: 'X2', type: 'numeric', values: [10, 20, 30] },
    { name: 'Size', type: 'numeric', values: [50, null, 40] },
  ],
}

describe('control chart data', () => {
  it('splits a column into subgroups of a fixed size, keeping a short last one', () => {
    const data = columnSubgroups(sheet, 0, { kind: 'number', value: 3 }, regional)
    expect(data.subgroups).toEqual([[1, 2, 3], [4, null, 6], [7]])
    expect(data.rows).toEqual([[1, 3], [4, 6], [7, 7]])
    expect(data.labels).toBeNull()
  })

  it('starts a new subgroup wherever the ID changes, even back to an earlier ID', () => {
    const data = columnSubgroups(sheet, 0, { kind: 'column', column: 1 }, regional)
    expect(data.subgroups).toEqual([[1, 2], [3, 4, null], [6, 7]])
    expect(data.labels).toEqual(['A', 'B', 'A'])
    expect(data.rows).toEqual([[1, 2], [3, 5], [6, 7]])
  })

  it('takes one subgroup per row across columns, as long as the longest column', () => {
    const data = rowSubgroups(sheet, [0, 3])
    expect(data.subgroups.slice(0, 4)).toEqual([[1, 10], [2, 20], [3, 30], [4, null]])
    expect(data.subgroups).toHaveLength(7)
  })

  it('starts a stage wherever the stage column changes, read at each point\'s first row', () => {
    expect(stagesOf(sheet, 2, [1, 4, 6], regional)).toEqual([
      { start: 0, name: 'Before' },
      { start: 1, name: 'After' },
    ])
    expect(stagesOf(sheet, 2, [1, 2, 3, 4, 5, 6, 7], regional)).toEqual([
      { start: 0, name: 'Before' },
      { start: 3, name: 'After' },
    ])
    expect(stagesOf(sheet, -1, [1, 2], regional)).toEqual([])
  })

  it('gives every row the same size, or each row its own from a column', () => {
    expect(attributeSizes(sheet, 3, { kind: 'number', value: 50 })).toEqual([50, 50, 50])
    expect(attributeSizes(sheet, 4, { kind: 'column', column: 4 })).toEqual([50, null, 40, null])
  })
})
