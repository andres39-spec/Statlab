// Running a recipe where there is no Output pane to show each result as it comes: the examples
// built with the site, the command line and its MCP server, all with Pyodide in Node. Each step
// that passed its check runs in turn, and becomes the same entry the app would log for it: an
// analysis with its result, or a note.
import { analysisRun, type SettingsOf } from '../analyses/commands'
import { finishedStatus, type AnalysisId } from '../analyses/types'
import { commandTitle } from '../app/commandTitle'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { PythonOutcome, PythonScript } from '../engine/protocol'
import { pythonErrorMessage } from '../engine/run'
import { newEntryId, type AnalysisEntry, type SavedEntry } from '../output/entries'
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

/**
 * The steps that passed their check, in recipe order: each analysis run to the end, each note as
 * it was written. `onEntry` hears of each entry as it is made, to say how the run is going.
 */
export async function runSteps(checks: readonly StepCheck[], options: StepRunOptions & { onEntry?: (entry: SavedEntry) => void }): Promise<SavedEntry[]> {
  const entries: SavedEntry[] = []
  for (const check of checks) {
    if (!check.ok) continue
    const entry: SavedEntry =
      check.kind === 'note'
        ? { id: newEntryId(), createdAt: options.now().toISOString(), ...(options.author ? { author: options.author } : {}), kind: 'note', text: check.text }
        : await runAnalysisEntry(check.id, check.settings, options)
    options.onEntry?.(entry)
    entries.push(entry)
  }
  return entries
}
