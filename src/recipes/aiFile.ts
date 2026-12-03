// Help › StatLab for AI assistants: a Markdown file that tells an AI assistant how to answer with a
// recipe. It is made from the commands themselves (their settings' shapes, defaults, notes and
// rules), the menus (what works and what is planned) and the Learn articles (when to use each
// tool), so it never offers a setting StatLab would refuse. It holds the worksheet's column names
// and types; summary statistics only if the person asks. No values leave StatLab with it.
import learnSummaries from 'virtual:learn-summaries'
import { COMMANDS } from '../analyses/commands'
import type { Json } from '../analyses/shape'
import { columnRef } from '../analyses/source'
import { isAnalysisId } from '../analyses/types'
import { MENUS, type MenuEntry, type MenuLeaf, type MenuNode } from '../app/menus'
import { DISTRIBUTION_IDS, DISTRIBUTIONS, type ParameterKind } from '../data/distributionCatalog'
import { formatDate } from '../data/format'
import { usedColumnCount, type Column, type Worksheet } from '../data/worksheet'
import { PARAMETER_LABELS } from '../i18n/distributionText'
import { translate, type Lang, type Localized } from '../i18n/i18n'
import { recipes as words } from '../i18n/recipeStrings'
import { ui } from '../i18n/strings'
import { SITE } from '../site/articles'
import { RECIPE_DEFAULTS } from './defaults'
import { NOTES, RULES } from './docs'
import { jsonInline, MAX_STEPS, recipeText } from './recipe'

export interface AiFileOptions {
  worksheet: Worksheet
  lang: Lang
  /** Add each column's summary statistics (mean, standard deviation, range; distinct values; first and last date). */
  statistics: boolean
  /** The app's build, to tell which StatLab made the file. */
  build: string
  /** Today, as YYYY-MM-DD. */
  date: string
}

interface Trail {
  id: string
  leaf: MenuLeaf
  path: readonly MenuNode[]
}

/** Every menu command with the menus leading to it, in menu order. */
function* trails(entries: readonly MenuEntry[] = MENUS, path: readonly MenuNode[] = []): Generator<Trail> {
  for (const entry of entries) {
    if (entry.kind === 'separator') continue
    const here = [...path, entry]
    if (entry.kind === 'submenu') yield* trails(entry.children, here)
    else yield { id: here.map((node) => node.id).join('.'), leaf: entry, path: here }
  }
}

const label = (node: MenuNode, lang: Lang) => node.label[lang].replace(/…$/, '')
const menuPath = (path: readonly MenuNode[], lang: Lang) => path.map((node) => label(node, lang)).join(' › ')

/** A number as short as it can be while keeping six significant digits. */
const short = (value: number) => String(Number(value.toPrecision(6)))
const ISO = { decimal: '.', dateOrder: 'ymd' } as const

function columnLine(worksheet: Worksheet, index: number, column: Column, lang: Lang, statistics: boolean): string {
  const t = (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars)
  const present = column.values.filter((value) => value !== null)
  const type = t(column.type === 'numeric' ? words.aiTypeNumeric : column.type === 'text' ? words.aiTypeText : words.aiTypeDate)
  const name = `\`${columnRef(worksheet, index)}\`${column.name ? '' : ` ${t(words.aiNoName)}`}`
  const parts = [t(words.aiValues, { count: String(present.length), missing: String(column.values.length - present.length) })]
  if (statistics && present.length > 0) {
    if (column.type === 'text') {
      parts.push(t(words.aiTextStatistics, { count: String(new Set(present).size) }))
    } else {
      const numbers = present.filter((value): value is number => typeof value === 'number' && Number.isFinite(value))
      const min = Math.min(...numbers)
      const max = Math.max(...numbers)
      if (column.type === 'date') {
        parts.push(t(words.aiDateStatistics, { first: formatDate(min, ISO), last: formatDate(max, ISO) }))
      } else {
        const mean = numbers.reduce((sum, value) => sum + value, 0) / numbers.length
        const sd = numbers.length > 1 ? Math.sqrt(numbers.reduce((sum, value) => sum + (value - mean) ** 2, 0) / (numbers.length - 1)) : NaN
        parts.push(t(words.aiNumericStatistics, { mean: short(mean), sd: Number.isFinite(sd) ? short(sd) : '*', min: short(min), max: short(max) }))
      }
    }
  }
  return `- ${name}: ${type}; ${parts.join('; ')}`
}

const KINDS: Record<ParameterKind, Localized> = {
  real: words.aiKindReal,
  positive: words.aiKindPositive,
  probability: words.aiKindProbability,
  count: words.aiKindCount,
  whole: words.aiKindWhole,
}

