// What the differential tests of project files and recipes in Rust (crates/statlab-data, R5)
// share: the Help › Examples projects, which use every command, run in the Rust engine as the app
// would save them, and ways to damage a value so that v1's TypeScript and the Rust can be held to
// each other on thousands of broken copies.
import { analysisRun } from '../analyses/commands'
import { finishedStatus } from '../analyses/types'
import { pick } from '../data/differentialInputs'
import type { Random } from '../data/random'
import { columnNames, exampleRegional, exampleWorksheet } from '../examples/build'
import { EXAMPLES } from '../examples/examples'
import type { Lang } from '../i18n/i18n'
import { differences } from './rustData'
import { runRust } from './rustEngine'
import type { SavedEntry } from '../output/entries'
import { checkStep } from '../recipes/recipe'
import type { ProjectContent } from '../files/project'

export const SEED = Number(process.env.SEED ?? 20261207)
export const NOW = Date.UTC(2026, 11, 7, 12, 34, 56, 789)

/** Every example in both languages, its analyses run in Rust, as the project the app would save. */
export function exampleProjects(): ProjectContent[] {
  const projects: ProjectContent[] = []
  for (const example of EXAMPLES) {
    for (const lang of ['en', 'es'] as Lang[]) {
      const { worksheet } = exampleWorksheet(example, lang)
      const column = columnNames(example, lang)
      const output: SavedEntry[] = []
      example.items.forEach((item, index) => {
        const base = { id: `e-${example.id}-${lang}-${index}`, createdAt: new Date(NOW).toISOString(), author: 'StatLab' }
        if (item.kind === 'note') output.push({ ...base, kind: 'note', text: item.text[lang] })
        if (item.kind === 'calculation') {
          output.push({ ...base, kind: 'message', title: { en: 'Calculator', es: 'Calculadora' }, text: { en: 'Made {target}', es: 'Hecha {target}' }, vars: { target: item.column }, tone: 'info' })
        }
        if (item.kind !== 'step') return
        const check = checkStep({ command: item.command, settings: item.settings(column, lang) }, worksheet)
        if (!check.ok || check.kind !== 'analysis') throw new Error(`${example.id}: ${item.command} does not check`)
        const run = analysisRun(check.id, worksheet, check.settings as never, exampleRegional(lang))
        const status = finishedStatus(run, runRust(run.rust).value)
        if (status.state !== 'done') throw new Error(`${example.id}: ${item.command} failed`)
        output.push({ ...base, kind: 'analysis', analysis: check.id, title: { en: item.command, es: item.command }, code: run.script.code, fileName: run.fileName, status, source: run.source })
      })
      projects.push({ worksheet, info: { title: example.title[lang], description: example.summary[lang] }, output, report: { toggled: ['data'], paper: 'auto' } })
    }
  }
  return projects
}

export const PROJECTS = exampleProjects()
export const RESULTS = PROJECTS.flatMap((project) => project.output.flatMap((entry) => (entry.kind === 'analysis' && entry.status.state === 'done' ? [entry.status.result] : [])))

// Values a damaged file might hold where another was expected. Strings that stand for numbers JSON
// cannot write are put back as text afterwards.
export const INFINITY = '\u0000inf', MINUS_INFINITY = '\u0000-inf', MINUS_ZERO = '\u0000-0'
export const KINDS = ['descriptive', 'graphical-summary', 'normality', 'histogram', 'boxplot', 'individual-value', 'time-series', 'control-chart', 'capability', 'run-chart', 'pareto', 'cause-effect', 'chunky', 'probability-plot', 'distribution-plot', 'dotplot', 'interval-plot', 'scatterplot', 'matrix-plot', 'bubble-plot', 'bar-chart', 'pie-chart']
export const ODD: unknown[] = [
  null, true, false, 0, 1, 2, -1, 0.5, 10, 11, 100, 101, 1e21, 2 ** 53, INFINITY, MINUS_INFINITY, MINUS_ZERO,
  '', 'x', '<', '>', 'normal', 'summary', 'mean', 'two', 'lower', 'xbar', 'i', 'done', 'failed', 'running', 'pooled', 'mssd', 'few', 'ci', 'full', '2026-12-07T00:00:00Z',
  [], [null], [1, 2], [[0, 1]], ['a'], {}, { a: 1 }, { value: 0.5, bound: null }, { value: 1, bound: '<' }, ...KINDS,
]

export type Path = (string | number)[]

/** Every place in a value, the value itself first. */
export function places(value: unknown, path: Path = [], out: Path[] = []): Path[] {
  out.push(path)
  if (Array.isArray(value)) value.forEach((item, i) => places(item, [...path, i], out))
  else if (value !== null && typeof value === 'object') for (const [key, item] of Object.entries(value)) places(item, [...path, key], out)
  return out
}

export function at(value: unknown, path: Path): unknown {
  return path.reduce<unknown>((v, key) => (v as Record<string | number, unknown>)[key], value)
}

/** One change somewhere in a copy of the value: a field replaced, removed or added, an item dropped or repeated, a number nudged. */
export function damage(value: unknown, random: Random, oddValues: readonly unknown[] = ODD): unknown {
  const copy = structuredClone(value)
  const all = places(copy)
  const path = pick(random, all)
  const odd = () => structuredClone(pick(random, oddValues))
  if (path.length === 0) return random.next() < 0.5 ? odd() : copy
  const parent = at(copy, path.slice(0, -1)) as Record<string | number, unknown>
  const key = path[path.length - 1]
  const old = parent[key]
  const choice = random.next()
  if (choice < 0.45) parent[key] = odd()
  else if (choice < 0.6) {
    if (Array.isArray(parent)) parent.splice(key as number, 1)
    else delete parent[key]
  } else if (choice < 0.7) {
    if (Array.isArray(parent)) parent.splice(key as number, 0, structuredClone(old))
    else parent[`${String(key)}${pick(random, ['', 'x', '1'])}`] = odd()
  } else if (typeof old === 'number') parent[key] = pick(random, [old + 1, -old, old * 1.5, old - 0.5, Math.round(old) + 1e6, 0])
  else if (Array.isArray(old) && old.length > 0) parent[key] = random.next() < 0.5 ? old.slice(1) : [...old, structuredClone(old[0])]
  else parent[key] = odd()
  return copy
}

/** JSON text for a value, with the numbers JSON.stringify cannot write put back in. */
export const text = (value: unknown) =>
  JSON.stringify(value).replaceAll(`"\\u0000inf"`, '1e400').replaceAll(`"\\u0000-inf"`, '-1e999').replaceAll(`"\\u0000-0"`, '-0')

export const parsed = (source: string): unknown => {
  try {
    return JSON.parse(source)
  } catch {
    return undefined
  }
}

export const expectSame = (typescript: unknown, rust: unknown, label: string) => {
  const found = differences(typescript, rust)
  if (found.length > 0) throw new Error(`${label}\n${found.slice(0, 10).join('\n')}`)
}
