// The data a recipe can bring with it: the worksheet a project starts from, as typed columns. An AI
// assistant writes it from what the person gave it, so reading it is exact: every value must fit
// its column's type, and every problem is named by column and row for the assistant to fix. Only
// what can mean one thing is taken as it is meant: a number written as text in a numeric column,
// a number in a text column, an empty string for a missing value.
import { parseDate } from '../data/parse'
import type { CellValue, Column, ColumnType, Worksheet } from '../data/worksheet'
import type { Localized } from '../i18n/i18n'
import { recipes as words } from '../i18n/recipeStrings'
import { checkStep, countSteps, type Recipe, type StepCheck } from './recipe'

export const MAX_DATA_COLUMNS = 1000
/** The most values a recipe's data may hold, all columns together. */
export const MAX_DATA_VALUES = 2_000_000
const MAX_NAME = 200
const MAX_CELL = 10_000
/** How many wrong values to list in one column before counting the rest. */
const LISTED_VALUES = 5

export type DataProblem =
  | { kind: 'data-object' }
  | { kind: 'data-key'; key: string }
  | { kind: 'no-columns' }
  | { kind: 'too-many-columns'; max: string }
  | { kind: 'too-many-values'; max: string }
  | { kind: 'column-object'; column: number }
  | { kind: 'column-key'; column: number; name: string; key: string }
  | { kind: 'column-name'; column: number }
  | { kind: 'duplicate-name'; column: number; name: string }
  | { kind: 'column-type'; column: number; name: string }
  | { kind: 'column-values'; column: number; name: string }
  | { kind: 'value'; column: number; name: string; row: number; expected: ColumnType }
  | { kind: 'more-values'; column: number; name: string; count: number }

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

const NUMBER = /^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/
const ISO_DATE = /^\d{4}-\d{2}-\d{2}([T ]\d{2}:\d{2}(:\d{2})?)?$/

/** A value read into a column of this type, or undefined if it does not fit. */
function cell(value: unknown, type: ColumnType): CellValue | undefined {
  if (value === null || value === '') return null
  switch (type) {
    case 'numeric': {
      const number = typeof value === 'number' ? value : typeof value === 'string' && NUMBER.test(value.trim()) ? Number(value.trim()) : NaN
      return Number.isFinite(number) ? number : undefined
    }
    case 'date':
      return typeof value === 'string' && ISO_DATE.test(value.trim()) ? (parseDate(value.trim(), 'ymd') ?? undefined) : undefined
    case 'text':
      if (typeof value === 'string') return value.length <= MAX_CELL ? value : undefined
      return typeof value === 'number' && Number.isFinite(value) ? String(value) : undefined
  }
}

const COLUMN_KEYS = new Set(['name', 'type', 'values'])

/** A recipe's data as a worksheet, or every problem with it. */
export function readRecipeData(data: unknown): { worksheet: Worksheet } | { problems: DataProblem[] } {
  if (!isRecord(data) || !Array.isArray(data.columns)) return { problems: [{ kind: 'data-object' }] }
  const extra = Object.keys(data).filter((key) => key !== 'columns')
  if (extra.length > 0) return { problems: extra.map((key) => ({ kind: 'data-key', key })) }
  const given: unknown[] = data.columns
  if (given.length === 0) return { problems: [{ kind: 'no-columns' }] }
  if (given.length > MAX_DATA_COLUMNS) return { problems: [{ kind: 'too-many-columns', max: String(MAX_DATA_COLUMNS) }] }
  const total = given.reduce<number>((sum, column) => sum + (isRecord(column) && Array.isArray(column.values) ? column.values.length : 0), 0)
  if (total > MAX_DATA_VALUES) return { problems: [{ kind: 'too-many-values', max: String(MAX_DATA_VALUES) }] }

  const problems: DataProblem[] = []
  const columns: Column[] = []
  const names = new Set<string>()
  given.forEach((item, index) => {
    const column = index + 1
    if (!isRecord(item)) {
      problems.push({ kind: 'column-object', column })
      return
    }
    const name = typeof item.name === 'string' ? item.name.trim() : ''
    if (!name || name.length > MAX_NAME) {
      problems.push({ kind: 'column-name', column })
      return
    }
    if (names.has(name.toLowerCase())) {
      problems.push({ kind: 'duplicate-name', column, name })
      return
    }
    names.add(name.toLowerCase())
    const key = Object.keys(item).find((field) => !COLUMN_KEYS.has(field))
    if (key !== undefined) {
      problems.push({ kind: 'column-key', column, name, key })
      return
    }
    const { type } = item
    if (type !== 'numeric' && type !== 'text' && type !== 'date') {
      problems.push({ kind: 'column-type', column, name })
      return
    }
    if (!Array.isArray(item.values)) {
      problems.push({ kind: 'column-values', column, name })
      return
    }
    const values: CellValue[] = []
    let wrong = 0
    item.values.forEach((value: unknown, row: number) => {
      const read = cell(value, type)
      if (read !== undefined) values.push(read)
      else if (++wrong <= LISTED_VALUES) problems.push({ kind: 'value', column, name, row: row + 1, expected: type })
    })
    if (wrong > LISTED_VALUES) problems.push({ kind: 'more-values', column, name, count: wrong - LISTED_VALUES })
    columns.push({ name, type, values })
  })
  return problems.length > 0 ? { problems } : { worksheet: { columns } }
}

