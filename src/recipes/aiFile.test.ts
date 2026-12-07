// The file for AI assistants: an interview that ends in a whole project StatLab opens and runs,
// and the reference an assistant needs to write it, made from the commands themselves so it never
// lists a setting StatLab would refuse.
import { describe, expect, it } from 'vitest'
import { COMMANDS } from '../analyses/commands'
import { ANALYSIS_IDS, isAnalysisId } from '../analyses/types'
import { allLeaves } from '../app/menus'
import type { Worksheet } from '../data/worksheet'
import type { Lang } from '../i18n/i18n'
import { aiExample } from './aiExample'
import { aiFile, fillTemplate, type AiFileOptions } from './aiFile'
import guideEn from './aiGuide.en.md?raw'
import guideEs from './aiGuide.es.md?raw'
import { parseRecipe } from './recipe'
import { prepareRecipe } from './recipeData'

const day = (d: number) => Date.UTC(2026, 2, d)
const sheet: Worksheet = {
  columns: [
    { name: 'Shift', type: 'text', values: ['A', 'B', 'A', 'C', null] },
    { name: 'Bore', type: 'numeric', values: [10.02, 9.98, 10.01, null, 10.03] },
    { name: 'Made', type: 'date', values: [1, 2, 3, 4, 5].map(day) },
    { name: '', type: 'numeric', values: [4, 5] },
  ],
}
const EMPTY: Worksheet = { columns: [] }
const base = { worksheet: EMPTY, statistics: false, build: 'abc1234', date: '2026-12-03' }
const make = (options: Partial<AiFileOptions> & { lang: Lang }) => aiFile({ ...base, ...options })
const en = make({ lang: 'en' })
const es = make({ lang: 'es' })

const HEADINGS = {
  en: { data: 'The person’s data', file: 'The project file', problems: 'Start from the person’s problem', goals: 'Which analyses answer which question', commands: 'Commands' },
  es: {
    data: 'Los datos de la persona',
    file: 'El archivo del proyecto',
    problems: 'Empezar por el problema de la persona',
    goals: 'Qué análisis responden qué pregunta',
    commands: 'Comandos',
  },
}

/** The text under a level-2 heading, up to the next one. */
const section = (text: string, heading: string) => {
  const start = text.indexOf(`\n## ${heading}\n`)
  expect(start, heading).toBeGreaterThan(0)
  const end = text.indexOf('\n## ', start + 1)
  return text.slice(start, end < 0 ? undefined : end)
}

