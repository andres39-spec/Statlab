// Running a recipe where there is no Output pane to show each result as it comes: the examples
// built with the site and the command line, both with Pyodide in Node. Each step that passed its
// check runs in turn, and becomes the same analysis entry the app would log for it.
import { analysisRun, type SettingsOf } from '../analyses/commands'
import { finishedStatus, type AnalysisId } from '../analyses/types'
import { commandTitle } from '../app/commandTitle'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { PythonOutcome, PythonScript } from '../engine/protocol'
import { pythonErrorMessage } from '../engine/run'
import { newEntryId, type AnalysisEntry } from '../output/entries'
import type { StepCheck } from './recipe'

export interface StepRunOptions {
  worksheet: Worksheet
  regional: Regional
  /** Runs one script in Python and returns its result, or throws a Python error. */
  runScript: (script: PythonScript) => Promise<PythonOutcome>
  /** When each entry is made. */
  now: () => Date
  /** Who signs the entries, if anyone. */
  author?: string
}

/** One analysis, run to the end: done with its result, or failed with the reason. */
export async function runAnalysisEntry(id: AnalysisId, settings: SettingsOf[AnalysisId], options: StepRunOptions): Promise<AnalysisEntry> {
  const run = analysisRun(id, options.worksheet, settings as never, options.regional)
  const entry: AnalysisEntry = {
    id: newEntryId(),
    createdAt: options.now().toISOString(),
    ...(options.author ? { author: options.author } : {}),
    kind: 'analysis',
    analysis: id,
    title: commandTitle(id),
    code: run.script.code,
    fileName: run.fileName,
    status: { state: 'running' },
    source: run.source,
  }
  try {
    const outcome = await options.runScript(run.script)
    return { ...entry, status: finishedStatus(run, outcome.value) }
  } catch (error) {
    return { ...entry, status: { state: 'failed', reason: 'python', message: pythonErrorMessage(error) } }
  }
}

/** The steps that passed their check, run one after another, as analysis entries in recipe order. */
export async function runSteps(checks: readonly StepCheck[], options: StepRunOptions): Promise<AnalysisEntry[]> {
  const entries: AnalysisEntry[] = []
  for (const check of checks) if (check.ok) entries.push(await runAnalysisEntry(check.id, check.settings, options))
  return entries
}
