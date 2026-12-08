// @vitest-environment node
// The file for AI assistants in Rust (crates/statlab-report/src/examples/ai_file.rs, R6) beside v1's
// TypeScript, byte for byte: the whole file for every way it is reached (chat, MCP, the default),
// with and without statistics, in both languages, for an empty worksheet and seeded random ones
// (names with quotes, backslashes and emoji, columns without names or values, and more columns and
// rows than a recipe may bring); the template filler on random templates, its errors included;
// and the pieces the file is made of: the example recipe, the notes and rules, the menus, the words
// and the numbers as Intl.NumberFormat writes them.
import learnSummaries from 'virtual:learn-summaries'
import { describe, expect, it } from 'vitest'
import { ANALYSIS_IDS } from '../analyses/types'
import { MENUS, type MenuEntry } from '../app/menus'
import { PARAMETER_IDS } from '../data/distributionCatalog'
import { anyNumber, int, pick, randomColumn } from '../data/differentialInputs'
import { createRandom, type Random } from '../data/random'
import type { Column, Worksheet } from '../data/worksheet'
import { PARAMETER_LABELS } from '../i18n/distributionText'
import type { Lang } from '../i18n/i18n'
import { recipes } from '../i18n/recipeStrings'
import { differences } from '../node/rustData'
import { runReport } from '../node/rustReport'
import { aiExample } from './aiExample'
import { aiFile, fillTemplate } from './aiFile'
import { NO_RULES, NOTES, RULES } from './docs'
import { recipeText } from './recipe'
import { MAX_DATA_COLUMNS, MAX_DATA_VALUES } from './recipeData'

const LANGS: Lang[] = ['en', 'es']
const VIAS = ['chat', 'mcp', undefined] as const
const same = (typescript: unknown, rust: unknown) => expect(differences(typescript, rust)).toEqual([])

/** What a function returns, or the message it throws. */
function outcome(make: () => unknown): { value: unknown } | { error: string } {
  try {
    return { value: make() }
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) }
  }
}

const NAMES = ['', '', 'Width', 'Lot "A"', 'C:\\data\\run', 'Tension 😀', "O'Brien", 'Ñandú', 'C3', 'a`b', ' spaced ', 'Width']

/** A worksheet as someone might fill it: v1's random columns under names that need quoting, and some left empty. */
function randomWorksheet(random: Random): Worksheet {
  const columns: Column[] = Array.from({ length: int(random, 0, 7) }, () => {
    const column = randomColumn(random)
    const name = pick(random, NAMES)
    return random.next() < 0.15 ? { ...column, name, values: [] } : { ...column, name }
  })
  return { columns }
}

/** Many columns, or many rows: more than a recipe's data may hold. */
function largeWorksheets(): Worksheet[] {
  const random = createRandom(31)
  const wide: Worksheet = {
    columns: Array.from({ length: MAX_DATA_COLUMNS + 5 }, (_, index) => ({
      name: index % 7 === 0 ? '' : `Col ${index}`,
      type: 'numeric',
      values: Array.from({ length: 3 }, () => (random.next() < 0.2 ? null : int(random, -50, 50) / 4)),
    })),
  }
  const long: Worksheet = {
    columns: [
      { name: 'Reading', type: 'numeric', values: Array.from({ length: MAX_DATA_VALUES + 3 }, (_, index) => (index % 97 === 0 ? null : (index % 1000) / 8)) },
      { name: 'Day', type: 'date', values: Array.from({ length: 1000 }, (_, index) => index * 86_400_000) },
      { name: 'Note', type: 'text', values: ['a', 'b', null, 'a'] },
    ],
  }
  return [wide, long]
}

