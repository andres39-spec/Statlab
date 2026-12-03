// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { DEMO_TYPES, DemoError, formatList, formatPoints, parseDemo, renderDemo } from './demos'

const json = (spec: object) => JSON.stringify(spec)
const count = (text: string, pattern: RegExp) => (text.match(pattern) ?? []).length

const EXAMPLES: Record<string, object> = {
  'control-shift': { type: 'control-shift', title: 'Fill weight after a change', mean: 500, sigma: 1.2, unit: 'g' },
  'xbar-subgroup': { type: 'xbar-subgroup', title: 'Subgroup size and the Xbar chart' },
  capability: { type: 'capability', title: 'Shaft diameter', lsl: 24.95, usl: 25.05, unit: 'mm' },
  'normal-area': { type: 'normal-area', title: 'Area under the normal curve' },
  'sample-means': { type: 'sample-means', title: 'Means of samples from a skewed population', unit: 'min' },
  correlation: { type: 'correlation', title: 'Correlation and the least-squares line' },
}

describe('parseDemo', () => {
  it('knows every type', () => {
    expect(DEMO_TYPES).toEqual(Object.keys(EXAMPLES))
    for (const spec of Object.values(EXAMPLES)) expect(parseDemo(json(spec)).title).toBeTruthy()
  })

  it('explains what is wrong with a demo block', () => {
    const fails = (text: string, message: string) => expect(() => parseDemo(text)).toThrow(message)
    expect(() => parseDemo('{oops')).toThrow(DemoError)
    fails('{oops', 'not valid JSON')
    fails('[1]', 'must be a JSON object')
    fails(json({ type: 'spinner', title: 'T' }), `"type" must be one of ${DEMO_TYPES.join(', ')}`)
    fails(json({ type: 'capability' }), '"title" is required')
    fails(json({ type: 'capability', title: 'T', lsI: 1 }), 'unknown setting "lsI" for a capability demo; the settings are')
    fails(json({ type: 'capability', title: 'T', lsl: 10, usl: 9 }), '"lsl" must be less than "usl"')
    fails(json({ type: 'capability', title: 'T', lsl: 9, usl: 11, mean: 12 }), '"mean" must be a number from 9 to 11')
    fails(json({ type: 'capability', title: 'T', sigma: -1 }), '"sigma" must be a number more than 0')
    fails(json({ type: 'control-shift', title: 'T', shift: 4 }), '"shift" must be a number from -3 to 3 in steps of 0.1')
    fails(json({ type: 'control-shift', title: 'T', shift: 1.25 }), '"shift" must be a number from -3 to 3 in steps of 0.1')
    fails(json({ type: 'control-shift', title: 'T', drift: 0.015 }), '"drift" must be a number from 0 to 0.2 in steps of 0.01')
    fails(json({ type: 'control-shift', title: 'T', seed: 1.5 }), '"seed" must be a whole number from 0 to 4294967295')
    fails(json({ type: 'control-shift', title: 'T', unit: 3 }), '"unit" must be text')
    fails(json({ type: 'xbar-subgroup', title: 'T', n: 11 }), '"n" must be a whole number from 2 to 10')
    fails(json({ type: 'xbar-subgroup', title: 'T', shift: 0 }), '"shift" must not be 0')
    fails(json({ type: 'normal-area', title: 'T', lower: 2, upper: 1 }), '"lower" must not be more than "upper"')
    fails(json({ type: 'normal-area', title: 'T', min: 5, max: 1 }), '"min" must be less than "max"')
    fails(json({ type: 'sample-means', title: 'T', n: 0 }), '"n" must be a whole number from 1 to 50')
    fails(json({ type: 'correlation', title: 'T', r: 1 }), '"r" must be a number from -0.95 to 0.95 in steps of 0.05')
    fails(json({ type: 'correlation', title: 'T', r: 0.82 }), '"r" must be a number from -0.95 to 0.95 in steps of 0.05')
    fails(json({ type: 'normal-area', title: 'T', lower: -1.9600001 }), '"lower" has more decimals than its slider can show')
  })

  it('starts every slider exactly where the settings put it, with finer steps when they need them', () => {
    const start = (spec: object) => Object.fromEntries(parseDemo(json(spec)).sliders('en').map((s) => [s.name, s]))
    const z = start({ type: 'normal-area', title: 'T', lower: -1.96, upper: 1.96 })
    expect([z.lower.value, z.upper.value, z.lower.step]).toEqual([-1.96, 1.96, 0.02])
    expect(renderDemo(json({ type: 'normal-area', title: 'T', lower: -1.96, upper: 1.96 }), 'en', 'd').html).toContain('P(−1.96 ≤ X ≤ 1.96) = 0.9500 (95.00%)')
    // The default bounds (mean ± sd) and mean sit on the grid from min = mean − 4 sd, whatever the sd.
    const odd = start({ type: 'normal-area', title: 'T', mean: 500, sd: 1.23 })
    expect([odd.mean.value, odd.sd.value, odd.lower.value, odd.upper.value]).toEqual([500, 1.23, 498.77, 501.23])
    // The default mean (the middle of the specification) and σ (tolerance/8, Cp = 1.33) for an awkward tolerance.
    const cap = start({ type: 'capability', title: 'T', lsl: 0, usl: 0.13 })
    expect([cap.mean.value, cap.sigma.value]).toEqual([0.065, 0.01625])
    const given = start({ type: 'capability', title: 'T', lsl: 24.95, usl: 25.05, mean: 25.0137, sigma: 0.0125 })
    expect(given.mean.value).toBe(25.0137)
    for (const slider of [...Object.values(z), ...Object.values(odd), ...Object.values(cap), ...Object.values(given)]) {
      expect((slider.max - slider.min) / slider.step).toBeLessThanOrEqual(5000)
    }
  })

  it('shows the mean and bounds of a normal-area demo with the decimals of their slider', () => {
    const html = renderDemo(json({ type: 'normal-area', title: 'T', mean: 500, sd: 1.2, lower: 498, upper: 502, min: 495, max: 505, unit: 'g' }), 'en', 'd').html
    expect(html).toContain('For a normal distribution with mean 500.0 g and σ = 1.200 g, P(498.0 ≤ X ≤ 502.0) = 0.9044 (90.44%).')
  })
})

