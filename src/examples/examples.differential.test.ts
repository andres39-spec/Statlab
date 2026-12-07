// @vitest-environment node
// Help › Examples in Rust (crates/statlab-report/src/examples/, R6) beside v1's TypeScript: every
// example's columns, notes and steps in both languages, its worksheet with the calculated column,
// and the finished project, its report's input and its .statlab file, byte for byte. The analyses
// themselves run in the Rust engine, as differentialProjects.ts runs them, and the Rust is given
// the entries v1 made of them, so everything around them is compared exactly.
import { describe, expect, it } from 'vitest'
import { analysisRun } from '../analyses/commands'
import type { RustCall } from '../engine/protocol'
import { projectToJson } from '../files/project'
import type { Lang } from '../i18n/i18n'
import { differences } from '../node/rustData'
import { runRust } from '../node/rustEngine'
import { runReport } from '../node/rustReport'
import { checkStep } from '../recipes/recipe'
import { buildExample, columnNames, EXAMPLE_AUTHOR, examplePaper, exampleRegional, exampleWorksheet } from './build'
import { examplePath, type Example } from './example'
import { EXAMPLES, EXAMPLES_DATE } from './examples'

const LANGS: Lang[] = ['en', 'es']
const EXTENSIONS = ['.statlab', '.pdf', '.html'] as const
const APP = 'abc1234'

const same = (typescript: unknown, rust: unknown) => expect(differences(typescript, rust)).toEqual([])
const both = <T>(make: (lang: Lang) => T) => ({ en: make('en'), es: make('es') })

/** An example as the Rust's `example.list` describes it. */
function described(example: Example) {
  return {
    id: example.id,
    file: example.file,
    title: example.title,
    summary: example.summary,
    givens: example.givens,
    paths: both((lang) => EXTENSIONS.map((extension) => examplePath(example, lang, extension))),
    columns: example.columns.map((column) => ({
      key: column.key,
      name: column.name,
      type: column.type,
      values: column.values === undefined ? null : both((lang) => (typeof column.values === 'function' ? column.values(lang) : column.values)),
      formula: column.formula ? both((lang) => column.formula?.(columnNames(example, lang))) : null,
    })),
    items: example.items.map((item) =>
      item.kind === 'step' ? { kind: 'step', command: item.command, settings: both((lang) => item.settings(columnNames(example, lang), lang)) } : item,
    ),
  }
}

/** Each step's run in the Rust engine, in order, as the app would run it. */
function rustCalls(example: Example, lang: Lang): RustCall[] {
  const { worksheet } = exampleWorksheet(example, lang)
  const column = columnNames(example, lang)
  return example.items.flatMap((item) => {
    if (item.kind !== 'step') return []
    const check = checkStep({ command: item.command, settings: item.settings(column, lang) }, worksheet)
    if (!check.ok || check.kind !== 'analysis') throw new Error(`${example.id}: ${item.command} does not check`)
    return [analysisRun(check.id, worksheet, check.settings as never, exampleRegional(lang)).rust]
  })
}

describe('Help › Examples in Rust', () => {
  it('describes every example as v1 does: files, columns, values, notes and steps in both languages', () => {
    const rust = runReport('example.list', {}) as { examples: unknown[]; date: number; author: string }
    same(EXAMPLES.map(described), rust.examples)
    expect(rust.date).toBe(EXAMPLES_DATE.getTime())
    expect(rust.author).toBe(EXAMPLE_AUTHOR)
  })

  describe.each(EXAMPLES.flatMap((example) => LANGS.map((lang) => [example.id, lang, example] as const)))('%s (%s)', (_, lang, example) => {
    it('makes the same worksheet, calculated column, regional settings and paper', () => {
      const { worksheet, formulas } = exampleWorksheet(example, lang)
      const rust = runReport('example.worksheet', { example: example.id, lang })
      same({ worksheet, formulas: Object.fromEntries(formulas), regional: exampleRegional(lang), paper: examplePaper(lang) }, rust)
    })

    it('makes the same project, report and project file from the same results', async () => {
      const calls = rustCalls(example, lang)
      let next = 0
      const runScript = async () => runRust(calls[next++])
      const built = await buildExample(example, lang, { runScript, now: EXAMPLES_DATE })
      expect(next).toBe(calls.length)
      // The entries v1 made, with ids the Rust must replace as v1 does.
      const entries = built.content.output.filter((entry) => entry.kind === 'analysis').map((entry) => ({ ...entry, id: 'from-v1' }))
      const rust = runReport('example.project', { example: example.id, lang, entries: JSON.stringify(entries), now: EXAMPLES_DATE.getTime(), app: APP }) as {
        content: unknown
        report: unknown
        paper: string
        file: string
      }
      same(built.content, rust.content)
      same({ ...built.report, now: built.report.now.toISOString(), learnLink: undefined }, rust.report)
      expect(rust.paper).toBe(examplePaper(lang))
      expect(rust.file).toBe(projectToJson(built.content, { now: EXAMPLES_DATE, savedBy: EXAMPLE_AUTHOR, app: APP }))
    })
  })

  it('stops where v1 stops: a step that fails, and too few results', async () => {
    const [shafts] = EXAMPLES
    const failed = { kind: 'analysis', status: { state: 'failed', reason: 'python', message: 'no' } }
    await expect(buildExample(shafts, 'en', { runScript: async () => Promise.reject(new Error('no')), now: EXAMPLES_DATE })).rejects.toThrow(
      'Example shaft-diameters (en): stat.basic.descriptive failed: {"state":"failed","reason":"python","message":"no"}',
    )
    expect(() => runReport('example.project', { example: shafts.id, lang: 'en', entries: JSON.stringify([failed]) })).toThrow(
      'Example shaft-diameters (en): stat.basic.descriptive failed: {"state":"failed","reason":"python","message":"no"}',
    )
    expect(() => runReport('example.project', { example: shafts.id, lang: 'en', entries: '[]' })).toThrow('Too few entries')
  })
})
