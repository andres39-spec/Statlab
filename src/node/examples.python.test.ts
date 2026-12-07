// @vitest-environment node
//
// Builds every example in both languages with the real Python engine, as the site's build does, and
// checks that the story the notes tell is still what the results show: each number a note quotes is
// shown by a result (or is one of the example's givens), and the control charts flag the same points.
import { beforeAll, describe, expect, it } from 'vitest'
import type { ControlChartResult } from '../analyses/controlChartResult'
import { resultView } from '../analyses/view'
import config from '../engine/pyodide.json'
import { LANGS, type Lang } from '../i18n/i18n'
import { startEngine } from './engine'
import type { SavedEntry } from '../output/entries'
import { buildExample, exampleRegional, type BuiltExample } from '../examples/build'
import type { Example } from '../examples/example'
import { EXAMPLES, EXAMPLES_DATE } from '../examples/examples'

const prepared = decodeURIComponent(new URL(`../../node_modules/.statlab/pyodide/${config.version}/`, import.meta.url).pathname)
const built = new Map<string, BuiltExample>()
const key = (example: Example, lang: Lang) => `${example.id}/${lang}`

beforeAll(async () => {
  const engine = await startEngine(prepared)
  for (const example of EXAMPLES) {
    for (const lang of LANGS) built.set(key(example, lang), await buildExample(example, lang, { runScript: engine.run, now: EXAMPLES_DATE }))
  }
}, 300_000)

const done = (entries: readonly SavedEntry[]) => entries.flatMap((entry) => (entry.kind === 'analysis' && entry.status.state === 'done' ? [{ entry, result: entry.status.result }] : []))

/** Every number a result shows: its tables, its reading in words, its graphs' titles and keys. */
function shownNumbers(example: Example): number[] {
  const numbers: number[] = []
  for (const lang of LANGS) {
    for (const { result } of done(built.get(key(example, lang))!.content.output)) {
      const view = resultView(result, exampleRegional(lang), lang)
      const text = [...view.tables.flatMap((t) => [...t.table.head, ...t.table.rows.flat()]), ...view.explain, ...view.graphs.flatMap((g) => [g.title, g.key ?? ''])].join(' ')
      for (const match of text.matchAll(/\d+(?:\.\d+)?/g)) numbers.push(Number(match[0]))
    }
  }
  return numbers
}

/** The numbers a note quotes, as written: 0.507, 83,516, 3.29%. Small whole numbers (counts, days, subgroup numbers) are left out. */
function quotedNumbers(text: string): { written: string; value: number; decimals: number; percent: boolean }[] {
  const cleaned = text.replace(/^\d+\. /gm, '').replace(/\b\d{1,2}:\d{2}\b/g, '')
  return [...cleaned.matchAll(/(\d{1,3}(?:,\d{3})+|\d+)(\.\d+)?(%?)/g)]
    .map(([written, whole, fraction = '', percent]) => ({
      written: written.replace(/%$/, ''),
      value: Number(whole.replace(/,/g, '') + fraction),
      decimals: Math.max(0, fraction.length - 1),
      percent: percent === '%',
    }))
    .filter((n) => n.decimals > 0 || n.percent || n.value >= 100)
}

/** The control charts' failing points, numbered from 1 as the charts label them, by panel. */
function failures(example: Example, lang: Lang): string[] {
  return done(built.get(key(example, lang))!.content.output)
    .filter(({ result }) => result.kind === 'control-chart')
    .map(({ entry, result }) => {
      const panels = (result as ControlChartResult).rows[0].panels.map((panel) => {
        const points = panel.tests.flatMap(({ test, points }) => points.map((point) => `${point + 1} (${test})`))
        return `${panel.statistic}: ${points.join(', ') || 'none'}`
      })
      return `${entry.analysis}: ${panels.join('; ')}`
    })
}

describe('the examples, built with the Python engine', () => {
  it('run every step in both languages', () => {
    for (const example of EXAMPLES) {
      for (const lang of LANGS) {
        const output = built.get(key(example, lang))!.content.output
        expect(output.length, key(example, lang)).toBe(example.items.length)
        expect(done(output).length, key(example, lang)).toBe(example.items.filter((item) => item.kind === 'step').length)
      }
    }
  })

  it('quote only numbers that the results show', () => {
    for (const example of EXAMPLES) {
      const shown = shownNumbers(example)
      const matches = (n: ReturnType<typeof quotedNumbers>[number]) =>
        example.givens.includes(n.written) ||
        shown.some((value) => [value, ...(n.percent ? [value * 100] : [])].some((v) => Math.abs(v).toFixed(n.decimals) === n.value.toFixed(n.decimals)))
      for (const item of example.items) {
        if (item.kind !== 'note') continue
        for (const lang of LANGS) {
          const stray = quotedNumbers(item.text[lang]).filter((n) => !matches(n)).map((n) => n.written)
          expect(stray, `${example.id} (${lang}): “${item.text[lang].slice(0, 60)}…”`).toEqual([])
        }
      }
    }
  })

  it('flag the special causes the notes explain', () => {
    const expected: Record<string, string[]> = {
      'shaft-diameters': [
        'stat.control-charts.individuals.i-mr: i: none; mr: none',
        'stat.control-charts.subgroups.xbar-r: xbar: 19 (1); r: none',
        'stat.control-charts.subgroups.xbar: xbar: 19 (1), 24 (3)',
        'stat.control-charts.subgroups.r: r: none',
      ],
      'molding-defects': [
        'stat.control-charts.attributes.p: p: 17 (1)',
        'stat.control-charts.attributes.np: np: 17 (1)',
        'stat.control-charts.attributes.c: c: none',
        'stat.control-charts.attributes.u: u: none',
        'stat.control-charts.subgroups.xbar-s: xbar: none; s: none',
        'stat.control-charts.subgroups.s: s: none',
      ],
      'resin-strength': ['stat.control-charts.individuals.i: i: 22 (1)', 'stat.control-charts.individuals.mr: mr: 22 (1), 23 (1)'],
    }
    for (const example of EXAMPLES) {
      for (const lang of LANGS) expect(failures(example, lang), key(example, lang)).toEqual(expected[example.id])
    }
  })
})