describe('renderDemo', () => {
  it('draws every type in both languages, with sliders, a summary and no NaN', () => {
    for (const [type, spec] of Object.entries(EXAMPLES)) {
      for (const lang of ['en', 'es'] as const) {
        const { html, title } = renderDemo(json(spec), lang, 'demo-1')
        expect(title).toBe((spec as { title: string }).title)
        expect(html).toMatch(new RegExp(`^<figure class="demo demo--${type}" id="demo-1" data-lang="${lang}" data-demo="[^"]+">`))
        expect(html).toContain('<svg class="chart__svg"')
        expect(html).toContain('role="img" aria-labelledby="demo-1-chart" aria-describedby="demo-1-summary"')
        expect(html).toContain('<p class="demo__summary" id="demo-1-summary" aria-live="polite">')
        expect(html).toContain('<div class="demo__controls" role="group"')
        expect(html).toMatch(/<div class="demo__controls"[^>]* hidden>/)
        expect(count(html, /<input type="range"/g)).toBe(count(html, /<output /g))
        expect(count(html, /<label for="demo-1-/g)).toBe(count(html, /<input type="range"/g))
        expect(html).not.toMatch(/NaN|undefined|Infinity/)
      }
    }
  })

  it('labels the controls and values in the page language', () => {
    const en = renderDemo(json(EXAMPLES['control-shift']), 'en', 'd').html
    const es = renderDemo(json(EXAMPLES['control-shift']), 'es', 'd').html
    expect(en).toContain('>Mean shift</label>')
    expect(es).toContain('>Desplazamiento de la media</label>')
    expect(en).toContain('UCL=')
    expect(es).toContain('LCS=')
    expect(es).toContain('LCI=')
    expect(es).toContain('>Restablecer</button>')
    expect(es).toContain('aria-label="Ajustes de la demostración"')
  })

  it('gives each slider its range, step, value and a readable value with units', () => {
    const html = renderDemo(json({ type: 'control-shift', title: 'T', shift: 1.5 }), 'en', 'd').html
    expect(html).toContain('<input type="range" id="d-shift" name="shift" min="-3" max="3" step="0.1" value="1.5" aria-valuetext="+1.5σ">')
    expect(html).toContain('<output for="d-shift" id="d-shift-value" aria-live="off">+1.5σ</output>')
  })

  it('renders the same markup every time (server and browser use the same seeded data)', () => {
    for (const spec of Object.values(EXAMPLES)) expect(renderDemo(json(spec), 'en', 'x').html).toBe(renderDemo(json(spec), 'en', 'x').html)
  })

  it('escapes text', () => {
    const html = renderDemo(json({ type: 'normal-area', title: 'A < B & "C"', unit: '<mm>' }), 'en', 'd').html
    expect(html).toContain('A &lt; B &amp; &quot;C&quot;')
    expect(html).not.toContain('<mm>')
  })
})

describe('demo views', () => {
  const view = (spec: object, values: Record<string, number> = {}, lang: 'en' | 'es' = 'en') => {
    const demo = parseDemo(json(spec))
    const initial = Object.fromEntries(demo.sliders(lang).map((s) => [s.name, s.value]))
    return demo.view({ ...initial, ...values }, lang, 'd')
  }

  it('control-shift: the default process is stable, and a shift fires the tests on the new points', () => {
    const spec = { type: 'control-shift', title: 'T' }
    expect(view(spec).summary).toContain('No test fires')
    const shifted = view(spec, { shift: 2 })
    expect(shifted.summary).toMatch(/Test 1 \(a point beyond a control limit\) fires on points? [\d–, and]+\./)
    expect(shifted.summary).toMatch(/Test 2 \(9 points in a row on one side of the center line\) fires on points [\d–, and]+\./)
    expect(shifted.svg).toContain('class="c-flag"')
    expect(view(spec, { shift: 2 }, 'es').summary).toContain('La prueba 2 (9 puntos seguidos del mismo lado de la línea central) se activa en los puntos')
    expect(view(spec, {}, 'es').summary).toContain('Ninguna prueba se activa')
  })

  it('xbar-subgroup: larger subgroups tighten the limits and catch the shift', () => {
    const spec = { type: 'xbar-subgroup', title: 'T' }
    expect(view(spec, { n: 2 }).summary).toContain('0 of the 10 subgroups after the shift fall beyond a limit')
    const ten = view(spec, { n: 10 })
    expect(ten.summary).toContain('6 of the 10 subgroups after the shift fall beyond a limit')
    expect(ten.summary).toContain('56% chance')
    expect(ten.stats.find((s) => s.label === 'A₂')?.value).toBe('0.308')
    expect(view(spec, { n: 10 }, 'es').summary).toContain('6 de los 10 subgrupos después del cambio caen fuera de un límite')
  })

  it('capability: Cp and Cpk from the process, Pp and Ppk from the parts, PPM from the normal model', () => {
    const spec = { type: 'capability', title: 'T', lsl: 9, usl: 11 }
    const centered = view(spec, { mean: 10, sigma: 0.25 })
    const stat = (v: typeof centered, label: string) => v.stats.find((s) => s.label === label)?.value
    expect(stat(centered, 'Cp')).toBe('1.33')
    expect(stat(centered, 'Cpk')).toBe('1.33')
    expect(stat(centered, 'Expected PPM')).toBe('63.3')
    const off = view(spec, { mean: 10.5, sigma: 0.25 })
    expect(stat(off, 'Cpk')).toBe('0.67')
    expect(stat(off, 'Expected PPM')).toBe('22,750')
    expect(off.summary).toContain('Cpk is lower than Cp because the mean is 0.50 from the middle of the specification')
    expect(view(spec, { mean: 10, sigma: 0.25 }, 'es').summary).toContain('partes por millón')
  })

  it('normal-area: the probability between the bounds, with z-scores', () => {
    const spec = { type: 'normal-area', title: 'T' }
    const v = view(spec, { mean: 0, sd: 1, lower: -1.96, upper: 1.96 })
    expect(v.summary).toContain('P(−1.96 ≤ X ≤ 1.96) = 0.9500 (95.00%)')
    expect(v.svg).toContain('>95.00%</text>')
    expect(view(spec, { lower: 1, upper: -1 }).summary).toContain('P(−1.00 ≤ X ≤ 1.00) = 0.6827')
    expect(view(spec, {}, 'es').summary).toContain('Para una distribución normal con media 0.00 y σ = 1.00')
  })

  it('sample-means: the spread of the means follows the standard error', () => {
    const spec = { type: 'sample-means', title: 'T' }
    expect(view(spec, { n: 4 }).summary).toContain('the standard error σ/√n = 10.0/√4 = 5.00')
    expect(view(spec, { n: 25 }).summary).toContain('the standard error σ/√n = 10.0/√25 = 2.00')
    expect(view(spec, { n: 25 }, 'es').summary).toContain('el error estándar σ/√n = 10.0/√25 = 2.00')
  })

  it('correlation: r and R², with the direction', () => {
    const spec = { type: 'correlation', title: 'T' }
    expect(view(spec, { r: 0.8 }).summary).toBe('r = 0.80: as X increases, Y tends to increase. R² = 0.64, so the least-squares line explains 64% of the variation in Y.')
    expect(view(spec, { r: -0.5 }).summary).toContain('r = −0.50: as X increases, Y tends to decrease.')
    expect(view(spec, { r: 0 }).summary).toContain('r = 0.00: Y does not tend to rise or fall with X.')
    expect(view(spec, { r: 0.8 }, 'es').summary).toContain('R² = 0.64, así que la recta de mínimos cuadrados explica el 64% de la variación de Y.')
  })
})

describe('text helpers', () => {
  it('joins lists in each language', () => {
    expect(formatList(['a'], 'en')).toBe('a')
    expect(formatList(['a', 'b'], 'en')).toBe('a and b')
    expect(formatList(['a', 'b', 'c'], 'en')).toBe('a, b, and c')
    expect(formatList(['a', 'b', 'c'], 'es')).toBe('a, b y c')
  })

  it('numbers points from 1 and shortens runs', () => {
    expect(formatPoints([4], 'en')).toBe('point 5')
    expect(formatPoints([4, 5], 'en')).toBe('points 5 and 6')
    expect(formatPoints([0, 4, 5, 6, 7, 9], 'en')).toBe('points 1, 5–8, and 10')
    expect(formatPoints([4], 'es')).toBe('el punto 5')
    expect(formatPoints([0, 4, 5, 6], 'es')).toBe('los puntos 1 y 5–7')
  })
})
