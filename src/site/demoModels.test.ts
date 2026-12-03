// @vitest-environment node
import { describe, expect, it } from 'vitest'
import {
  A2,
  D2,
  capability,
  controlShift,
  correlatedPairs,
  createRandom,
  detectionChance,
  exponentialDraws,
  individualsLimits,
  leastSquares,
  mean,
  normalArea,
  normalDeviates,
  pearson,
  sampleMeans,
  skewness,
  specialCauses,
  standardDeviation,
  test1,
  test2,
  test3,
  xbarSubgroups,
} from './demoModels'

describe('seeded random numbers', () => {
  it('gives the same numbers for the same seed, and others for another seed', () => {
    const a = createRandom(7)
    const b = createRandom(7)
    const c = createRandom(8)
    const first = Array.from({ length: 5 }, () => a())
    expect(Array.from({ length: 5 }, () => b())).toEqual(first)
    expect(Array.from({ length: 5 }, () => c())).not.toEqual(first)
    expect(first.every((u) => u >= 0 && u < 1)).toBe(true)
  })

  it('pins the sequence, so pages built today match the script in the browser tomorrow', () => {
    const random = createRandom(1)
    // Mulberry32's well-known first output for seed 1 is 0.6270739405881613.
    expect(Array.from({ length: 3 }, () => random().toFixed(10))).toEqual(['0.6270739406', '0.0027357212', '0.5274470400'])
  })

  it('makes uniform and standard normal numbers', () => {
    const random = createRandom(42)
    const u = Array.from({ length: 20000 }, () => random())
    expect(mean(u)).toBeCloseTo(0.5, 2)
    const z = normalDeviates(42, 20000)
    expect(Math.abs(mean(z))).toBeLessThan(0.02)
    expect(standardDeviation(z)).toBeGreaterThan(0.98)
    expect(standardDeviation(z)).toBeLessThan(1.02)
    expect(normalDeviates(42, 5)).toEqual(z.slice(0, 5))
  })
})

describe('control chart constants', () => {
  // Montgomery, Introduction to Statistical Quality Control, Appendix VI; NIST/SEMATECH
  // e-Handbook of Statistical Methods, section 6.3.2.
  const table: [number, number, number][] = [
    [2, 1.128, 1.88],
    [3, 1.693, 1.023],
    [4, 2.059, 0.729],
    [5, 2.326, 0.577],
    [6, 2.534, 0.483],
    [7, 2.704, 0.419],
    [8, 2.847, 0.373],
    [9, 2.97, 0.337],
    [10, 3.078, 0.308],
  ]

  it('has the published d2 and A2 for n = 2 to 10', () => {
    for (const [n, d2, a2] of table) {
      expect(D2[n]).toBe(d2)
      expect(A2[n]).toBe(a2)
      // A2 = 3 / (d2 √n), to the table's three decimals.
      expect(Math.abs(A2[n] - 3 / (D2[n] * Math.sqrt(n)))).toBeLessThan(0.0011)
    }
  })
})

describe('individuals chart limits', () => {
  it('uses the average moving range: σ̂ = MR̄ / 1.128', () => {
    // Moving ranges 2, 1, 3, 1: MR̄ = 1.75.
    const limits = individualsLimits([10, 12, 11, 14, 13])
    expect(limits.center).toBe(12)
    expect(limits.mrBar).toBe(1.75)
    expect(limits.sigma).toBeCloseTo(1.75 / 1.128, 12)
    expect(limits.ucl).toBeCloseTo(16.654255319, 8)
    expect(limits.lcl).toBeCloseTo(7.345744681, 8)
    // The textbook shortcut: the limits are X̄ ± 2.66 MR̄.
    expect(limits.ucl - limits.center).toBeCloseTo(2.66 * 1.75, 2)
  })
})

describe('tests for special causes', () => {
  it('Test 1: a point beyond a control limit', () => {
    expect(test1([0, 0, 4, 0, -4, 0, 3], 3, -3)).toEqual([2, 4])
  })

  it('Test 2: 9 points in a row on one side of the center line, flagging the 9th and later', () => {
    expect(test2(Array(8).fill(1), 0)).toEqual([])
    expect(test2(Array(9).fill(1), 0)).toEqual([8])
    expect(test2([...Array(10).fill(-1), 1], 0)).toEqual([8, 9])
    // A point on the center line is on neither side: it breaks the run.
    expect(test2([1, 1, 1, 1, 0, ...Array(8).fill(1)], 0)).toEqual([])
    expect(test2([1, 1, 1, 1, 0, ...Array(9).fill(1)], 0)).toEqual([13])
  })

  it('Test 3: 6 points in a row all increasing or all decreasing, flagging the 6th and later', () => {
    expect(test3([1, 2, 3, 4, 5])).toEqual([])
    expect(test3([1, 2, 3, 4, 5, 6])).toEqual([5])
    expect(test3([9, 8, 7, 6, 5, 4, 3])).toEqual([5, 6])
    // A tie breaks the trend.
    expect(test3([1, 2, 3, 3, 4, 5, 6, 7])).toEqual([])
    expect(test3([1, 2, 3, 4, 5, 6, 2, 1])).toEqual([5])
  })

  it('lists the tests that fire, in order', () => {
    const values = [0, 0, 5, 1, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8]
    expect(specialCauses(values, 0, 3, -3)).toEqual([
      { test: 1, points: [2] },
      { test: 2, points: [10, 11] },
      { test: 3, points: [8, 9, 10, 11] },
    ])
    expect(specialCauses([0, 1, -1, 0.5], 0, 3, -3)).toEqual([])
  })
})

