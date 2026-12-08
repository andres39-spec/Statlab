// @vitest-environment node
//
// The analyses' readers and the steps' runner in Rust (crates/statlab-report/src/scripts/, R6)
// against v1's TypeScript. For every Stat and Graph command, on seeded random worksheets and
// settings, the run goes through the Rust engine in Node, and what the engine gives is read the same
// way by both ('build.read'): the same result, key for key and in the same order, or none. So are
// damaged engine outputs: fields missing or of the wrong type, infinities, extra keys, items dropped
// or repeated. (NaN cannot reach a reader: the engine speaks JSON, which has no NaN.) The entries
// `runAnalysisEntry` makes are the same, with the same id and time ('build.entry'): done, failed
// because the result does not read, or failed with the engine's error; and so are those `runSteps`
// makes of a recipe's steps, notes and steps that do not check among them ('build.steps'). Last, the
// three Help › Examples are built end to end in Rust from the engine's outputs ('example.build') and
// give v1's project, report and .statlab file, byte for byte.
import { describe, expect, it } from 'vitest'
import { pick, REGIONALS } from '../data/differentialInputs'
import { createRandom } from '../data/random'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { PythonOutcome } from '../engine/protocol'
import { buildExample, EXAMPLE_AUTHOR, exampleRegional, exampleWorksheet, columnNames } from '../examples/build'
import { EXAMPLES, EXAMPLES_DATE } from '../examples/examples'
import { projectToJson } from '../files/project'
import type { Lang } from '../i18n/i18n'
import { accepted, randomSettings, randomSheet, ranksOf } from '../node/differentialBuilders'
import { damage, SEED, text } from '../node/differentialProjects'
import { differences } from '../node/rustData'
import { runRust } from '../node/rustEngine'
import { runReport } from '../node/rustReport'
import { checkStep } from '../recipes/recipe'
import { runAnalysisEntry, runSteps } from '../recipes/runSteps'
import { analysisRun, COMMANDS } from './commands'
import type { AnalysisId } from './types'

const IDS = Object.keys(COMMANDS) as AnalysisId[]
const CASES = Number(process.env.READER_CASES ?? 30)
const NOW = new Date('2026-12-07T10:20:30.456Z')
const AUTHORS = [undefined, '', 'Ana Ruiz', 'Zoë "Q" 😀']
const APP = 'abc1234'

/** What the engine gave: its output as JSON text, or its error. */
type Output = { value: string } | { error: string }

/** A run of the Rust engine in Node, as the app's engine would answer it. */
function engineOutput(rust: Parameters<typeof runRust>[0]): Output {
  try {
    return { value: JSON.stringify(runRust(rust).value) }
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) }
  }
}

/** The same output as v1's `runScript` gives it, or throws it. */
const outcomeOf = (output: Output): PythonOutcome => {
  if ('error' in output) throw new Error(output.error)
  return { value: JSON.parse(output.value), stdout: '' }
}

interface Case {
  id: AnalysisId
  settings: unknown
  worksheet: Worksheet
  regional: Regional
  ranks: Record<string, number>
}

/** A result read by v1 and by the Rust, compared as the text each writes of it. */
function compareRead(c: Case, value: string, label: string) {
  const run = analysisRun(c.id, c.worksheet, c.settings as never, c.regional)
  let typescript: string | null
  try {
    typescript = JSON.stringify(run.read(JSON.parse(value)) ?? null)
  } catch (error) {
    throw new Error(`${label}: v1's reader throws ${String(error)} on ${value}`)
  }
  const rust = runReport('build.read', { ...c, value }) as { result: string | null }
  if ((rust.result ?? 'null') !== typescript) throw new Error(`${label}: read from ${value}\n  v1:   ${typescript}\n  Rust: ${rust.result}`)
  return typescript !== 'null'
}

