// @vitest-environment node
//
// The differential check for recipes in Rust (crates/statlab-data, R5): each command's shape of
// settings (read, written and described), the rules its dialog makes, recipes found in a text,
// each step checked against a worksheet with its defaults filled in, the data a recipe brings,
// whole recipes prepared, and recipe files written. The steps are those of the Help › Examples
// projects, which use every command, and the worksheets theirs and random ones; each is damaged
// thousands of ways, and v1's TypeScript and the Rust must agree on every one. Left out, as the
// Rust's notes say: JSON.parse's own error messages, which are V8's.
import { describe, expect, it } from 'vitest'
import { COMMANDS, readSettings } from '../analyses/commands'
import { columnRef } from '../analyses/source'
import { ANALYSIS_IDS, type AnalysisId } from '../analyses/types'
import { allLeaves } from '../app/menus'
import { int, pick, randomWorksheet } from '../data/differentialInputs'
import { createRandom, type Random } from '../data/random'
import type { Worksheet } from '../data/worksheet'
import { at, damage, expectSame, INFINITY, ODD, parsed, places, PROJECTS, SEED, text } from '../node/differentialProjects'
import { runData } from '../node/rustData'
import type { SavedEntry } from '../output/entries'
import { RECIPE_DEFAULTS } from './defaults'
import { checkStep, jsonInline, parseRecipe, recipeFromEntries, recipeText, type Recipe } from './recipe'
import { prepareRecipe, readRecipeData } from './recipeData'

const WORKSHEETS: Worksheet[] = PROJECTS.map((project) => project.worksheet)
/** Each example step, with the worksheet it ran on. */
const RUNS = PROJECTS.flatMap((project) =>
  project.output.flatMap((entry) => (entry.kind === 'analysis' && entry.source ? [{ step: { command: entry.analysis, settings: entry.source.settings }, worksheet: project.worksheet }] : [])),
)
const STEPS = RUNS.map((run) => run.step)
const COLUMN_NAMES = [...new Set(WORKSHEETS.flatMap((worksheet) => worksheet.columns.map((column) => column.name)))]

/** What a damaged setting may hold instead: the values settings take, right and wrong. */
const SETTING_ODD: unknown[] = [
  ...ODD,
  ...COLUMN_NAMES.slice(0, 12),
  'C1', 'C2', 'C40', 'c3', 'Nope', 'x'.repeat(201), 'rows', 'column', 'number', 'ad', 'rj', 'counts', 'function', 'table', 'cluster', 'stack', 'category', 'total',
  'alphabetical', 'decreasing', 'percent', 'both', 'rbar', 'sbar', 'average-mr', 'median-mr', 'linear', 'connect', 'lower', 'weibull', 'lognormal', 'probability', 'middle', 'se',
  'note', 'command', 'settings',
  { kind: 'number', value: 5 }, { kind: 'number', value: 1 }, { kind: 'number', value: 0.5 }, { kind: 'column', column: 'C1' }, { kind: 'column' }, { kind: 'x' },
  { level: 95, sides: 'two' }, { mean: null, sigma: null }, { mean: [], sigma: [] }, { mean: [10], sigma: [null] },
  [1, 2, 3], [1, 9], [2, 1], [0.5], [1, 2, 3, 4, 5, 6, 7, 8, 9], ['C1', 'C2'], ['C1', 'C1'], [{ id: 'normal', values: [0, 1] }], [{ label: 'Man', column: null }],
  95, 99.99, 99.9, 50, 49, 0.01, 1e9, 1e-12, -0.5, 3, 8, 9, 2.5, 1e6,
]

const runSettings = (id: AnalysisId, json: unknown, worksheet: Worksheet) => runData('settings.read', { id, text: text(json), worksheet })

/** Values at the edges of what settings take: each bound a shape or a dialog sets, either side of it. */
const EDGES: unknown[] = [
  null, true, -1, 0, 1e-12, 1e-13, 0.005, 0.01, 0.5, 0.999, 1, 1.5, 2, 3, 7, 8, 9, 10, 11, 20, 21, 49.999, 50, 95, 99.9, 99.91, 99.99, 100, 100.01, 1e9, 1e9 + 1, INFINITY,
  '', 'C1', 'two', 'x', ...COLUMN_NAMES.slice(0, 6),
]

