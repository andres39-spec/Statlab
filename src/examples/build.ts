// An example made real: its worksheet, every analysis run in Python, the notes between them, and
// the report a user would download, in one language. The site's build does this with Pyodide in
// Node (src/node/examples.ts) and the tests do it too, so an example that stops working fails CI.
import type { PythonOutcome, PythonScript } from '../engine/protocol'
import { commandTitle } from '../app/commandTitle'
import { learnLink } from '../app/learnLinks'
import { columnLabel } from '../data/format'
import { evaluateFormula } from '../data/formula'
import { storeColumn } from '../data/operations'
import { regionalFor, type Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { ProjectContent } from '../files/project'
import type { Lang } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { SavedEntry } from '../output/entries'
import { checkStep } from '../recipes/recipe'
import { runAnalysisEntry } from '../recipes/runSteps'
import { reportItems, type ReportInput } from '../report/document'
import { DEFAULT_REPORT, resolvePaper, type ReportSettings } from '../report/settings'
import type { ColumnName, Example } from './example'

/** Who signs the examples' notes and results. */
export const EXAMPLE_AUTHOR = 'StatLab'

/** The region each language's examples are written for: numbers, dates and paper size. */
export const EXAMPLE_LOCALE: Record<Lang, string> = { en: 'en-US', es: 'es-MX' }

export const exampleRegional = (lang: Lang): Regional => regionalFor(EXAMPLE_LOCALE[lang])
export const examplePaper = (lang: Lang) => resolvePaper('auto', [EXAMPLE_LOCALE[lang]])

/** An example's column names in one language, by key. */
export function columnNames(example: Example, lang: Lang): ColumnName {
  const names = new Map(example.columns.map((column) => [column.key, column.name[lang]]))
  return (key) => {
    const name = names.get(key)
    if (name === undefined) throw new Error(`Example ${example.id} has no column “${key}”.`)
    return name
  }
}

/** The worksheet, with formula columns calculated as Calc › Calculator would, and the formula of each. */
export function exampleWorksheet(example: Example, lang: Lang): { worksheet: Worksheet; formulas: Map<string, { formula: string; index: number }> } {
  const column = columnNames(example, lang)
  let worksheet: Worksheet = {
    columns: example.columns.map((c) => ({
      name: c.name[lang],
      type: c.type,
      values: c.formula ? [] : typeof c.values === 'function' ? c.values(lang) : (c.values ?? []),
    })),
  }
  const formulas = new Map<string, { formula: string; index: number }>()
  example.columns.forEach((c, index) => {
    if (!c.formula) return
    const formula = c.formula(column)
    const outcome = evaluateFormula(formula, worksheet)
    if ('error' in outcome) throw new Error(`Example ${example.id}: the formula ${formula} failed (${outcome.error.code}).`)
    worksheet = storeColumn(worksheet, index, { name: c.name[lang], type: outcome.result.type, values: outcome.result.values })
    formulas.set(c.key, { formula, index })
  })
  return { worksheet, formulas }
}

export interface BuiltExample {
  content: ProjectContent
  report: ReportInput
}

export interface ExampleRunOptions {
  runScript: (script: PythonScript) => Promise<PythonOutcome>
  now: Date
}

/**
 * An example's report tells the story: the data stay in the project file rather than opening the
 * report, and the messages that the notes refer to, such as the calculator's formula, are included.
 */
function exampleReportSettings(report: ReportInput): ReportSettings {
  const toggled = reportItems(report)
    .filter((item) => (item.key === 'data' ? item.defaultOn : !item.defaultOn))
    .map((item) => item.key)
  return { ...DEFAULT_REPORT, toggled }
}

/** Run an example's analyses in order, between its notes, as a finished project and its report. */
export async function buildExample(example: Example, lang: Lang, options: ExampleRunOptions): Promise<BuiltExample> {
  const { worksheet, formulas } = exampleWorksheet(example, lang)
  const column = columnNames(example, lang)
  const regional = exampleRegional(lang)
  const stamp = { createdAt: options.now.toISOString(), author: EXAMPLE_AUTHOR }
  // Ids that stay the same from build to build, so the published files change only when an example does.
  const id = (index: number) => `e-example-${example.id}-${lang}-${String(index + 1).padStart(2, '0')}`
  const output: SavedEntry[] = []
  for (const [index, item] of example.items.entries()) {
    if (item.kind === 'note') {
      output.push({ ...stamp, id: id(index), kind: 'note', text: item.text[lang] })
    } else if (item.kind === 'calculation') {
      const made = formulas.get(item.column)
      if (!made) throw new Error(`Example ${example.id}: column “${item.column}” has no formula.`)
      const vars = { formula: made.formula, target: columnLabel(made.index) }
      output.push({ ...stamp, id: id(index), kind: 'message', title: commandTitle('calc.calculator'), text: ui.logCalculated, vars, tone: 'info' })
    } else {
      const check = checkStep({ command: item.command, settings: item.settings(column, lang) }, worksheet)
      if (!check.ok || check.kind !== 'analysis') throw new Error(`Example ${example.id} (${lang}): the ${item.command} step does not check: ${JSON.stringify(check)}`)
      const entry = await runAnalysisEntry(check.id, check.settings, { worksheet, regional, runScript: options.runScript, now: () => options.now, author: EXAMPLE_AUTHOR })
      if (entry.status.state !== 'done') throw new Error(`Example ${example.id} (${lang}): ${item.command} failed: ${JSON.stringify(entry.status)}`)
      output.push({ ...entry, id: id(index) })
    }
  }
  const info = { title: example.title[lang], description: example.summary[lang] }
  const report: ReportInput = {
    info,
    entries: output,
    worksheet,
    author: EXAMPLE_AUTHOR,
    fileName: `${example.file[lang]}.statlab`,
    regional,
    lang,
    now: options.now,
    learnLink,
  }
  const content: ProjectContent = { worksheet, info, output, report: exampleReportSettings(report) }
  return { content, report }
}
