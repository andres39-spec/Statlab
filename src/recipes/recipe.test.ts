// Recipes: a list of StatLab commands with their settings, columns by name, that runs on the
// worksheet as it is now. Written by StatLab from results, by hand or by an AI assistant, so
// reading one is lenient about where it sits in the text and exact about what it asks for.
import { describe, expect, it } from 'vitest'
import { analysisRun, COMMANDS } from '../analyses/commands'
import { BAD } from '../analyses/shape'
import { ANALYSIS_IDS } from '../analyses/types'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { AnalysisEntry } from '../output/entries'
import type { Localized } from '../i18n/i18n'
import { RECIPE_DEFAULTS } from './defaults'
import { NOTES, RULES } from './docs'
import { checkStep, countSteps, parseRecipe, problemText, recipeFromEntries, recipeText, type Recipe } from './recipe'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }

const sheet: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [25.01, 24.98, 25.03, 25.0, 24.99, 25.02, 25.01, 24.97, 25.0, 25.04] },
    { name: 'Shift', type: 'text', values: ['A', 'A', 'B', 'B', 'A', 'A', 'B', 'B', 'A', 'A'] },
    { name: '', type: 'numeric', values: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] },
  ],
}

const histogram = { command: 'graph.histogram', settings: { columns: ['Diameter'], fit: true } }
const recipe = (steps: unknown[], extra: object = {}) => JSON.stringify({ format: 'statlab-recipe', version: 1, name: 'Shafts', steps, ...extra })

describe('reading a recipe', () => {
  it('reads a recipe file', () => {
    expect(parseRecipe(recipe([histogram]))).toEqual({ recipe: { name: 'Shafts', description: '', steps: [histogram] } })
  })

  it('takes the recipe out of an assistant’s answer, from its first JSON block', () => {
    const answer = [
      'Here is a recipe that checks the shafts:',
      '',
      '```json',
      recipe([histogram]),
      '```',
      '',
      'Step 1 draws a histogram. Another example:',
      '```json',
      '{ "steps": [] }',
      '```',
    ].join('\n')
    expect(parseRecipe(answer)).toEqual({ recipe: { name: 'Shafts', description: '', steps: [histogram] } })
    // A block without a language, or JSON with words around it, works too.
    expect(parseRecipe(`Try this:\n\`\`\`\n${recipe([histogram])}\n\`\`\``)).toHaveProperty('recipe')
    expect(parseRecipe(`Try this: ${recipe([histogram])} and tell me.`)).toHaveProperty('recipe')
  })

  it('takes a list of steps alone, or a recipe without its format line or name', () => {
    expect(parseRecipe(JSON.stringify([histogram]))).toEqual({ recipe: { name: '', description: '', steps: [histogram] } })
    expect(parseRecipe(JSON.stringify({ steps: [histogram] }))).toEqual({ recipe: { name: '', description: '', steps: [histogram] } })
  })

  it('says why text is not a recipe', () => {
    expect(parseRecipe('  \n')).toEqual({ error: { kind: 'empty' } })
    expect(parseRecipe('{ "steps": [ }')).toEqual({ error: { kind: 'json', detail: expect.any(String) } })
    expect(parseRecipe('"histogram"')).toEqual({ error: { kind: 'shape' } })
    expect(parseRecipe(JSON.stringify({ command: 'graph.histogram' }))).toEqual({ error: { kind: 'shape' } })
    expect(parseRecipe(JSON.stringify({ format: 'statlab-project', version: 2, worksheet: {} }))).toEqual({ error: { kind: 'project' } })
    expect(parseRecipe(recipe([histogram], { version: 3 }))).toEqual({ error: { kind: 'newer', version: '3' } })
    expect(parseRecipe(recipe([histogram], { version: '2' }))).toEqual({ error: { kind: 'shape' } })
    expect(parseRecipe(recipe([]))).toEqual({ error: { kind: 'no-steps' } })
    expect(parseRecipe(recipe(new Array(201).fill(histogram)))).toEqual({ error: { kind: 'too-many', max: '200' } })
  })
})

