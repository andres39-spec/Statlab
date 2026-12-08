import { describe, expect, it } from 'vitest'
import { clipPath, type Box } from './geometry'

describe('clipPath', () => {
  it('keeps a line inside the box in one piece', () => {
    // 92.80013443044813 + 1 × (14.161285098113119 − 92.80013443044813) is not 14.161285098113119, so
    // the first segment once ended a hair from where the second began and the line broke in two.
    const box: Box = { left: 0, right: 100, top: 0, bottom: 100 }
    const points: [number, number][] = [
      [92.80013443044813, 0],
      [14.161285098113119, 50],
      [30, 60],
    ]
    expect(clipPath(points, box)).toEqual([points])
  })
})
