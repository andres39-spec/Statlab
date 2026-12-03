// What an example project is made of: its data, as columns named in each language, and its story,
// as notes and analyses in the order they appear in the Output pane. The site's build runs every
// analysis (src/examples/build.ts) and publishes each example as a project file and a report.
import type { Json } from '../analyses/shape'
import type { AnalysisId } from '../analyses/types'
import type { CellValue, ColumnType } from '../data/worksheet'
import type { Lang, Localized } from '../i18n/i18n'

/** A column's name in the example's language, by the key the example gives it. */
export type ColumnName = (key: string) => string

export interface ExampleColumn {
  key: string
  name: Localized
  type: ColumnType
  /** The values, the same in both languages or each language's own (text such as defect names). */
  values?: readonly CellValue[] | ((lang: Lang) => readonly CellValue[])
  /** A Calc › Calculator formula that makes the column from the others, logged as the app logs it. */
  formula?: (column: ColumnName) => string
}

export type ExampleItem =
  | { kind: 'note'; text: Localized }
  /** Where the Calc › Calculator message for a formula column goes in the log. */
  | { kind: 'calculation'; column: string }
  | { kind: 'step'; command: AnalysisId; settings: (column: ColumnName, lang: Lang) => Record<string, Json> }

export interface Example {
  id: string
  /** The published files' name, without extension, in each language. */
  file: Localized
  title: Localized
  /** Two or three sentences: the story and what it shows. */
  summary: Localized
  columns: readonly ExampleColumn[]
  items: readonly ExampleItem[]
  /**
   * Numbers the notes take from the story rather than from a result, such as a specification limit
   * or a cost, written as the notes write them. Every other number a note quotes must be one that a
   * result shows (src/node/examples.python.test.ts), so the notes cannot drift from the results.
   */
  givens: readonly string[]
}

export const note = (en: string, es: string): ExampleItem => ({ kind: 'note', text: { en, es } })
export const calculation = (column: string): ExampleItem => ({ kind: 'calculation', column })
export const step = (command: AnalysisId, settings: (column: ColumnName, lang: Lang) => Record<string, Json>): ExampleItem => ({ kind: 'step', command, settings })

/** Where an example's files are published, from the site's root. */
export const examplePath = (example: Pick<Example, 'file'>, lang: Lang, extension: '.statlab' | '.pdf' | '.html') =>
  `/examples/${lang}/${example.file[lang]}${extension}`