describe('a recipe that is a whole project (version 2)', () => {
  const data = { columns: [{ name: 'Diameter', type: 'numeric', values: [25.01, 24.98] }] }
  const note = { note: 'First we look at the shape of the data.' }

  it('reads its description, its data and the notes between its steps, as written', () => {
    const text = recipe([note, histogram], { version: 2, description: '  Lathe 3, March.  ', data })
    expect(parseRecipe(text)).toEqual({ recipe: { name: 'Shafts', description: 'Lathe 3, March.', steps: [note, histogram], data } })
  })

  it('takes data with no steps, a project to start from', () => {
    expect(parseRecipe(JSON.stringify({ format: 'statlab-recipe', version: 2, name: 'Lot 7', data }))).toEqual({ recipe: { name: 'Lot 7', description: '', steps: [], data } })
    expect(parseRecipe(recipe([], { data }))).toHaveProperty('recipe')
  })

  it('checks a note: text, alone in its step', () => {
    expect(checkStep(note, sheet)).toEqual({ ok: true, kind: 'note', text: note.note })
    expect(checkStep({ note: '  Two\n\nparagraphs.  ' }, sheet)).toEqual({ ok: true, kind: 'note', text: 'Two\n\nparagraphs.' })
    expect(checkStep({ note: '' }, sheet)).toEqual({ ok: false, problems: [{ kind: 'note-text' }] })
    expect(checkStep({ note: 42 }, sheet)).toEqual({ ok: false, problems: [{ kind: 'note-text' }] })
    expect(checkStep({ note: 'x'.repeat(100_001) }, sheet)).toEqual({ ok: false, problems: [{ kind: 'note-text' }] })
    expect(checkStep({ ...note, command: 'graph.histogram' }, sheet)).toEqual({ ok: false, problems: [{ kind: 'step-key', key: 'command' }] })
  })

  it('counts commands apart from notes', () => {
    const checks = [note, histogram, { command: 'graph.boxplot', settings: { columns: ['Bore'] } }, { note: 1 }].map((step) => checkStep(step, sheet))
    expect(countSteps(checks)).toEqual({ commands: 3, ready: 1, notes: 1 })
  })

  it('writes its description and data, a column to a line, and reads back the same', () => {
    const made: Recipe = { name: 'Shafts', description: 'Lathe 3.', steps: [note, histogram], data }
    const text = recipeText(made)
    expect(text).toBe(
      [
        '{',
        '  "format": "statlab-recipe",',
        '  "version": 2,',
        '  "name": "Shafts",',
        '  "description": "Lathe 3.",',
        '  "data": {',
        '    "columns": [',
        '      { "name": "Diameter", "type": "numeric", "values": [25.01, 24.98] }',
        '    ]',
        '  },',
        '  "steps": [',
        '    { "note": "First we look at the shape of the data." },',
        '    { "command": "graph.histogram", "settings": { "columns": ["Diameter"], "fit": true } }',
        '  ]',
        '}',
        '',
      ].join('\n'),
    )
    expect(parseRecipe(text)).toEqual({ recipe: made })
  })
})