/** The entry each makes of one run, with the same id, time and author. */
async function compareEntry(c: Case, output: Output, author: string | undefined, label: string): Promise<'done' | 'result' | 'python'> {
  const entry = await runAnalysisEntry(c.id, c.settings as never, { worksheet: c.worksheet, regional: c.regional, runScript: async () => outcomeOf(output), now: () => NOW, author })
  const typescript = JSON.stringify({ ...entry, id: 'entry-1' })
  const rust = runReport('build.entry', { ...c, output, entryId: 'entry-1', now: NOW.getTime(), author }) as { entry: string }
  if (rust.entry !== typescript) throw new Error(`${label}\n  v1:   ${typescript}\n  Rust: ${rust.entry}`)
  const { status } = entry
  if (status.state === 'done') return 'done'
  if (status.state === 'failed' && (status.reason === 'result' || status.reason === 'python')) return status.reason
  throw new Error(`${label}: v1 leaves the entry ${JSON.stringify(status)}`)
}

/** Engine errors as Python writes them, with the traceback before the last line. */
const ERRORS = ['ValueError: too few values', 'Traceback (most recent call last):\n  File "<exec>", line 3\nZeroDivisionError: division by zero\n', '  \n\t', 'line one\n\nlast line  ']

describe("the analyses' readers and the steps' runner: Rust against v1", () => {
  it.each(IDS)('reads %s and makes its entries as v1 does', async (id) => {
    const random = createRandom(SEED + IDS.indexOf(id) * 6151)
    let built = 0
    const seen = { done: 0, result: 0, python: 0, damagedRead: 0 }
    for (let attempt = 0; built < CASES && attempt < CASES * 40; attempt++) {
      const worksheet = randomSheet(random)
      const regional = pick(random, REGIONALS)
      const settings = accepted(id, randomSettings(id, random, worksheet), worksheet)
      if (settings === null) continue
      built++
      const c: Case = { id, settings, worksheet, regional, ranks: ranksOf(worksheet, regional) }
      const label = `${id}, case ${built}: ${JSON.stringify({ settings, worksheet, regional })}`
      const run = analysisRun(id, worksheet, settings as never, regional)
      const output = engineOutput(run.rust)
      const author = pick(random, AUTHORS)
      seen[await compareEntry(c, output, author, label)]++
      if ('value' in output) {
        compareRead(c, output.value, label)
        // Damaged outputs: each read the same way, and each made into the same entry.
        const value = JSON.parse(output.value)
        for (let k = 0; k < 4; k++) {
          const damaged = text(damage(value, random))
          if (compareRead(c, damaged, `${label} (damaged)`)) seen.damagedRead++
          if (k === 0) seen[await compareEntry(c, { value: damaged }, author, `${label} (damaged: ${damaged})`)]++
        }
      }
      if (built % 5 === 0) seen[await compareEntry(c, { error: pick(random, ERRORS) }, author, `${label} (an engine error)`)]++
    }
    expect(built).toBe(CASES)
    expect(seen.done).toBeGreaterThan(0)
    expect(seen.result).toBeGreaterThan(0)
    expect(seen.python).toBeGreaterThan(0)
    expect(seen.damagedRead).toBeGreaterThan(0)
  })

  it.each(IDS)("runs %s's steps among notes and bad steps as v1 does", async (id) => {
    const random = createRandom(SEED + IDS.indexOf(id) * 4099 + 1)
    let built = 0
    for (let attempt = 0; built < 6 && attempt < 240; attempt++) {
      const worksheet = randomSheet(random)
      const regional = pick(random, REGIONALS)
      const settings = accepted(id, randomSettings(id, random, worksheet), worksheet)
      if (settings === null) continue
      built++
      const saved = analysisRun(id, worksheet, settings as never, regional).source.settings
      const steps: unknown[] = [
        { note: '  Look at the spread first. ' },
        { command: id, settings: saved },
        { command: 'graph.nothing' },
        { note: '' },
        { command: id, settings: damage(saved, random) },
        { command: id, settings: saved, extra: 1 },
        { note: 'Then the centre.', extra: true },
        { command: id, settings: saved },
      ]
      // What the engine gives each step that checks, in order; a failure now and then.
      const outputs: Output[] = []
      for (const step of steps) {
        const check = checkStep(step, worksheet)
        if (!check.ok || check.kind !== 'analysis') continue
        outputs.push(random.next() < 0.2 ? { error: pick(random, ERRORS) } : engineOutput(analysisRun(check.id, worksheet, check.settings as never, regional).rust))
      }
      const author = pick(random, AUTHORS)
      let next = 0
      const entries = await runSteps(
        steps.map((step) => checkStep(step, worksheet)),
        { worksheet, regional, runScript: async () => outcomeOf(outputs[next++]), now: () => NOW, author },
      )
      expect(next).toBe(outputs.length)
      const ids = entries.map((_, i) => `step-${i + 1}`)
      const typescript = JSON.stringify(entries.map((entry, i) => ({ ...entry, id: ids[i] })))
      const rust = runReport('build.steps', { steps, worksheet, regional, ranks: ranksOf(worksheet, regional), outputs, ids, now: NOW.getTime(), author }) as { entries: string }
      if (rust.entries !== typescript) throw new Error(`${id}, case ${built}: ${JSON.stringify({ steps, worksheet })}\n  v1:   ${typescript}\n  Rust: ${rust.entries}`)
    }
    expect(built).toBe(6)
  })

  it('says why it cannot read or run', () => {
    const worksheet = { columns: [{ name: 'A', type: 'numeric', values: [1, 2, 3] }] }
    const input = { id: 'stat.basic.descriptive', settings: { columns: [0] }, worksheet }
    expect(runReport('build.read', { ...input, value: 'null' })).toEqual({ result: null })
    expect(() => runReport('build.read', { ...input, value: '{' })).toThrow("The engine's output")
    expect(() => runReport('build.entry', { ...input, output: { value: '[]' }, entryId: 'x', now: Number.NaN })).toThrow()
    expect(() => runReport('build.entry', { ...input, output: { value: '[]' }, entryId: 'x', now: 8.64e15 + 1 })).toThrow('Invalid time value')
    expect(() => runReport('build.entry', { ...input, output: {}, entryId: 'x', now: 0 })).toThrow('neither value nor error')
    expect(() => runReport('build.steps', { steps: [{ command: 'stat.basic.descriptive', settings: { columns: ['A'] } }], worksheet, outputs: [], now: 0 })).toThrow('Too few engine outputs')
  })
})

