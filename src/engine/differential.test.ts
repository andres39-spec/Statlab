import { describe, expect, it } from 'vitest'
import { agree, differences, shapeAgree } from './differential'

describe('the differential check', () => {
  it('lets numbers differ only past the 12th significant digit', () => {
    expect(agree(1, 1 + 1e-13)).toBe(true)
    expect(agree(1, 1 + 2e-12)).toBe(false)
    expect(agree(1.23456789012e-200, 1.234567890121e-200)).toBe(true)
    expect(agree(0, 1e-300)).toBe(false)
    expect(agree(0, -0)).toBe(true)
    expect(agree(5, 5.000001, 6)).toBe(true)
    expect(agree(Infinity, Infinity)).toBe(true)
    expect(agree(Infinity, 1)).toBe(false)
    expect(agree(Infinity, -Infinity)).toBe(false)
    expect(agree(NaN, NaN)).toBe(false)
  })

  it('finds every difference with its path, whatever the order of the keys', () => {
    const python = { groups: [{ name: 'A', total: 3, bars: [1, 2] }], missing_by: 0, extra: null }
    expect(differences(python, { missing_by: 0, extra: null, groups: [{ total: 3 + 1e-14, bars: [1, 2], name: 'A' }] })).toEqual([])
    expect(differences(python, { groups: [{ name: 'B', total: 3.1, bars: [1] }], missing_by: null, other: 1 })).toEqual([
      { path: 'result.extra', python: null, rust: undefined },
      { path: 'result.groups[0].bars.length', python: 2, rust: 1 },
      { path: 'result.groups[0].name', python: 'A', rust: 'B' },
      { path: 'result.groups[0].total', python: 3, rust: 3.1 },
      { path: 'result.missing_by', python: 0, rust: null },
      { path: 'result.other', python: undefined, rust: 1 },
    ])
  })

  it('tells a list from an object, and a number from text', () => {
    expect(differences([1], { 0: 1 })).toHaveLength(1)
    expect(differences(1, '1')).toHaveLength(1)
    expect(differences(null, null)).toEqual([])
  })

  it('lets skewness and kurtosis near 0 differ by up to 1e-12, and nothing else', () => {
    const found = differences({ Skewness: -4.5e-16, Kurtosis: 2e-13, Mean: 4.5e-16, S: 1 }, { Skewness: -7.6e-16, Kurtosis: 1.3e-12, Mean: 7.6e-16, S: 1 })
    expect(shapeAgree(found).map((d) => d.path)).toEqual(['result.Kurtosis', 'result.Mean'])
    expect(shapeAgree(differences({ Skewness: 0.5 }, { Skewness: 0.5 + 1e-11 }))).toHaveLength(1)
  })
})