describe('checking a step against the worksheet', () => {
  it('fills in the defaults and finds columns by name, whatever their case', () => {
    expect(checkStep({ command: 'graph.histogram', settings: { columns: ['diameter'] } }, sheet)).toEqual({
      ok: true,
      kind: 'analysis',
      id: 'graph.histogram',
      settings: { columns: [0], fit: false },
      columns: ['Diameter'],
    })
    // A column without a name is C1, C2… by its place, as results show it.
    expect(checkStep({ command: 'stat.basic.descriptive', settings: { columns: ['C3'] } }, sheet)).toMatchObject({ ok: true, settings: { columns: [2] }, columns: ['C3'] })
  })

  it('lets a step’s settings replace the defaults, an object or a list as a whole', () => {
    const step = { command: 'stat.control-charts.individuals.i-mr', settings: { columns: ['Diameter'], tests: [1, 2], historical: { mean: [25], sigma: [] } } }
    expect(checkStep(step, sheet)).toMatchObject({
      ok: true,
      settings: { columns: [0], layout: 'column', subgroup: { kind: 'number', value: 1 }, stage: -1, tests: [1, 2], sigma: 'pooled', historical: { mean: [25], sigma: [] } },
    })
  })

  it('names the columns the worksheet lacks', () => {
    expect(checkStep({ command: 'graph.boxplot', settings: { columns: ['Diametre', 'Width'], group: 'Shift' } }, sheet)).toEqual({
      ok: false,
      id: 'graph.boxplot',
      problems: [{ kind: 'columns', names: ['Diametre', 'Width'] }],
    })
  })

  it('says where a setting is wrong, missing or unknown', () => {
    expect(checkStep({ command: 'graph.histogram', settings: { columns: ['Diameter'], fit: 'yes', bins: 10 } }, sheet)).toEqual({
      ok: false,
      id: 'graph.histogram',
      problems: [
        { kind: 'setting', problem: { path: 'bins', kind: 'unknown' } },
        { kind: 'setting', problem: { path: 'fit', kind: 'expected', expected: 'true | false' } },
      ],
    })
    expect(checkStep({ command: 'graph.histogram' }, sheet)).toEqual({
      ok: false,
      id: 'graph.histogram',
      problems: [{ kind: 'setting', problem: { path: 'columns', kind: 'missing', expected: '[column name, …] (1 or more)' } }],
    })
    expect(checkStep({ command: 'graph.histogram', settings: ['Diameter'] }, sheet)).toMatchObject({ ok: false, problems: [{ kind: 'setting', problem: { path: '', kind: 'expected' } }] })
  })

  it('says when settings break the command’s rules', () => {
    const step = { command: 'stat.quality.capability.normal', settings: { columns: ['Diameter'], subgroup: { kind: 'number', value: 1 } } }
    expect(checkStep(step, sheet)).toEqual({ ok: false, id: 'stat.quality.capability.normal', problems: [{ kind: 'rules' }] })
    expect(checkStep({ ...step, settings: { ...step.settings, lsl: 24.9, usl: 25.1 } }, sheet)).toMatchObject({ ok: true })
  })

  it('runs only analyses that exist, and says why not', () => {
    expect(checkStep({ command: 'stat.basic.one-t', settings: {} }, sheet)).toEqual({ ok: false, problems: [{ kind: 'planned', command: 'stat.basic.one-t', phase: 'P2' }] })
    expect(checkStep({ command: 'data.sort', settings: {} }, sheet)).toEqual({ ok: false, problems: [{ kind: 'not-analysis', command: 'data.sort' }] })
    expect(checkStep({ command: 'graph.histogramm' }, sheet)).toEqual({ ok: false, problems: [{ kind: 'unknown-command', command: 'graph.histogramm' }] })
    expect(checkStep({ settings: {} }, sheet)).toEqual({ ok: false, problems: [{ kind: 'no-command' }] })
    expect(checkStep('graph.histogram', sheet)).toEqual({ ok: false, problems: [{ kind: 'no-command' }] })
    expect(checkStep({ ...histogram, comment: 'x' }, sheet)).toEqual({ ok: false, id: 'graph.histogram', problems: [{ kind: 'step-key', key: 'comment' }] })
  })

  it('puts each problem in words, in either language', () => {
    const text = (problem: Parameters<typeof problemText>[0], lang: 'en' | 'es') => {
      const { text: words, vars = {} } = problemText(problem)
      return words[lang].replace(/\{(\w+)\}/g, (_, key: string) => vars[key] ?? `{${key}}`)
    }
    expect(text({ kind: 'columns', names: ['Diametre'] }, 'en')).toBe('The worksheet has no column named “Diametre”.')
    expect(text({ kind: 'columns', names: ['A', 'B'] }, 'es')).toBe('La hoja no tiene columnas llamadas “A”, “B”.')
    expect(text({ kind: 'setting', problem: { path: 'fit', kind: 'expected', expected: 'true | false' } }, 'en')).toBe('“fit” must be true | false.')
    expect(text({ kind: 'setting', problem: { path: 'columns', kind: 'missing', expected: '[column name, …]' } }, 'en')).toBe('“columns” is missing: it takes [column name, …].')
    expect(text({ kind: 'setting', problem: { path: 'bins', kind: 'unknown' } }, 'es')).toBe('“bins” no es una opción de este comando.')
    expect(text({ kind: 'planned', command: 'stat.basic.one-t', phase: 'P2' }, 'en')).toBe('“stat.basic.one-t” is planned for phase P2; StatLab can’t run it yet.')
    expect(text({ kind: 'step-key', key: 'comment' }, 'en')).toBe('A step takes "command" and "settings", or "note" alone, not “comment”.')
    expect(text({ kind: 'note-text' }, 'es')).toBe('"note" debe ser texto, de hasta 100 000 caracteres.')
  })
})