describe('Help › Examples built in Rust from the engine', () => {
  it.each(EXAMPLES.flatMap((example) => (['en', 'es'] as Lang[]).map((lang) => [example.id, lang, example] as const)))('builds %s (%s) as v1 does', async (_, lang, example) => {
    const { worksheet } = exampleWorksheet(example, lang)
    const column = columnNames(example, lang)
    const regional = exampleRegional(lang)
    const outputs: Output[] = example.items.flatMap((item) => {
      if (item.kind !== 'step') return []
      const check = checkStep({ command: item.command, settings: item.settings(column, lang) }, worksheet)
      if (!check.ok || check.kind !== 'analysis') throw new Error(`${example.id}: ${item.command} does not check`)
      return [engineOutput(analysisRun(check.id, worksheet, check.settings as never, regional).rust)]
    })
    let next = 0
    const built = await buildExample(example, lang, { runScript: async () => outcomeOf(outputs[next++]), now: EXAMPLES_DATE })
    expect(next).toBe(outputs.length)
    const rust = runReport('example.build', { example: example.id, lang, outputs, ranks: ranksOf(worksheet, regional), now: EXAMPLES_DATE.getTime(), app: APP }) as {
      content: unknown
      report: unknown
      file: string
    }
    expect(differences(built.content, rust.content)).toEqual([])
    expect(differences({ ...built.report, now: built.report.now.toISOString(), learnLink: undefined }, rust.report)).toEqual([])
    expect(rust.file).toBe(projectToJson(built.content, { now: EXAMPLES_DATE, savedBy: EXAMPLE_AUTHOR, app: APP }))
  })

  it('stops where v1 stops: a step the engine fails, and too few outputs', () => {
    const [shafts] = EXAMPLES
    expect(() => runReport('example.build', { example: shafts.id, lang: 'en', outputs: [{ error: 'Traceback\nValueError: no' }] })).toThrow(
      'Example shaft-diameters (en): stat.basic.descriptive failed: {"state":"failed","reason":"python","message":"ValueError: no"}',
    )
    expect(() => runReport('example.build', { example: shafts.id, lang: 'en', outputs: [] })).toThrow('Too few engine outputs')
  })
})