describe('control-shift model', () => {
  const settings = { mean: 50, sigma: 2, seed: 3 }

  it('sets the limits from the 25 baseline points and keeps them when the new points change', () => {
    const still = controlShift(settings, { shift: 0, spread: 1, drift: 0 })
    const moved = controlShift(settings, { shift: 2, spread: 2, drift: 0.1 })
    expect(still.values).toHaveLength(50)
    expect(moved.values.slice(0, 25)).toEqual(still.values.slice(0, 25))
    expect(moved.limits).toEqual(still.limits)
    expect(still.limits).toEqual(individualsLimits(still.values.slice(0, 25)))
  })

  it('moves new point k by shift + drift × k, and scales its noise by the spread', () => {
    const base = controlShift(settings, { shift: 0, spread: 1, drift: 0 }).values
    const moved = controlShift(settings, { shift: 1.5, spread: 2, drift: 0.1 }).values
    for (let k = 1; k <= 25; k++) {
      const noise = base[24 + k] - 50
      expect(moved[24 + k]).toBeCloseTo(50 + 2 * (1.5 + 0.1 * k) + 2 * noise, 10)
    }
  })

  it('finds the special causes on all 50 points', () => {
    const shifted = controlShift(settings, { shift: 3, spread: 1, drift: 0 })
    const tests = shifted.signals.map((s) => s.test)
    expect(tests).toContain(1)
    expect(tests).toContain(2)
    expect(shifted.signals).toEqual(specialCauses(shifted.values, shifted.limits.center, shifted.limits.ucl, shifted.limits.lcl))
  })
})

describe('xbar-subgroup model', () => {
  const settings = { mean: 10, sigma: 1, shift: 1, seed: 10 }

  it('computes the limits from the 20 baseline subgroups with A2 and R̄', () => {
    const model = xbarSubgroups(settings, 5)
    expect(model.means).toHaveLength(30)
    expect(model.ranges).toHaveLength(30)
    const rBar = mean(model.ranges.slice(0, 20))
    const center = mean(model.means.slice(0, 20))
    expect(model.rBar).toBeCloseTo(rBar, 12)
    expect(model.center).toBeCloseTo(center, 12)
    expect(model.ucl).toBeCloseTo(center + 0.577 * rBar, 12)
    expect(model.lcl).toBeCloseTo(center - 0.577 * rBar, 12)
    expect(model.sigmaHat).toBeCloseTo(rBar / 2.326, 12)
  })

  it('adds measurements to the same subgroups as n grows, so the limits tighten', () => {
    const widths = [2, 3, 4, 5, 6, 7, 8, 9, 10].map((n) => {
      const model = xbarSubgroups(settings, n)
      return model.ucl - model.center
    })
    // A2 R̄ is about 3σ/√n: from about 2.1σ at n = 2 to about 0.95σ at n = 10.
    expect(widths[0]).toBeGreaterThan(1.6)
    expect(widths[8]).toBeLessThan(1.2)
    expect(widths[8]).toBeLessThan(widths[0] / 1.6)
  })

  it('flags subgroups beyond the limits and counts those after the shift', () => {
    const model = xbarSubgroups(settings, 10)
    expect(model.beyond.every((i) => model.means[i] > model.ucl || model.means[i] < model.lcl)).toBe(true)
    expect(model.detected).toBe(model.beyond.filter((i) => i >= 20).length)
    expect(model.detected).toBeGreaterThanOrEqual(4)
  })

  it('with this seed, catches more shifted subgroups as n grows, close to the expected 10 × P', () => {
    const detected = [2, 3, 4, 5, 6, 7, 8, 9, 10].map((n) => xbarSubgroups(settings, n).detected)
    expect(detected).toEqual([0, 1, 2, 2, 3, 3, 4, 5, 6])
    for (const n of [2, 3, 4, 5, 6, 7, 8, 9, 10]) expect(xbarSubgroups(settings, n).beyond.every((i) => i >= 20)).toBe(true)
  })

  it('gives the chance that one subgroup after the shift falls beyond a limit', () => {
    // P = 1 − Φ(3 − δ√n) + Φ(−3 − δ√n); reference values from Python's math.erfc.
    expect(detectionChance(1, 2)).toBeCloseTo(0.05639895052726941, 12)
    expect(detectionChance(1, 4)).toBeCloseTo(0.15865554058302894, 12)
    expect(detectionChance(1, 9)).toBeCloseTo(0.5000000009865877, 12)
    expect(detectionChance(-1, 9)).toBeCloseTo(0.5000000009865877, 12)
    expect(detectionChance(0, 5)).toBeCloseTo(0.0026997960632602, 12)
  })
})

