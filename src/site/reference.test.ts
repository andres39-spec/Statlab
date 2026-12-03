// The Learn reference pages' generated parts: the control chart constants against the published
// table, and the bilingual glossary.
import { describe, expect, it } from 'vitest'
import { GLOSSARY } from './glossary'
import { controlConstants, ReferenceBlockError, renderConstants, renderGlossary } from './reference'

// Montgomery, Introduction to Statistical Quality Control, Appendix VI, and the NIST/SEMATECH
// e-Handbook, section 6.3.2: A2, A3, c4, B3, B4, d2, d3, D3, D4 for n = 2 to 10, and n = 15, 20, 25.
const PUBLISHED: Record<number, number[]> = {
  2: [1.88, 2.659, 0.7979, 0, 3.267, 1.128, 0.853, 0, 3.267],
  3: [1.023, 1.954, 0.8862, 0, 2.568, 1.693, 0.888, 0, 2.574],
  4: [0.729, 1.628, 0.9213, 0, 2.266, 2.059, 0.88, 0, 2.282],
  5: [0.577, 1.427, 0.94, 0, 2.089, 2.326, 0.864, 0, 2.114],
  6: [0.483, 1.287, 0.9515, 0.03, 1.97, 2.534, 0.848, 0, 2.004],
  7: [0.419, 1.182, 0.9594, 0.118, 1.882, 2.704, 0.833, 0.076, 1.924],
  8: [0.373, 1.099, 0.965, 0.185, 1.815, 2.847, 0.82, 0.136, 1.864],
  9: [0.337, 1.032, 0.9693, 0.239, 1.761, 2.97, 0.808, 0.184, 1.816],
  10: [0.308, 0.975, 0.9727, 0.284, 1.716, 3.078, 0.797, 0.223, 1.777],
  15: [0.223, 0.789, 0.9823, 0.428, 1.572, 3.472, 0.756, 0.347, 1.653],
  20: [0.18, 0.68, 0.9869, 0.51, 1.49, 3.735, 0.729, 0.415, 1.585],
  25: [0.153, 0.606, 0.9896, 0.565, 1.435, 3.931, 0.708, 0.459, 1.541],
}
const KEYS = ['A2', 'A3', 'c4', 'B3', 'B4', 'd2', 'd3', 'D3', 'D4'] as const

describe('control chart constants', () => {
  it.each(Object.entries(PUBLISHED))('n = %s match the published table', (n, published) => {
    const row = controlConstants(Number(n))
    KEYS.forEach((key, k) => {
      const decimals = key === 'c4' ? 4 : 3
      // Published tables round each constant, and a few derive D4 from d2 and d3 already rounded:
      // n = 3 prints 1 + 3(0.888)/1.693 = 2.574, where the exact value is 2.5746. One unit in the last
      // place covers both.
      expect(Math.abs(row[key] - published[k]), `${key}(${n}) = ${row[key]}`).toBeLessThanOrEqual(10 ** -decimals * (key === 'D4' && n === '3' ? 1 : 0.5) + 1e-12)
    })
    expect(row.E2).toBeCloseTo(3 / row.d2, 12)
  })

  it('derives every constant from d2, d3 and c4 by its definition', () => {
    const { n, d2, d3, c4, A2, A3, B3, B4, D3, D4, E2 } = controlConstants(12)
    expect(A2).toBeCloseTo(3 / (d2 * Math.sqrt(n)), 14)
    expect(A3).toBeCloseTo(3 / (c4 * Math.sqrt(n)), 14)
    expect(B4).toBeCloseTo(1 + (3 * Math.sqrt(1 - c4 * c4)) / c4, 14)
    expect(B3).toBeCloseTo(1 - (3 * Math.sqrt(1 - c4 * c4)) / c4, 14)
    expect(D4).toBeCloseTo(1 + (3 * d3) / d2, 14)
    expect(D3).toBeCloseTo(1 - (3 * d3) / d2, 14)
    expect(E2).toBeCloseTo(3 / d2, 14)
    // Lower factors that would come out negative are 0: a range or standard deviation has no lower limit.
    expect(controlConstants(5).B3).toBe(0)
    expect(controlConstants(6).D3).toBe(0)
  })

  it('renders a table for the sizes asked for, and refuses others', () => {
    const html = renderConstants('{"from": 2, "to": 4}', 'en')
    expect(html).toContain('<th scope="col">A₂</th>')
    expect(html.match(/<tr>/g)).toHaveLength(4)
    expect(html).toContain('<th scope="row">2</th><td>1.8800</td><td>2.6587</td><td>0.7979</td><td>0</td><td>3.2665</td>')
    expect(renderConstants('{"from": 2, "to": 3}', 'es')).toContain('Constantes de las gráficas de control')
    expect(() => renderConstants('{"from": 1, "to": 3}', 'en')).toThrow(ReferenceBlockError)
    expect(() => renderConstants('{"from": 2, "to": 200}', 'en')).toThrow(/2 to 50/)
    expect(() => renderConstants('{"to": 5}', 'en')).toThrow(ReferenceBlockError)
  })
})

describe('glossary', () => {
  const resolve = (id: string) => `/learn/${id}/`

  it('defines every term in both languages, once per language', () => {
    for (const lang of ['en', 'es'] as const) {
      const terms = GLOSSARY.map((entry) => entry.term[lang].toLowerCase())
      expect(new Set(terms).size, `${lang}: ${terms.filter((t, i) => terms.indexOf(t) !== i)}`).toBe(terms.length)
      for (const entry of GLOSSARY) {
        expect(entry.term[lang].trim()).not.toBe('')
        expect(entry.text[lang].length).toBeGreaterThan(20)
      }
    }
  })

  it('lists the terms alphabetically, each with its other-language name and a link to learn more', () => {
    const html = renderGlossary('', 'es', resolve)
    const terms = [...html.matchAll(/<dt id="[^"]+">([^<]+)</g)].map((m) => m[1])
    expect(terms.length).toBe(GLOSSARY.length)
    expect([...terms].sort(new Intl.Collator('es').compare)).toEqual(terms)
    expect(html).toContain('<dt id="principio-de-pareto">Principio de Pareto <span class="glossary__other" lang="en">Pareto principle</span></dt>')
    expect(html).toMatch(/<dt id="media">Media <span class="glossary__other" lang="en">Mean<\/span><\/dt>\s*<dd><p>El promedio: la suma de los valores dividida entre N\./)
    expect(html).toContain('<a href="/learn/descriptive-statistics/">')
    // Placeholders are filled in.
    expect(html).not.toMatch(/\{[a-z]+\}/)
  })

  it('reports a link to an article that does not exist', () => {
    expect(() => renderGlossary('', 'en', () => undefined)).toThrow(ReferenceBlockError)
  })
})