/** The file, in the interface language. */
export function aiFile({ worksheet, lang, statistics, build, date }: AiFileOptions): string {
  const t = (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars)
  const lines: string[] = []
  const add = (...more: string[]) => lines.push(...more)

  add(`# ${t(words.aiTitle)}`, '', t(words.aiIntro, { build, date }), '')

  // ---- What the assistant does ----
  add(`## ${t(words.aiForAssistant)}`, '', t(words.aiAssistantIntro), '')
  ;[words.aiDo1, words.aiDo2, words.aiDo3, words.aiDo4, words.aiDo5, words.aiDo6, words.aiDo7].forEach((text, index) => add(`${index + 1}. ${t(text)}`))
  add('', t(words.aiAssistantRun), '')

  // ---- The worksheet ----
  add(`## ${t(words.aiWorksheet)}`, '')
  const count = usedColumnCount(worksheet)
  const used = worksheet.columns.slice(0, count).flatMap((column, index) => (column.name || column.values.length > 0 ? [{ column, index }] : []))
  if (used.length === 0) {
    add(t(words.aiWorksheetEmpty), '')
  } else {
    const rows = Math.max(...used.map(({ column }) => column.values.length))
    add(t(words.aiWorksheetSize, { columns: String(used.length), rows: String(rows) }), '')
    for (const { column, index } of used) add(columnLine(worksheet, index, column, lang, statistics))
    add('')
    if (!statistics) add(t(words.aiNoStatistics), '')
  }

  // ---- The recipe format, with an example on the person's own first numeric column ----
  const numeric = used.find(({ column }) => column.type === 'numeric' && column.values.some((value) => value !== null))
  const example = numeric ? columnRef(worksheet, numeric.index) : 'Diameter'
  const recipe = recipeText({
    name: t(words.aiExampleName),
    steps: [
      { command: 'graph.histogram', settings: { columns: [example], fit: true } },
      { command: 'stat.control-charts.individuals.i-mr', settings: { columns: [example] } },
    ],
  })
  add(`## ${t(words.aiFormat)}`, '', '```json', recipe.trimEnd(), '```', '')
  for (const text of [words.aiFormat1, words.aiFormat2, words.aiFormat3, words.aiFormat4, words.aiFormat5, words.aiFormat6]) {
    add(`- ${t(text, { max: String(MAX_STEPS) })}`)
  }
  add('')

  // ---- Every command, in menu order ----
  add(`## ${t(words.aiCommands)}`, '', t(words.aiCommandsIntro), '')
  const all = [...trails()]
  for (const { id, path } of all) {
    if (!isAnalysisId(id)) continue
    const summary = learnSummaries[id]?.[lang]
    const about = summary ? ` ${summary.description} [${t(words.aiLearnMore)}](${SITE}${summary.path})` : ''
    add(`### ${menuPath(path, lang)}`, '', `\`${id}\`.${about}`, '')
    const fields = COMMANDS[id].shape.fields as Record<string, { doc: (inline?: boolean) => string }>
    const defaults = RECIPE_DEFAULTS[id] as Record<string, Json | undefined>
    const notes = NOTES[id] as Record<string, Localized>
    for (const [key, shape] of Object.entries(fields)) {
      const fallback = defaults[key]
      const given = fallback === undefined ? t(words.aiRequired) : t(words.aiDefault, { value: jsonInline(fallback) })
      add(`- \`${key}\`: ${shape.doc(true)}; ${given}. ${t(notes[key])}`)
    }
    const rules = RULES[id]
    if (rules) add('', t(words.aiRules, { rules: t(rules) }))
    add('')
  }

  // ---- Tests for special causes ----
  add(`## ${t(words.aiTests)}`, '', t(words.aiTestsIntro), '')
  ;[ui.ccTest1, ui.ccTest2, ui.ccTest3, ui.ccTest4, ui.ccTest5, ui.ccTest6, ui.ccTest7, ui.ccTest8].forEach((text, index) => add(`${index + 1}. ${t(text)}`))
  add('')

  // ---- Distributions ----
  add(`## ${t(words.aiDistributions)}`, '', t(words.aiDistributionsIntro), '')
  for (const id of DISTRIBUTION_IDS) {
    const params = DISTRIBUTIONS[id].params.map((param) => `${t(PARAMETER_LABELS[param.id]).toLowerCase()} (${t(KINDS[param.kind])})`)
    add(`- "${id}": ${params.join(', ')}`)
  }
  add('')

  // ---- What is not built yet, so the assistant does not make it up ----
  add(`## ${t(words.aiPlanned)}`, '', t(words.aiPlannedIntro), '')
  const groups = new Map<string, { menu: string; phase: string; commands: string[] }>()
  for (const { leaf, path } of all) {
    if (!leaf.phase) continue
    const menu = menuPath(path.slice(0, -1), lang)
    const key = `${menu}\u0000${leaf.phase}`
    const group = groups.get(key) ?? { menu, phase: leaf.phase, commands: [] }
    group.commands.push(label(leaf, lang))
    groups.set(key, group)
  }
  for (const { menu, phase, commands } of groups.values()) add(`- ${t(words.aiPlannedGroup, { menu, phase, commands: commands.join(', ') })}`)
  add('', t(words.aiByHand), '')

  return lines.join('\n')
}