describe('the file for AI assistants in Rust', () => {
  const write = (worksheet: Worksheet, lang: Lang, statistics: boolean, via: (typeof VIAS)[number]) => {
    const options = { worksheet, lang, statistics, build: 'abc1234', date: '2026-12-07', ...(via ? { via } : {}) }
    const typescript = aiFile(options)
    const rust = runReport('aiFile.write', { ...options, summaries: learnSummaries })
    expect(rust).toBe(typescript)
  }

  it.each(LANGS)('writes the same file for an empty worksheet, every way it is reached (%s)', (lang) => {
    for (const via of VIAS) for (const statistics of [false, true]) write({ columns: [] }, lang, statistics, via)
  })

  it('writes the same file for seeded random worksheets', () => {
    const random = createRandom(2026)
    for (let trial = 0; trial < 60; trial++) {
      write(randomWorksheet(random), pick(random, LANGS), random.next() < 0.6, pick(random, VIAS))
    }
  })

  it('writes the same file for worksheets with more columns and rows than a recipe may bring', () => {
    for (const worksheet of largeWorksheets()) for (const lang of LANGS) write(worksheet, lang, true, 'chat')
  })

  it('fills random templates as v1 does, and fails where v1 fails', () => {
    const random = createRandom(7)
    const lines = [
      '<!-- if a -->',
      '<!-- if !a -->',
      '<!-- if b -->',
      '<!-- if !c -->',
      '<!-- end -->',
      '<!-- end -->',
      '<!-- if zz -->',
      '<!--if a-->',
      '<!-- if a --> ',
      '<!-- end --> ',
      '',
      '',
      '',
      'Plain text',
      'Value {{x}} and {{y}}.',
      '{{x}}{{x}}',
      '{{ x }} {x} {{x-y}}',
      '{{z}}',
      '{{é}}',
      'A line\r',
      '$& and $1',
    ]
    const results: unknown[] = []
    for (let trial = 0; trial < 3000; trial++) {
      const template = Array.from({ length: int(random, 0, 14) }, () => pick(random, lines)).join('\n')
      const flags: [string, boolean][] = ['a', 'b', 'c'].filter(() => random.next() < 0.9).map((name) => [name, random.next() < 0.5])
      const values: [string, string][] = ['x', 'y', 'z']
        .filter((name) => name !== 'z' || random.next() < 0.3)
        .map((name) => [name, pick(random, ['', 'v', '$&', '\n\n\n', '{{y}}', 'ü 😀'])])
      const typescript = outcome(() => fillTemplate(template, Object.fromEntries(flags), Object.fromEntries(values)))
      const rust = outcome(() => runReport('aiFile.fillTemplate', { template, flags, values }))
      expect(rust, template).toEqual(typescript)
      results.push(typescript)
    }
    // Both ways out are tried often.
    expect(results.filter((result) => 'error' in (result as object)).length).toBeGreaterThan(300)
    expect(results.filter((result) => 'value' in (result as object)).length).toBeGreaterThan(300)
  })

  it.each(LANGS)('writes the same example recipe (%s)', (lang) => {
    expect(runReport('aiFile.example', { lang })).toBe(recipeText(aiExample(lang)))
  })

  it('has the same notes and rules for every command', () => {
    const rust = runReport('aiFile.docs', {})
    same(
      {
        commands: Object.fromEntries(ANALYSIS_IDS.map((id) => [id, { notes: NOTES[id], rules: RULES[id] ?? null }])),
        noRules: NO_RULES,
      },
      rust,
    )
  })

  // The Rust tree's shortcuts, which only the shell uses, are checked in its menus.rs.
  it('has the same menus', () => {
    const plain = (entry: MenuEntry): unknown => {
      if (entry.kind === 'separator') return { kind: 'separator' }
      if (entry.kind === 'submenu') return { kind: 'submenu', id: entry.id, label: entry.label, children: entry.children.map(plain) }
      return { kind: 'leaf', id: entry.id, label: entry.label, ...(entry.phase ? { phase: entry.phase } : {}) }
    }
    same(MENUS.map(plain), runReport('aiFile.menus', {}))
  })

  it('has the same words', () => {
    same(
      { recipes: Object.entries(recipes), parameterLabels: PARAMETER_IDS.map((id) => [id, PARAMETER_LABELS[id]]) },
      runReport('aiFile.words', {}),
    )
  })

  it.each(LANGS)('writes numbers as Intl.NumberFormat does (%s)', (lang) => {
    const random = createRandom(lang === 'en' ? 11 : 12)
    const numbers = [
      ...Array.from({ length: 20000 }, () => anyNumber(random)),
      ...[0, -0, NaN, Infinity, -Infinity, 0.0005, 0.0015, 0.0025, 1.0005, -1.0005, 2.675, 1e21, 1e-7, 999.9995, 999999.9995, MAX_DATA_COLUMNS, MAX_DATA_VALUES],
    ]
    const input = numbers.map((value) => (Number.isFinite(value) && !Object.is(value, -0) ? value : Object.is(value, -0) ? '-0' : String(value)))
    const format = new Intl.NumberFormat(lang === 'es' ? 'es-MX' : 'en-US')
    const rust = runReport('aiFile.numberFormat', { lang, values: input }) as string[]
    const mismatches = numbers.flatMap((value, index) => (rust[index] === format.format(value) ? [] : [[value, format.format(value), rust[index]]]))
    expect(mismatches).toEqual([])
  })
})