describe('fillTemplate', () => {
  it('keeps the lines of the blocks whose flags hold, nested, and fills in the values', () => {
    const template = ['a {{x}}', '<!-- if one -->', 'b', '<!-- if !two -->', 'c', '<!-- end -->', '<!-- end -->', '<!-- if two -->', 'd', '<!-- end -->', 'e'].join('\n')
    expect(fillTemplate(template, { one: true, two: false }, { x: '1' })).toBe('a 1\nb\nc\ne')
    expect(fillTemplate(template, { one: false, two: true }, { x: '2' })).toBe('a 2\nd\ne')
    expect(fillTemplate(template, { one: true, two: true }, { x: '3' })).toBe('a 3\nb\nd\ne')
  })

  it('refuses what it doesn’t know, and blocks left open', () => {
    expect(() => fillTemplate('{{nope}}', {}, {})).toThrow('Unknown placeholder: nope')
    expect(() => fillTemplate('<!-- if maybe -->\n<!-- end -->', {}, {})).toThrow('Unknown flag: maybe')
    expect(() => fillTemplate('<!-- if a -->\nx', { a: true }, {})).toThrow('without its <!-- end -->')
    expect(() => fillTemplate('<!-- end -->', {}, {})).toThrow('without its <!-- if -->')
  })

  it('finds the same blocks, placeholders and headings in both languages', () => {
    const shape = (text: string) => [...text.matchAll(/^(<!-- (?:if !?\w+|end) -->|#{1,3} |.*?\{\{\w+\}\})/gm)].map((match) => match[1].replace(/^.*?(\{\{\w+\}\})$/, '$1'))
    expect(shape(guideEs)).toEqual(shape(guideEn))
  })
})

describe('the file for AI assistants', () => {
  it('sets the assistant to interview the person and write their whole project, in the interface language', () => {
    expect(en.startsWith('# StatLab for AI assistants\n\nMade by StatLab SPC (build abc1234) on 2026-12-03.')).toBe(true)
    expect(section(en, 'Your job')).toContain('Never compute, estimate or state results')
    const interview = section(en, 'The interview')
    for (const step of ['Their question', 'The goal', 'The data', 'Check the data back', 'The project', 'The plan', 'Write the project', 'Deliver it', 'Afterwards']) {
      expect(interview).toContain(`**${step}.**`)
    }
    expect(en).toContain('**Privacy:** data you give an AI assistant go to the company that runs it.')
    expect(es.startsWith('# StatLab para asistentes de IA\n\nHecho por StatLab SPC (versión abc1234) el 2026-12-03.')).toBe(true)
    expect(section(es, 'Cómo entregar el proyecto')).toContain('Archivo › Abrir proyecto…')
    for (const text of [en, es]) expect(text).not.toMatch(/\{\{|<!--|\n\n\n/)
  })

  it('tells a chat assistant how to deliver the project, and an MCP client how to run it', () => {
    expect(section(en, 'Delivering the project')).toContain('File › Open project…')
    expect(en).not.toContain('## Using StatLab’s tools')
    const mcp = make({ lang: 'en', via: 'mcp' })
    const tools = section(mcp, 'Using StatLab’s tools')
    for (const tool of ['describe_data', 'check_recipe', 'run_recipe']) expect(tools).toContain(`\`${tool}\``)
    expect(mcp).not.toContain('## Delivering the project')
    expect(mcp).not.toContain('**For you, the person:**')
    expect(section(make({ lang: 'es', via: 'mcp' }), 'Cómo usar las herramientas de StatLab')).toContain('`run_recipe`')
  })

  it('lists the worksheet’s columns by name and type, with statistics only when asked', () => {
    expect(section(en, HEADINGS.en.data)).toContain('StatLab hasn’t seen any data yet')
    const columns = section(make({ lang: 'en', worksheet: sheet }), HEADINGS.en.data)
    expect(columns).toContain('data already in their worksheet (4 columns, 5 rows)')
    expect(columns).toContain('- `Shift`: text; 4 values, 1 missing')
    expect(columns).toContain('- `Bore`: numeric; 4 values, 1 missing')
    expect(columns).toContain('- `Made`: date/time; 5 values, 0 missing')
    expect(columns).toContain('- `C4` (no name): numeric; 2 values, 0 missing')
    expect(columns).toContain('chose not to include summary statistics')
    expect(columns).toContain('write a recipe **without "data"**')
    expect(columns).not.toContain('10.02')
    const withStatistics = section(make({ lang: 'en', worksheet: sheet, statistics: true }), HEADINGS.en.data)
    expect(withStatistics).toContain('- `Bore`: numeric; 4 values, 1 missing; mean 10.01, standard deviation 0.0216025, minimum 9.98, maximum 10.03')
    expect(withStatistics).toContain('- `Shift`: text; 4 values, 1 missing; 3 distinct values')
    expect(withStatistics).toContain('- `Made`: date/time; 5 values, 0 missing; from 2026-03-01 to 2026-03-05')
    expect(withStatistics).not.toContain('chose not to include')
    expect(section(make({ lang: 'es', worksheet: sheet, statistics: true }), HEADINGS.es.data)).toContain(
      '- `Bore`: numérica; 4 valores, 1 faltantes; media 10.01, desviación estándar 0.0216025, mínimo 9.98, máximo 10.03',
    )
    expect(section(make({ lang: 'en', worksheet: sheet, via: 'mcp' }), HEADINGS.en.data)).toContain('pass the same file as `data_file`')
  })

  for (const lang of ['en', 'es'] as const) {
    it(`gives a worked example project that StatLab opens and runs as it stands (${lang})`, () => {
      const read = parseRecipe(section(lang === 'en' ? en : es, HEADINGS[lang].file))
      if (!('recipe' in read)) throw new Error(JSON.stringify(read))
      expect(read.recipe).toEqual({ ...aiExample(lang), steps: aiExample(lang).steps })
      const prepared = prepareRecipe(read.recipe, EMPTY)
      expect(prepared.dataProblems).toEqual([])
      expect(prepared.data?.columns.map((column) => [column.type, column.values.length])).toEqual([
        ['numeric', 20],
        ['text', 20],
        ['date', 20],
      ])
      expect(prepared.checks.every((check) => check.ok)).toBe(true)
      expect(prepared.counts).toEqual({ commands: 3, ready: 3, notes: 5 })
    })

    it(`matches every working command to a question, and names no other (${lang})`, () => {
      const goals = section(lang === 'en' ? en : es, HEADINGS[lang].goals)
      const named = new Set([...goals.matchAll(/`([a-z]+(?:\.[a-z-]+)+)`/g)].map((match) => match[1]))
      for (const id of named) expect(isAnalysisId(id), id).toBe(true)
      expect([...named].sort()).toEqual([...ANALYSIS_IDS].sort())
    })
  }

  /** The situations of “Start from the person’s problem”: each bullet that opens with a bold title. */
  const situations = (text: string, lang: Lang) => section(text, HEADINGS[lang].problems).split('\n').filter((line) => line.startsWith('- **'))
  const commandIds = (text: string) => [...text.matchAll(/`([a-z]+(?:\.[a-z-]+)+)`/g)].map((match) => match[1])

  it('starts from the person’s problem: many shop-floor situations, each with questions and working commands', () => {
    const settings = new Set(ANALYSIS_IDS.flatMap((id) => Object.keys(COMMANDS[id].shape.fields as object)))
    for (const [lang, text, ask, use] of [
      ['en', en, 'Ask: ', 'Use '],
      ['es', es, 'Pregunta: ', 'Usa '],
    ] as const) {
      const listed = situations(text, lang)
      expect(listed.length, lang).toBeGreaterThanOrEqual(35)
      for (const line of listed) {
        expect(line, line).toContain(ask)
        expect(line, line).toContain(use)
        const ids = commandIds(line)
        expect(ids.length, line).toBeGreaterThan(0)
        for (const id of ids) expect(isAnalysisId(id), `${id} in ${line}`).toBe(true)
        for (const [, key] of line.matchAll(/`"(\w+)"/g)) expect(settings.has(key), `${key} in ${line}`).toBe(true)
      }
      expect(section(text, lang === 'en' ? 'The interview' : 'La entrevista')).toContain(`“${HEADINGS[lang].problems}”`)
    }
    // The two languages give the same situations, in the same order, with the same commands.
    expect(situations(es, 'es').map(commandIds)).toEqual(situations(en, 'en').map(commandIds))
    expect(section(en, HEADINGS.en.problems)).toContain('### What StatLab can do for them')
  })

  it('documents every command with every setting, its type and default', () => {
    const commands = section(en, 'Commands')
    for (const id of ANALYSIS_IDS) {
      const start = commands.indexOf(`\`${id}\``)
      expect(start, id).toBeGreaterThan(0)
      const block = commands.slice(start, commands.indexOf('\n### ', start) >>> 0)
      for (const [key, shape] of Object.entries(COMMANDS[id].shape.fields as Record<string, { doc: (inline?: boolean) => string }>)) {
        expect(block, `${id}: ${key}`).toContain(`- \`${key}\`: ${shape.doc(true)}`)
      }
    }
    expect(commands).toContain('### Graph › Histogram\n\n`graph.histogram`')
    expect(commands).toContain('- `columns`: [column name, …] (1 or more); required. Numeric columns, one histogram each.')
    expect(commands).toContain('- `fit`: true | false; default false. Draw the normal curve')
    expect(commands).toContain('[Learn more](https://statlab.cc/learn/')
    expect(commands).toContain('Rules: Subgroups have at least 2 values each')
    expect(section(es, 'Comandos')).toContain('### Gráfica › Histograma')
  })

  it('lists the tests for special causes and the distributions’ parameters', () => {
    expect(section(en, 'Tests for special causes')).toContain('2. 9 points in a row on the same side of the center line')
    expect(section(en, 'Distributions')).toContain('- "normal": mean (any number), standard deviation (positive)')
    expect(section(es, 'Distribuciones')).toContain('- "binomial":')
  })

  it('names the commands that are not built yet, so the assistant does not make them up', () => {
    const planned = section(en, 'Not in StatLab yet')
    expect(planned).toContain('Stat › Basic Statistics, phase P2: 1-sample Z, 1-sample t')
    for (const [id, leaf] of allLeaves()) {
      if (leaf.phase) expect(en, id).not.toContain(`\`${id}\``)
    }
  })

  it('keeps trademarks out', () => {
    for (const text of [en, es, make({ lang: 'en', via: 'mcp' }), guideEn, guideEs]) expect(text).not.toMatch(/minitab|red x|shainin|isoplot|sixpack/i)
  })
})
