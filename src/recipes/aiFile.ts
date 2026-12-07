// Help › StatLab for AI assistants: a Markdown file that teaches an AI assistant to interview a
// person who may not know StatLab, gather their data and write their whole project as one recipe
// (data, details, notes and analyses), which StatLab opens and runs, ready for a report. Its words
// are in aiGuide.<lang>.md; the lists come from the commands themselves (their settings' shapes,
// defaults, notes and rules), the menus (what works and what is planned) and the Learn articles,
// so it never offers a setting StatLab would refuse. Made in the app, it holds the worksheet's
// column names and types (summary statistics only if the person asks), never its values.
import learnSummaries from 'virtual:learn-summaries'
import { COMMANDS } from '../analyses/commands'
import type { Json } from '../analyses/shape'
import { columnRef } from '../analyses/source'
import { isAnalysisId } from '../analyses/types'
import { MENUS, type MenuEntry, type MenuLeaf, type MenuNode } from '../app/menus'
import { DISTRIBUTION_IDS, DISTRIBUTIONS, type ParameterKind } from '../data/distributionCatalog'
import { formatDate } from '../data/format'
import { rowCount, usedColumnCount, type Column, type Worksheet } from '../data/worksheet'
import { PARAMETER_LABELS } from '../i18n/distributionText'
import { translate, type Lang, type Localized } from '../i18n/i18n'
import { recipes as words } from '../i18n/recipeStrings'
import { ui } from '../i18n/strings'
import { SITE } from '../site/articles'
import { aiExample } from './aiExample'
import guideEn from './aiGuide.en.md?raw'
import guideEs from './aiGuide.es.md?raw'
import { RECIPE_DEFAULTS } from './defaults'
import { NOTES, RULES } from './docs'
import { jsonInline, MAX_STEPS, recipeText } from './recipe'
import { MAX_DATA_COLUMNS, MAX_DATA_VALUES } from './recipeData'
import { largest, smallest } from '../data/extent'