describe('the shapes of the commands’ settings', () => {
  it('lists the same menu leaves', () => {
    expect(runData('menu.leaves', {})).toEqual([...allLeaves()].map(([id, leaf]) => [id, leaf.phase ?? null]))
  })

  it('describes every command and setting in the same words', () => {
    for (const id of ANALYSIS_IDS) {
      const shape = COMMANDS[id].shape
      const fields = Object.entries(shape.fields).map(([key, field]) => [key, (field as { doc: (inline?: boolean) => string }).doc(true)])
      expect(runData('settings.doc', { id }), id).toEqual({ doc: shape.doc(), inline: shape.doc(true), fields })
    }
  })

  it('leaves out the same defaults', () => {
    for (const id of ANALYSIS_IDS) expect(runData('recipe.defaults', { id }), id).toEqual(RECIPE_DEFAULTS[id])
  })

  it('reads the same settings with every value at the edges', () => {
    let cases = 0
    let read = 0
    for (const { step, worksheet } of RUNS) {
      const id = step.command as AnalysisId
      for (const path of places(step.settings).slice(1)) {
        for (const edge of EDGES) {
          const json = structuredClone(step.settings) as Record<string | number, unknown>
          const parent = at(json, path.slice(0, -1)) as Record<string | number, unknown>
          parent[path[path.length - 1]] = edge
          const typescript = readSettings(id, parsed(text(json)), worksheet)
          expectSame(typescript, runSettings(id, json, worksheet), `${id} ${path.join('.')} = ${String(edge)}`)
          if ('settings' in typescript) read++
          cases++
        }
      }
    }
    expect(read).toBeGreaterThan(cases / 20)
  }, 300_000)

  it('reads the same settings, however damaged, and writes them back the same', () => {
    const random = createRandom(SEED + 11)
    let read = 0
    let cases = 0
    for (const { step, worksheet: own } of RUNS) {
      const id = step.command as AnalysisId
      for (let i = 0; i < 150; i++) {
        const worksheet = random.next() < 0.8 ? own : random.next() < 0.5 ? pick(random, WORKSHEETS) : randomWorksheet(random)
        let json: unknown = step.settings
        for (let k = random.next() < 0.3 ? 0 : int(random, 1, 3); k > 0; k--) json = damage(json, random, SETTING_ODD)
        const source = text(json)
        const typescript = readSettings(id, parsed(source), worksheet)
        expectSame(typescript, runSettings(id, json, worksheet), `${id}\n${source.slice(0, 1000)}`)
        cases++
        if (!('settings' in typescript)) continue
        read++
        const columns: string[] = []
        const written = COMMANDS[id].shape.write(typescript.settings as never, (index) => {
          const ref = columnRef(worksheet, index)
          if (!columns.includes(ref)) columns.push(ref)
          return ref
        })
        expectSame({ json: written, columns }, runData('settings.write', { id, text: text(typescript.settings), worksheet }), `${id} written\n${source.slice(0, 1000)}`)
      }
    }
    expect(read).toBeGreaterThan(cases / 10)
    expect(read).toBeLessThan(cases * 0.8)
  }, 300_000)
})

/** Some text around a recipe, as an assistant or a person might leave it. */
function wrapped(recipe: string, random: Random): string {
  const prose = pick(random, ['', 'Here is your recipe:\n\n', 'Aquí está {el proyecto} [listo]:\n', 'Try this.\n'])
  const after = pick(random, ['', '\n\nRun it with File › Run recipe.', '\n```\nnot closed', '\n{"a": 1}', ' ]'])
  const fence = pick(random, ['```', '```json', '````', '~~~', '   ```', '    ```', '``', '```\t'])
  const close = pick(random, [fence.trim().replace(/json$/, ''), '```', '````', '~~~', '```  ', '``'])
  switch (int(random, 0, 4)) {
    case 0:
      return recipe
    case 1:
      return `${prose}${fence}\n${recipe}\n${close}${after}`
    case 2:
      return `${prose}${recipe}${after}`
    case 3:
      return `${prose}\`\`\`\nnot a recipe\n\`\`\`\n${fence}\n${recipe}\n${close}${after}`
    default:
      return `${prose}${fence}\n${recipe.slice(0, int(random, 0, recipe.length))}\n${close}\r\n${after}`
  }
}

