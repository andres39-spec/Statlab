// Recipes: a list of StatLab commands with their settings, columns by name, that StatLab runs on
// the worksheet as it is now (File › Run recipe). StatLab writes one from results (File › Save
// recipe); a person or an AI assistant can write one too, so reading is lenient about where the
// recipe sits in the text (the first JSON block of an assistant's answer will do) and exact about
// what it asks for: each step is checked like a project file's settings, and every problem is
// named, so whoever wrote it can fix it. Loaded with the recipe dialogs.
import { COMMANDS, readSettings, type SettingsOf } from '../analyses/commands'
import type { Json, Problem } from '../analyses/shape'
import { columnRef } from '../analyses/source'
import { isAnalysisId, type AnalysisId } from '../analyses/types'
import { allLeaves, type Phase } from '../app/menus'
import type { Worksheet } from '../data/worksheet'
import { plural, type Localized } from '../i18n/i18n'
import { recipes as words } from '../i18n/recipeStrings'
import type { OutputEntry } from '../output/entries'
import { RECIPE_DEFAULTS } from './defaults'
import { NO_RULES, RULES } from './docs'

/** What the first line of a recipe file says it is. */
export const RECIPE_FORMAT = 'statlab-recipe'
export const RECIPE_VERSION = 1
export const MAX_STEPS = 100

export interface Recipe {
  name: string
  /** Each step as written: checked against the worksheet when it runs (checkStep). */
  steps: unknown[]
}

export type RecipeError =
  | { kind: 'empty' }
  | { kind: 'json'; detail: string }
  | { kind: 'shape' }
  | { kind: 'project' }
  | { kind: 'newer'; version: string }
  | { kind: 'no-steps' }
  | { kind: 'too-many'; max: string }

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