describe('recipes from results', () => {
  const entry = (id: (typeof ANALYSIS_IDS)[number], settings: never): AnalysisEntry => {
    const run = analysisRun(id, sheet, settings, US)
    return { id: `e-${id}`, createdAt: '2026-12-03T10:00:00Z', kind: 'analysis', analysis: id, title: { en: id, es: id }, code: run.script.code, fileName: run.fileName, status: { state: 'running' }, source: run.source }
  }
  const entries = [
    entry('graph.histogram', { columns: [0], fit: true } as never),
    entry('graph.boxplot', { columns: [0], group: 1, showMean: false } as never),
    entry('stat.basic.descriptive', { columns: [2] } as never),
  ]

  it('write each result’s command and its settings, columns by name', () => {
    const made = recipeFromEntries('Shafts', entries)
    expect(made).toEqual({
      name: 'Shafts',
      description: '',
      steps: [
        { command: 'graph.histogram', settings: { columns: ['Diameter'], fit: true } },
        { command: 'graph.boxplot', settings: { columns: ['Diameter'], group: 'Shift', showMean: false } },
        { command: 'stat.basic.descriptive', settings: { columns: ['C3'] } },
      ],
    } satisfies Recipe)
  })

  it('as a file with one step to a line, which reads back and runs the same scripts', () => {
    const text = recipeText(recipeFromEntries('Shafts', entries))
    expect(text).toBe(
      [
        '{',
        '  "format": "statlab-recipe",',
        '  "version": 2,',
        '  "name": "Shafts",',
        '  "steps": [',
        '    { "command": "graph.histogram", "settings": { "columns": ["Diameter"], "fit": true } },',
        '    { "command": "graph.boxplot", "settings": { "columns": ["Diameter"], "group": "Shift", "showMean": false } },',
        '    { "command": "stat.basic.descriptive", "settings": { "columns": ["C3"] } }',
        '  ]',
        '}',
        '',
      ].join('\n'),
    )
    const read = parseRecipe(text)
    if (!('recipe' in read)) throw new Error('not read')
    read.recipe.steps.forEach((step, index) => {
      const checked = checkStep(step, sheet)
      if (!checked.ok || checked.kind !== 'analysis') throw new Error(`step ${index + 1}: ${JSON.stringify(checked)}`)
      expect(analysisRun(checked.id, sheet, checked.settings as never, US).script.code).toBe(entries[index].code)
    })
  })

  it('leave out results that cannot run again', () => {
    const { source: _, ...old } = entries[0]
    expect(recipeFromEntries('', [old, entries[1]]).steps).toHaveLength(1)
  })
})