/** A recipe of the examples' steps, perhaps with a description and data. */
function exampleRecipe(random: Random): Recipe {
  const project = pick(random, PROJECTS)
  const recipe = recipeFromEntries(pick(random, ['', 'Shafts', '  Cpk “check”  ']), project.output)
  if (random.next() < 0.5) recipe.description = pick(random, ['Why the lathe drifts', 'x'.repeat(300)])
  if (random.next() < 0.6) recipe.data = { columns: project.worksheet.columns.map(({ name, type, values }) => ({ name, type, values: type === 'date' ? values.map((value) => (typeof value === 'number' ? new Date(value).toISOString().slice(0, 10) : value)) : values })) }
  if (random.next() < 0.3) recipe.steps.splice(int(random, 0, recipe.steps.length), 0, { note: pick(random, ['The lathe was set on Monday.', '  ', '']) })
  return recipe
}

const sameRecipe = (typescript: ReturnType<typeof parseRecipe>, rust: unknown, label: string) => {
  // JSON.parse's own words are V8's: only the kind of a JSON error must agree.
  if ('error' in typescript && typescript.error.kind === 'json') {
    expect((rust as { error?: { kind?: string } }).error?.kind, label).toBe('json')
    return
  }
  expectSame(typescript, rust, label)
}

describe('recipes', () => {
  it('finds the same recipe in a text, however wrapped or damaged', () => {
    const random = createRandom(SEED + 12)
    for (let i = 0; i < 3000; i++) {
      let value: unknown = exampleRecipe(random)
      if (random.next() < 0.5) value = JSON.parse(recipeText(value as Recipe))
      if (random.next() < 0.3) value = { format: 'statlab-recipe', version: 2, ...(value as object) }
      for (let k = int(random, 0, 2); k > 0; k--) value = damage(value, random, [...ODD, 'statlab-recipe', 'statlab-project', 3, '2'])
      const steps = typeof value === 'object' && value !== null && Array.isArray((value as Recipe).steps)
      const recipe = steps && random.next() < 0.5 ? recipeText(value as Recipe) : text(value)
      const source = wrapped(recipe, random)
      sameRecipe(parseRecipe(source), runData('recipe.parse', { text: source }), source.slice(0, 2000))
    }
    for (const source of ['', '  \n', '[]', '{}', '{"steps": []}', '{"data": {}}', '[1]', '"steps"', 'nul', '```\n```', '```\n\n```', '````\n[1]\n```', '~~~\n[{"note": "a"}]\n~~~~', '```\r\n[1]\r\n```', ' ```\n[1]\n``` ', '{"format": "statlab-recipe", "version": 1.5, "steps": [1]}', '{"version": 3e400, "steps": [1]}', `[${'1,'.repeat(250)}1]`]) {
      sameRecipe(parseRecipe(source), runData('recipe.parse', { text: source }), JSON.stringify(source))
    }
  }, 300_000)

  it('checks the same steps, however damaged', () => {
    const random = createRandom(SEED + 13)
    const others = [...allLeaves()].map(([id]) => id).filter((id) => !(ANALYSIS_IDS as readonly string[]).includes(id))
    let ready = 0
    let cases = 0
    for (const { step, worksheet: own } of RUNS) {
      for (let i = 0; i < 120; i++) {
        const worksheet = random.next() < 0.85 ? own : random.next() < 0.5 ? pick(random, WORKSHEETS) : randomWorksheet(random)
        let value: unknown = structuredClone(step)
        // Leave out some of what has a default.
        const defaults = Object.keys(RECIPE_DEFAULTS[step.command as AnalysisId])
        for (const key of defaults) if (random.next() < 0.4) delete (value as { settings: Record<string, unknown> }).settings[key]
        if (random.next() < 0.05) value = { command: step.command }
        if (random.next() < 0.05) value = { command: pick(random, others), settings: {} }
        if (random.next() < 0.05) value = { note: pick(random, ['A note', '  ', 'x'.repeat(100_001), 1]), ...(random.next() < 0.3 ? { command: 'x' } : {}) }
        for (let k = random.next() < 0.3 ? 0 : int(random, 1, 3); k > 0; k--) value = damage(value, random, SETTING_ODD)
        const source = text(value)
        const typescript = checkStep(parsed(source), worksheet)
        expectSame(typescript, runData('recipe.checkStep', { text: source, worksheet }), `${step.command}\n${source.slice(0, 1000)}`)
        if (typescript.ok) ready++
        cases++
      }
    }
    expect(ready).toBeGreaterThan(cases / 10)
  }, 300_000)

  it('reads the same data, however damaged', () => {
    const random = createRandom(SEED + 14)
    const VALUES: unknown[] = [null, '', ' ', 0, -0.5, 1e21, '1.5', ' +.5e3 ', '1.', '-.', '1e', '1e400', '0x10', '١٢', 'abc', true, [], {}, '2026-12-07', ' 2026-12-07T10:20 ', '2026-12-07 10:20:30', '2026-02-30', '2026-12-07T25:00', '20261207', 'x'.repeat(10_001)]
    for (let i = 0; i < 1500; i++) {
      const worksheet = random.next() < 0.5 ? pick(random, WORKSHEETS) : randomWorksheet(random)
      let data: unknown = {
        columns: worksheet.columns.map(({ name, type, values }) => ({
          name: random.next() < 0.1 ? pick(random, ['', ' ', 'x'.repeat(201), name.toUpperCase(), ` ${name} `]) : name,
          type,
          values: values.map((value) => (random.next() < 0.05 ? pick(random, VALUES) : type === 'date' && typeof value === 'number' ? new Date(value).toISOString().slice(0, 16).replace('T', pick(random, ['T', ' '])) : value)),
        })),
      }
      for (let k = int(random, 0, 2); k > 0; k--) data = damage(data, random, [...ODD, ...VALUES, 'numeric', 'text', 'date', 'name', 'values'])
      const source = text(data)
      expectSame(readRecipeData(parsed(source)), runData('recipe.data', { text: source }), source.slice(0, 1000))
    }
  }, 300_000)

  it('prepares the same recipes', () => {
    const random = createRandom(SEED + 15)
    for (let i = 0; i < 300; i++) {
      let recipe: unknown = exampleRecipe(random)
      if (random.next() < 0.5) recipe = damage(recipe, random, SETTING_ODD)
      const value = recipe as Recipe
      if (!Array.isArray(value?.steps)) continue
      const current = pick(random, WORKSHEETS)
      const plain = parsed(text(value)) as Recipe
      expectSame(prepareRecipe(plain, current), runData('recipe.prepare', { text: text(value), worksheet: current }), text(value).slice(0, 1000))
    }
  }, 300_000)

  it('writes the same recipe files', () => {
    const random = createRandom(SEED + 16)
    for (const project of PROJECTS) {
      const entries: SavedEntry[] = project.output
      expectSame(recipeFromEntries('Shafts', entries), runData('recipe.fromEntries', { name: 'Shafts', text: text(entries) }), 'fromEntries')
    }
    for (let i = 0; i < 400; i++) {
      let recipe: unknown = exampleRecipe(random)
      if (random.next() < 0.3) recipe = { ...(recipe as Recipe), data: damage((recipe as Recipe).data ?? { columns: [] }, random) }
      if (random.next() < 0.3) recipe = { ...(recipe as Recipe), steps: [...(recipe as Recipe).steps, damage(pick(random, STEPS), random, SETTING_ODD)] }
      const plain = parsed(text(recipe)) as Recipe
      expect(runData('recipe.text', { text: text(recipe) })).toBe(recipeText(plain))
      const any = damage(plain, random)
      expect(runData('recipe.jsonInline', { text: text(any) })).toBe(jsonInline(parsed(text(any)) as never))
    }
    for (const value of [{ '2': 1, b: 2, '1': 3 }, [], {}, [{}], 'a "', -0, 1e-7, 1e21]) {
      expect(runData('recipe.jsonInline', { text: JSON.stringify(value) })).toBe(jsonInline(value as never))
    }
  }, 300_000)
})