describe('capability model', () => {
  it('computes Cp, Cpk and the expected PPM from the normal model', () => {
    // Python: 2Φ(−3)·10⁶, 2Φ(−4)·10⁶ and (Φ(−4.5) + Φ(−1.5))·10⁶ with math.erfc.
    const centered = capability({ lsl: 9, usl: 11, mean: 10, sigma: 1 / 3 })
    expect(centered.cp).toBeCloseTo(1, 12)
    expect(centered.cpk).toBeCloseTo(1, 12)
    expect(centered.ppm).toBeCloseTo(2699.796063260191, 6)
    expect(capability({ lsl: 9, usl: 11, mean: 10, sigma: 0.25 }).ppm).toBeCloseTo(63.34248366623993, 7)
    const offCenter = capability({ lsl: 9, usl: 11, mean: 10.5, sigma: 1 / 3 })
    expect(offCenter.cp).toBeCloseTo(1, 12)
    expect(offCenter.cpk).toBeCloseTo(0.5, 12)
    expect(offCenter.cpu).toBeCloseTo(0.5, 12)
    expect(offCenter.cpl).toBeCloseTo(1.5, 12)
    expect(offCenter.ppm).toBeCloseTo(66810.59894198281, 5)
    expect(offCenter.ppmAbove).toBeGreaterThan(offCenter.ppmBelow)
  })

  it('goes negative when the mean is outside the specification', () => {
    expect(capability({ lsl: 9, usl: 11, mean: 11.5, sigma: 0.5 }).cpk).toBeCloseTo(-1 / 3, 12)
  })
})

describe('normal area', () => {
  it('is the probability between two bounds', () => {
    expect(normalArea(0, 1, -1, 1)).toBeCloseTo(0.6826894921370859, 13)
    expect(normalArea(0, 1, -1.96, 1.96)).toBeCloseTo(0.950004209703559, 13)
    expect(normalArea(12, 2, 10, 13)).toBeCloseTo(0.532807207342556, 13)
    // The bounds in either order.
    expect(normalArea(12, 2, 13, 10)).toBeCloseTo(0.532807207342556, 13)
  })
})

describe('sample means of a skewed population', () => {
  const draws = exponentialDraws(3, 10, 400, 50)

  it('draws from an exponential population with the given mean', () => {
    expect(draws).toHaveLength(400)
    expect(draws.every((row) => row.length === 50 && row.every((v) => v > 0))).toBe(true)
    const all = draws.flat()
    expect(mean(all)).toBeGreaterThan(9.7)
    expect(mean(all)).toBeLessThan(10.3)
    // For an exponential population, σ = μ.
    expect(standardDeviation(all)).toBeGreaterThan(9.5)
    expect(standardDeviation(all)).toBeLessThan(10.5)
  })

  it('reuses the same draws as n grows, and their spread follows the standard error σ/√n', () => {
    for (const n of [1, 4, 16, 50]) {
      const means = sampleMeans(draws, n)
      expect(means).toHaveLength(400)
      const se = 10 / Math.sqrt(n)
      expect(Math.abs(mean(means) - 10)).toBeLessThan(3 * (se / Math.sqrt(400)) + 0.05)
      expect(standardDeviation(means) / se).toBeGreaterThan(0.88)
      expect(standardDeviation(means) / se).toBeLessThan(1.12)
    }
    expect(sampleMeans(draws, 1)[7]).toBe(draws[7][0])
    expect(sampleMeans(draws, 3)[7]).toBeCloseTo((draws[7][0] + draws[7][1] + draws[7][2]) / 3, 12)
  })

  it('loses its skew as n grows (skewness 2/√n for an exponential population)', () => {
    expect(skewness(sampleMeans(draws, 1))).toBeGreaterThan(1.3)
    expect(skewness(sampleMeans(draws, 50))).toBeLessThan(0.6)
    expect(skewness([1, 2, 3])).toBeCloseTo(0, 12)
    // Fisher–Pearson adjusted sample skewness, as Minitab and Excel's SKEW report it.
    expect(skewness([1, 2, 3, 10])).toBeCloseTo(1.7636326148038877, 12)
  })
})

describe('correlated pairs', () => {
  it('have exactly the asked-for correlation, with the same x for every r', () => {
    const base = correlatedPairs(9, 50, 0)
    for (const r of [-0.95, -0.4, 0, 0.5, 0.95]) {
      const { x, y } = correlatedPairs(9, 50, r)
      expect(x).toEqual(base.x)
      expect(pearson(x, y)).toBeCloseTo(r, 12)
      expect(mean(y)).toBeCloseTo(0, 12)
      expect(standardDeviation(y)).toBeCloseTo(1, 12)
    }
  })

  it('fits a least-squares line', () => {
    const fit = leastSquares([1, 2, 3, 4], [3, 5, 7, 9])
    expect(fit.slope).toBeCloseTo(2, 12)
    expect(fit.intercept).toBeCloseTo(1, 12)
    expect(pearson([1, 2, 3], [3, 2, 1])).toBeCloseTo(-1, 12)
  })
})