describe('recipe defaults', () => {
  const find = () => 0

  it('are settings of each command, of the setting’s shape, as its dialog starts', () => {
    for (const id of ANALYSIS_IDS) {
      const { fields } = COMMANDS[id].shape
      for (const [key, value] of Object.entries(RECIPE_DEFAULTS[id])) {
        expect(Object.hasOwn(fields, key), `${id}: ${key}`).toBe(true)
        expect((fields as Record<string, { read: (v: unknown, f: () => number) => unknown }>)[key].read(value, find), `${id}: ${key}`).not.toBe(BAD)
      }
    }
  })

  it('leave a recipe to give the columns, and what no default could guess', () => {
    const required = Object.fromEntries(
      ANALYSIS_IDS.map((id) => [id, Object.keys(COMMANDS[id].shape.fields).filter((key) => !Object.hasOwn(RECIPE_DEFAULTS[id], key))]),
    )
    expect(required).toEqual({
      'stat.basic.descriptive': ['columns'],
      'stat.basic.graphical-summary': ['columns'],
      'stat.basic.normality': ['column'],
      'graph.histogram': ['columns'],
      'graph.boxplot': ['columns'],
      'graph.individual-value': ['columns'],
      'graph.time-series': ['columns'],
      'graph.probability': ['columns'],
      'graph.distribution': ['distributions'],
      'graph.dotplot': ['columns'],
      'graph.interval': ['columns'],
      'graph.scatterplot': ['ys', 'x'],
      'graph.matrix': ['columns'],
      'graph.bubble': ['y', 'x', 'size'],
      'graph.bar': ['bars', 'categories'],
      'graph.pie': ['pies', 'columns'],
      'stat.control-charts.subgroups.xbar-r': ['columns', 'subgroup'],
      'stat.control-charts.subgroups.xbar-s': ['columns', 'subgroup'],
      'stat.control-charts.subgroups.xbar': ['columns', 'subgroup'],
      'stat.control-charts.subgroups.r': ['columns', 'subgroup'],
      'stat.control-charts.subgroups.s': ['columns', 'subgroup'],
      'stat.control-charts.individuals.i-mr': ['columns'],
      'stat.control-charts.individuals.i': ['columns'],
      'stat.control-charts.individuals.mr': ['columns'],
      'stat.control-charts.attributes.p': ['columns', 'subgroup'],
      'stat.control-charts.attributes.np': ['columns', 'subgroup'],
      'stat.control-charts.attributes.c': ['columns'],
      'stat.control-charts.attributes.u': ['columns', 'subgroup'],
      'stat.quality.run-chart': ['columns'],
      'stat.quality.pareto': ['defects'],
      'stat.quality.cause-effect': ['effect', 'branches'],
      'stat.quality.chunky-data': ['columns'],
      'stat.quality.capability.normal': ['columns', 'subgroup'],
      'stat.quality.capability.summary': ['columns', 'subgroup'],
    })
  })

  it('follow each chart’s usual estimate of σ', () => {
    expect(RECIPE_DEFAULTS['stat.control-charts.subgroups.xbar-r'].sigma).toBe('rbar')
    expect(RECIPE_DEFAULTS['stat.control-charts.subgroups.xbar-s'].sigma).toBe('sbar')
    expect(RECIPE_DEFAULTS['stat.control-charts.subgroups.xbar'].sigma).toBe('pooled')
  })
})

describe('recipe documentation', () => {
  it('has every note and rule in both languages', () => {
    for (const id of ANALYSIS_IDS) {
      const fields = Object.keys(COMMANDS[id].shape.fields)
      expect(Object.keys(NOTES[id]).sort(), id).toEqual([...fields].sort())
      for (const note of [...Object.values(NOTES[id]), ...(RULES[id] ? [RULES[id]] : [])] as Localized[]) {
        expect(note.en.trim(), id).not.toBe('')
        expect(note.es.trim(), id).not.toBe('')
      }
      // A command with checks beyond its shape says what they are.
      expect(Boolean(RULES[id]), id).toBe(Boolean(COMMANDS[id].valid))
    }
  })
})
