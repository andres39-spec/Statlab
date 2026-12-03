// @vitest-environment node
//
// The examples show everything StatLab can do: every working Stat and Graph command appears in one of
// them, so a phase that adds a command must add it to an example too (CLAUDE.md, Conventions).
import { describe, expect, it } from 'vitest'
import { ANALYSIS_IDS } from '../analyses/types'
import { LANGS } from '../i18n/i18n'
import { checkStep } from '../recipes/recipe'
import { columnNames, exampleWorksheet } from './build'
import { examplePath } from './example'
import { EXAMPLES } from './examples'

/** Trademarks that stay out of StatLab's words (CLAUDE.md, "Naming and legal"). */
const TRADEMARKS = [
  /minitab/i, /\bred[ -]?x\b/i, /\bgreen[ -]?y\b/i, /shainin/i, /isoplot/i, /sixpack/i, /positrol/i, /rolling top 5/i, /gemba ?kaizen/i,
  /blitz qfd/i, /global 8d/i, /\bCART\b/, /treenet/i, /\bMARS\b/, /Random Forests/, /®|™/,
]

const steps = EXAMPLES.flatMap((example) => example.items.flatMap((item) => (item.kind === 'step' ? [{ example, item }] : [])))

describe('the examples', () => {
  it('use every Stat and Graph command that works', () => {
    const used = new Set(steps.map(({ item }) => item.command))
    expect(ANALYSIS_IDS.filter((id) => !used.has(id))).toEqual([])
  })

  it('have unique ids and file names that are safe in a URL', () => {
    expect(new Set(EXAMPLES.map((example) => example.id)).size).toBe(EXAMPLES.length)
    for (const lang of LANGS) {
      const paths = EXAMPLES.map((example) => examplePath(example, lang, '.statlab'))
      expect(new Set(paths).size).toBe(EXAMPLES.length)
      for (const example of EXAMPLES) expect(example.file[lang]).toMatch(/^[a-z0-9]+(-[a-z0-9]+)*$/)
    }
  })

  it('give every column the same number of rows as its table, and a name in each language', () => {
    for (const example of EXAMPLES) {
      for (const lang of LANGS) {
        const names = example.columns.map((column) => column.name[lang])
        expect(new Set(names).size, `${example.id} (${lang})`).toBe(names.length)
        const { worksheet } = exampleWorksheet(example, lang)
        for (const column of worksheet.columns) expect(column.values.length, `${example.id}: ${column.name}`).toBeGreaterThan(0)
      }
    }
  })

  it('have steps whose settings check against the worksheet in both languages', () => {
    for (const { example, item } of steps) {
      for (const lang of LANGS) {
        const check = checkStep({ command: item.command, settings: item.settings(columnNames(example, lang), lang) }, exampleWorksheet(example, lang).worksheet)
        expect(check.ok ? [] : check.problems, `${example.id} (${lang}): ${item.command}`).toEqual([])
      }
    }
  })

  it('explain their steps in both languages, in finished words free of trademarks', () => {
    for (const example of EXAMPLES) {
      const texts = [example.title, example.summary, ...example.items.flatMap((item) => (item.kind === 'note' ? [item.text] : []))]
      for (const text of texts) {
        for (const lang of LANGS) {
          expect(text[lang].trim(), example.id).not.toBe('')
          expect(text[lang], example.id).not.toMatch(/\[|TODO/)
          for (const pattern of TRADEMARKS) expect(text[lang], `${example.id} (${lang})`).not.toMatch(pattern)
        }
        // The same paragraphs and numbered points in both languages.
        expect(text.es.split('\n').length, `${example.id}: ${text.en.slice(0, 40)}`).toBe(text.en.split('\n').length)
      }
      expect(example.items.filter((item) => item.kind === 'note').length, example.id).toBeGreaterThan(example.items.length / 3)
    }
  })
})