/** A recipe's own data, read, or null if it brings none. */
export const recipeDataOf = (recipe: Recipe) => (recipe.data === undefined ? null : readRecipeData(recipe.data))

const EXPECTED: Record<ColumnType, Localized> = { numeric: words.dataExpectNumeric, text: words.dataExpectText, date: words.dataExpectDate }

/** A data problem in words, in both languages, with the values to fill in. */
export function dataProblemText(problem: DataProblem): { text: Localized; vars?: Record<string, string> } {
  switch (problem.kind) {
    case 'data-object':
      return { text: words.dataObject }
    case 'data-key':
      return { text: words.dataKey, vars: { key: problem.key } }
    case 'no-columns':
      return { text: words.dataNoColumns }
    case 'too-many-columns':
      return { text: words.dataTooManyColumns, vars: { max: problem.max } }
    case 'too-many-values':
      return { text: words.dataTooManyValues, vars: { max: problem.max } }
    case 'column-object':
      return { text: words.dataColumnObject, vars: { column: String(problem.column) } }
    case 'column-key':
      return { text: words.dataColumnKey, vars: { column: String(problem.column), name: problem.name, key: problem.key } }
    case 'column-name':
      return { text: words.dataColumnName, vars: { column: String(problem.column), max: String(MAX_NAME) } }
    case 'duplicate-name':
      return { text: words.dataDuplicateName, vars: { column: String(problem.column), name: problem.name } }
    case 'column-type':
      return { text: words.dataColumnType, vars: { column: String(problem.column), name: problem.name } }
    case 'column-values':
      return { text: words.dataColumnValues, vars: { column: String(problem.column), name: problem.name } }
    case 'value': {
      const expected = EXPECTED[problem.expected]
      return {
        text: { en: `${words.dataValue.en} ${expected.en}`, es: `${words.dataValue.es} ${expected.es}` },
        vars: { column: String(problem.column), name: problem.name, row: String(problem.row) },
      }
    }
    case 'more-values':
      return { text: words.dataMoreValues, vars: { column: String(problem.column), name: problem.name, count: String(problem.count) } }
  }
}

/** A recipe made ready to run: its data read, and each step checked against the worksheet it runs on. */
export interface PreparedRecipe {
  recipe: Recipe
  /** The recipe's own data as a worksheet, or null if it brings none (or has problems). */
  data: Worksheet | null
  /** What is wrong with the recipe's data; nothing runs while there is something. */
  dataProblems: DataProblem[]
  /** The worksheet the steps run on: the recipe's data if it brings some, or else the one given. */
  worksheet: Worksheet
  checks: StepCheck[]
  counts: { commands: number; ready: number; notes: number }
}

/** Read a recipe's data, if it brings some, and check its steps against the worksheet they will run on. */
export function prepareRecipe(recipe: Recipe, current: Worksheet): PreparedRecipe {
  const read = recipeDataOf(recipe)
  const data = read && 'worksheet' in read ? read.worksheet : null
  const dataProblems = read && 'problems' in read ? read.problems : []
  const worksheet = read ? (data ?? { columns: [] }) : current
  const checks = recipe.steps.map((step) => checkStep(step, worksheet))
  return { recipe, data, dataProblems, worksheet, checks, counts: countSteps(checks) }
}
