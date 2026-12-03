// The file for AI assistants: everything an assistant needs to answer with a recipe, made from the
// commands themselves, so it never lists a setting StatLab would refuse.
import { describe, expect, it } from 'vitest'
import { COMMANDS } from '../analyses/commands'
import { ANALYSIS_IDS } from '../analyses/types'
import { allLeaves } from '../app/menus'
import type { Worksheet } from '../data/worksheet'
import { aiFile } from './aiFile'
import { checkStep, parseRecipe } from './recipe'

const day = (d: number) => Date.UTC(2026, 2, d)
const sheet: Worksheet = {
  columns: [
    { name: 'Shift', type: 'text', values: ['A', 'B', 'A', 'C', null] },
    { name: 'Bore', type: 'numeric', values: [10.02, 9.98, 10.01, null, 10.03] },
    { name: 'Made', type: 'date', values: [1, 2, 3, 4, 5].map(day) },
    { name: '', type: 'numeric', values: [4, 5] },
  ],
}
const base = { worksheet: sheet, statistics: false, build: 'abc1234', date: '2026-12-03' }
const en = aiFile({ ...base, lang: 'en' })
const es = aiFile({ ...base, lang: 'es' })

/** The text under a level-2 heading, up to the next one. */
const section = (text: string, heading: string) => {
  const start = text.indexOf(`\n## ${heading}\n`)
  expect(start, heading).toBeGreaterThan(0)
  const end = text.indexOf('\n## ', start + 1)
  return text.slice(start, end < 0 ? undefined : end)
}

describe('the file for AI assistants', () => {
  it('tells the assistant what to do, in the interface language', () => {
    expect(en.startsWith('# StatLab for AI assistants\n')).toBe(true)
    expect(section(en, 'For the assistant')).toContain('```json')
    expect(es.startsWith('# StatLab para asistentes de IA\n')).toBe(true)
    expect(section(es, 'Para el asistente')).toContain('Archivo › Ejecutar receta')
    expect(en).toContain('build abc1234')
    expect(en).toContain('2026-12-03')
  })

  it('lists the columns by name and type, with statistics only when asked', () => {
    const columns = section(en, 'The worksheet')
    expect(columns).toContain('- `Shift`: text; 4 values, 1 missing')
    expect(columns).toContain('- `Bore`: numeric; 4 values, 1 missing')
    expect(columns).toContain('- `Made`: date/time; 5 values, 0 missing')
    expect(columns).toContain('- `C4` (no name): numeric; 2 values, 0 missing')
    expect(columns).not.toContain('mean')
    expect(columns).not.toContain('10.02')
    const withStatistics = section(aiFile({ ...base, lang: 'en', statistics: true }), 'The worksheet')
    expect(withStatistics).toContain('- `Bore`: numeric; 4 values, 1 missing; mean 10.01, standard deviation 0.0216025, minimum 9.98, maximum 10.03')
    expect(withStatistics).toContain('- `Shift`: text; 4 values, 1 missing; 3 distinct values')
    expect(withStatistics).toContain('- `Made`: date/time; 5 values, 0 missing; from 2026-03-01 to 2026-03-05')
    expect(section(aiFile({ ...base, lang: 'es', statistics: true }), 'La hoja')).toContain('- `Bore`: numérica; 4 valores, 1 faltantes; media 10.01, desviación estándar 0.0216025, mínimo 9.98, máximo 10.03')
  })

  it('says when the worksheet is empty', () => {
    expect(section(aiFile({ ...base, worksheet: { columns: [] }, lang: 'en' }), 'The worksheet')).toContain('The worksheet is empty')
  })

  it('gives an example recipe that runs on this worksheet', () => {
    const format = section(en, 'Recipe format')
    const read = parseRecipe(format)
    if (!('recipe' in read)) throw new Error(JSON.stringify(read))
    expect(read.recipe.steps.length).toBeGreaterThan(1)
    for (const step of read.recipe.steps) expect(checkStep(step, sheet)).toMatchObject({ ok: true, columns: ['Bore'] })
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
    for (const text of [en, es]) expect(text).not.toMatch(/minitab|red x|shainin|isoplot|sixpack/i)
  })
})