/** Fenced code blocks, in order: an assistant's answer puts its recipe in one. */
const FENCE = /^ {0,3}(`{3,}|~{3,})[^\n]*\n([\s\S]*?)\n {0,3}\1[ \t]*$/gm

/** Where the recipe may be: each code block, the text itself, and whatever lies between its first and last bracket. */
function candidates(text: string): string[] {
  const blocks = [...text.matchAll(FENCE)].map((match) => match[2])
  const first = text.search(/[[{]/)
  const last = Math.max(text.lastIndexOf('}'), text.lastIndexOf(']'))
  const inner = first >= 0 && last > first ? [text.slice(first, last + 1)] : []
  return [...blocks, text, ...inner]
}

const looksLikeRecipe = (value: unknown) => Array.isArray(value) || (isRecord(value) && ('steps' in value || typeof value.format === 'string'))

/** The recipe in a text, or why there is none. */
export function parseRecipe(text: string): { recipe: Recipe } | { error: RecipeError } {
  const trimmed = text.trim()
  if (!trimmed) return { error: { kind: 'empty' } }
  let parsed: { value: unknown } | null = null
  let mistake: string | null = null
  for (const candidate of candidates(trimmed)) {
    try {
      const value: unknown = JSON.parse(candidate)
      if (looksLikeRecipe(value)) return readRecipe(value)
      parsed ??= { value }
    } catch (error) {
      mistake ??= error instanceof Error ? error.message : String(error)
    }
  }
  if (parsed) return readRecipe(parsed.value)
  return { error: { kind: 'json', detail: mistake ?? '' } }
}

function readRecipe(value: unknown): { recipe: Recipe } | { error: RecipeError } {
  if (Array.isArray(value)) return withSteps(value, '')
  if (!isRecord(value)) return { error: { kind: 'shape' } }
  if (value.format === 'statlab-project') return { error: { kind: 'project' } }
  if (value.format !== undefined && value.format !== RECIPE_FORMAT) return { error: { kind: 'shape' } }
  const { version } = value
  if (typeof version === 'number' && version > RECIPE_VERSION) return { error: { kind: 'newer', version: String(version) } }
  if (version !== undefined && version !== RECIPE_VERSION) return { error: { kind: 'shape' } }
  if (!Array.isArray(value.steps)) return { error: { kind: 'shape' } }
  return withSteps(value.steps, typeof value.name === 'string' ? value.name.trim().slice(0, 200) : '')
}

function withSteps(steps: unknown[], name: string): { recipe: Recipe } | { error: RecipeError } {
  if (steps.length === 0) return { error: { kind: 'no-steps' } }
  if (steps.length > MAX_STEPS) return { error: { kind: 'too-many', max: String(MAX_STEPS) } }
  return { recipe: { name, steps } }
}

/** Something wrong with one step. */
export type StepProblem =
  | { kind: 'no-command' }
  | { kind: 'unknown-command'; command: string }
  | { kind: 'planned'; command: string; phase: Phase }
  | { kind: 'not-analysis'; command: string }
  | { kind: 'step-key'; key: string }
  | { kind: 'columns'; names: string[] }
  | { kind: 'setting'; problem: Problem }
  | { kind: 'rules' }

/** A step ready to run, with its settings and the columns it reads, or what is wrong with it. */
export type StepCheck =
  | { ok: true; id: AnalysisId; settings: SettingsOf[AnalysisId]; columns: string[] }
  | { ok: false; id?: AnalysisId; problems: StepProblem[] }

const LEAVES = new Map(allLeaves())

/** A step checked against the worksheet as it is now: its defaults filled in and its columns found by name. */
export function checkStep(step: unknown, worksheet: Worksheet): StepCheck {
  if (!isRecord(step) || typeof step.command !== 'string' || !step.command) return { ok: false, problems: [{ kind: 'no-command' }] }
  const { command } = step
  if (!isAnalysisId(command)) {
    const leaf = LEAVES.get(command)
    const problem: StepProblem = leaf?.phase ? { kind: 'planned', command, phase: leaf.phase } : leaf ? { kind: 'not-analysis', command } : { kind: 'unknown-command', command }
    return { ok: false, problems: [problem] }
  }
  const id = command
  const extra = Object.keys(step).filter((key) => key !== 'command' && key !== 'settings')
  if (extra.length > 0) return { ok: false, id, problems: extra.map((key) => ({ kind: 'step-key', key })) }
  const given = step.settings === undefined ? {} : step.settings
  const json = isRecord(given) ? { ...RECIPE_DEFAULTS[id], ...given } : given
  const reading = readSettings(id, json, worksheet)
  if ('settings' in reading) {
    const columns: string[] = []
    COMMANDS[id].shape.write(reading.settings as never, (index) => {
      const ref = columnRef(worksheet, index)
      if (!columns.includes(ref)) columns.push(ref)
      return ref
    })
    return { ok: true, id, settings: reading.settings, columns }
  }
  const problems: StepProblem[] = [
    ...(reading.missing.length > 0 ? [{ kind: 'columns' as const, names: reading.missing }] : []),
    ...reading.problems.map((problem) => ({ kind: 'setting' as const, problem })),
    ...(reading.invalid ? [{ kind: 'rules' as const }] : []),
  ]
  return { ok: false, id, problems }
}

const quote = (text: string) => `“${text}”`

/** A step's problem in words, in both languages, with the values to fill in. */
export function problemText(problem: StepProblem, id?: AnalysisId): { text: Localized; vars?: Record<string, string> } {
  switch (problem.kind) {
    case 'no-command':
      return { text: words.recipeNoCommand }
    case 'unknown-command':
      return { text: words.recipeUnknownCommand, vars: { command: problem.command } }
    case 'planned':
      return { text: words.recipePlanned, vars: { command: problem.command, phase: problem.phase } }
    case 'not-analysis':
      return { text: words.recipeNotAnalysis, vars: { command: problem.command } }
    case 'step-key':
      return { text: words.recipeStepKey, vars: { key: problem.key } }
    case 'columns':
      return { text: problem.names.length === 1 ? words.recipeNoColumn : words.recipeNoColumns, vars: { names: problem.names.map(quote).join(', ') } }
    case 'setting': {
      const { path, kind, expected = '' } = problem.problem
      if (path === '') return { text: words.recipeSettingsObject }
      const text = kind === 'missing' ? words.recipeSettingMissing : kind === 'unknown' ? words.recipeSettingUnknown : words.recipeSettingExpected
      return { text, vars: { path, expected } }
    }
    case 'rules': {
      const rules = (id && RULES[id]) || NO_RULES
      return { text: { en: `${words.recipeRules.en} ${rules.en}`, es: `${words.recipeRules.es} ${rules.es}` } }
    }
  }
}

/** Why a text is not a recipe, in both languages. */
export function errorText(error: RecipeError): { text: Localized; vars?: Record<string, string> } {
  switch (error.kind) {
    case 'empty':
      return { text: words.recipeEmpty }
    case 'json':
      return { text: words.recipeJson, vars: { detail: error.detail } }
    case 'shape':
      return { text: words.recipeShape }
    case 'project':
      return { text: words.recipeProject }
    case 'newer':
      return { text: words.recipeNewer, vars: { version: error.version } }
    case 'no-steps':
      return { text: words.recipeNoSteps }
    case 'too-many':
      return { text: words.recipeTooMany, vars: { max: error.max } }
  }
}

/** The log line for a recipe that ran `ready` of its `count` steps. */
export function recipeLog(name: string, ready: number, count: number): { text: Localized; vars: Record<string, string> } {
  const quoted = name ? ` ${quote(name)}` : ''
  return ready < count
    ? { text: words.runRecipeLogSome, vars: { ready: String(ready), count: String(count), name: quoted } }
    : { text: plural(count, words.runRecipeLogOne, words.runRecipeLogAll), vars: { count: String(count), name: quoted } }
}

/** A recipe of these results, in order: each one's command and the settings it ran with. Results from before StatLab kept their settings are left out. */
export function recipeFromEntries(name: string, entries: readonly OutputEntry[]): Recipe {
  const steps = entries.flatMap((entry) => (entry.kind === 'analysis' && entry.source ? [{ command: entry.analysis, settings: entry.source.settings }] : []))
  return { name, steps }
}

/** JSON on one line, with spaces, the way a person would write it. */
export function jsonInline(value: Json): string {
  if (Array.isArray(value)) return `[${value.map(jsonInline).join(', ')}]`
  if (value !== null && typeof value === 'object') {
    const fields = Object.entries(value).map(([key, item]) => `${JSON.stringify(key)}: ${jsonInline(item)}`)
    return fields.length > 0 ? `{ ${fields.join(', ')} }` : '{}'
  }
  return JSON.stringify(value)
}

/** A recipe file: what it is and its name on lines of their own, then one step to a line. */
export function recipeText(recipe: Recipe): string {
  const steps = recipe.steps.map((step) => `    ${jsonInline(step as Json)}`).join(',\n')
  return [
    '{',
    `  "format": ${JSON.stringify(RECIPE_FORMAT)},`,
    `  "version": ${RECIPE_VERSION},`,
    `  "name": ${JSON.stringify(recipe.name)},`,
    '  "steps": [',
    steps,
    '  ]',
    '}',
    '',
  ].join('\n')
}