export interface AiFileOptions {
  worksheet: Worksheet
  lang: Lang
  /** Add each column's summary statistics (mean, standard deviation, range; distinct values; first and last date). */
  statistics: boolean
  /** The app's build, to tell which StatLab made the file. */
  build: string
  /** Today, as YYYY-MM-DD. */
  date: string
  /** Where the assistant reads it: in a chat, from a file the person gives it (the default), or from StatLab's MCP server. */
  via?: 'chat' | 'mcp'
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
      const min = smallest(numbers)
      const max = largest(numbers)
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

/** The worksheet's columns, one line each: name, type, how many values and how many missing, and statistics if asked. */
export function worksheetLines(worksheet: Worksheet, lang: Lang, statistics: boolean): string[] {
  const count = usedColumnCount(worksheet)
  return worksheet.columns
    .slice(0, count)
    .flatMap((column, index) => (column.name || column.values.length > 0 ? [columnLine(worksheet, index, column, lang, statistics)] : []))
}

const KINDS: Record<ParameterKind, Localized> = {
  real: words.aiKindReal,
  positive: words.aiKindPositive,
  probability: words.aiKindProbability,
  count: words.aiKindCount,
  whole: words.aiKindWhole,
}

const TEMPLATES: Record<Lang, string> = { en: guideEn, es: guideEs }

/**
 * Fill a template: keep the lines inside `<!-- if flag -->` … `<!-- end -->` (or `<!-- if !flag -->`)
 * when the flag says so, blocks nesting, then put each `{{value}}` in.
 */
export function fillTemplate(template: string, flags: Record<string, boolean>, values: Record<string, string>): string {
  const open: boolean[] = []
  const kept: string[] = []
  for (const line of template.split('\n')) {
    const condition = /^<!-- if (!?)(\w+) -->$/.exec(line)
    if (condition) {
      if (!(condition[2] in flags)) throw new Error(`Unknown flag: ${condition[2]}`)
      open.push(flags[condition[2]] !== (condition[1] === '!'))
    } else if (line === '<!-- end -->') {
      if (open.pop() === undefined) throw new Error('An <!-- end --> without its <!-- if -->')
    } else if (open.every(Boolean)) {
      kept.push(line)
    }
  }
  if (open.length > 0) throw new Error('An <!-- if --> without its <!-- end -->')
  return kept
    .join('\n')
    .replace(/\{\{(\w+)\}\}/g, (_, key: string) => {
      if (!(key in values)) throw new Error(`Unknown placeholder: ${key}`)
      return values[key]
    })
    .replace(/\n{3,}/g, '\n\n')
}

/** Every command in menu order, with its settings, defaults, notes and rules. */
function commandsText(lang: Lang): string {
  const t = (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars)
  const lines: string[] = []
  for (const { id, path } of trails()) {
    if (!isAnalysisId(id)) continue
    const summary = learnSummaries[id]?.[lang]
    const about = summary ? ` ${summary.description} [${t(words.aiLearnMore)}](${SITE}${summary.path})` : ''
    lines.push(`### ${menuPath(path, lang)}`, '', `\`${id}\`.${about}`, '')
    const fields = COMMANDS[id].shape.fields as Record<string, { doc: (inline?: boolean) => string }>
    const defaults = RECIPE_DEFAULTS[id] as Record<string, Json | undefined>
    const notes = NOTES[id] as Record<string, Localized>
    for (const [key, shape] of Object.entries(fields)) {
      const fallback = defaults[key]
      const given = fallback === undefined ? t(words.aiRequired) : t(words.aiDefault, { value: jsonInline(fallback) })
      lines.push(`- \`${key}\`: ${shape.doc(true)}; ${given}. ${t(notes[key])}`)
    }
    const rules = RULES[id]
    if (rules) lines.push('', t(words.aiRules, { rules: t(rules) }))
    lines.push('')
  }
  return lines.join('\n').trimEnd()
}

/** The menu commands not built yet, by menu and phase. */
function plannedText(lang: Lang): string {
  const groups = new Map<string, { menu: string; phase: string; commands: string[] }>()
  for (const { leaf, path } of trails()) {
    if (!leaf.phase) continue
    const menu = menuPath(path.slice(0, -1), lang)
    const key = `${menu}\u0000${leaf.phase}`
    const group = groups.get(key) ?? { menu, phase: leaf.phase, commands: [] }
    group.commands.push(label(leaf, lang))
    groups.set(key, group)
  }
  return [...groups.values()].map(({ menu, phase, commands }) => `- ${translate(words.aiPlannedGroup, lang, { menu, phase, commands: commands.join(', ') })}`).join('\n')
}

/** The file, in the interface language. */
export function aiFile({ worksheet, lang, statistics, build, date, via = 'chat' }: AiFileOptions): string {
  const t = (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars)
  const columns = worksheetLines(worksheet, lang, statistics)
  const rows = rowCount(worksheet)
  const size = t(words.aiWorksheetSize, { columns: String(columns.length), rows: String(rows) })
  const tests = [ui.ccTest1, ui.ccTest2, ui.ccTest3, ui.ccTest4, ui.ccTest5, ui.ccTest6, ui.ccTest7, ui.ccTest8].map((text, index) => `${index + 1}. ${t(text)}`)
  const distributions = DISTRIBUTION_IDS.map((id) => {
    const params = DISTRIBUTIONS[id].params.map((param) => `${t(PARAMETER_LABELS[param.id]).toLowerCase()} (${t(KINDS[param.kind])})`)
    return `- "${id}": ${params.join(', ')}`
  })
  const number = (value: number) => new Intl.NumberFormat(lang === 'es' ? 'es-MX' : 'en-US').format(value)
  return fillTemplate(
    TEMPLATES[lang],
    { chat: via === 'chat', mcp: via === 'mcp', worksheet: columns.length > 0, statistics },
    {
      build,
      date,
      size,
      columns: columns.join('\n'),
      example: ['```json', recipeText(aiExample(lang)).trimEnd(), '```'].join('\n'),
      maxSteps: String(MAX_STEPS),
      maxColumns: number(MAX_DATA_COLUMNS),
      maxValues: number(MAX_DATA_VALUES),
      commands: commandsText(lang),
      tests: tests.join('\n'),
      distributions: distributions.join('\n'),
      planned: plannedText(lang),
    },
  )
}
