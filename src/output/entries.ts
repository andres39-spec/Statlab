// The Output pane's log: what was done and found, kept with the project (autosave and .statlab
// files) so a coworker who opens the file sees the same results, notes and history.
import { readSource, type AnalysisSource } from '../analyses/source'
import { isAnalysisId, isAnalysisResult, type AnalysisId, type AnalysisStatus } from '../analyses/types'
import type { MenuLeaf, MenuNode } from '../app/menus'
import type { Localized } from '../i18n/i18n'

interface EntryBase {
  id: string
  /** When it was added, as an ISO date and time. */
  createdAt: string
  /** The name of whoever added it, from Project details, if they gave one. */
  author?: string
}

/** A menu command that is not built yet. Never saved. */
export interface PlannedEntry extends EntryBase {
  kind: 'planned'
  leaf: MenuLeaf
  /** Menus leading to the command, top menu first, ending with the command itself. */
  trail: readonly MenuNode[]
}

/** What a command did, or why it could not. Text in both languages, so the log re-translates. */
export interface MessageEntry extends EntryBase {
  kind: 'message'
  title: Localized
  text: Localized
  vars?: Record<string, string>
  tone: 'info' | 'error'
  /** About this session only (opening, saving, exporting, errors): not saved with the project. */
  transient?: boolean
}

export interface AnalysisEntry extends EntryBase {
  kind: 'analysis'
  analysis: AnalysisId
  title: Localized
  /** The Python that runs (or ran) the analysis, with its data written in, for "Show code". */
  code: string
  fileName: string
  status: AnalysisStatus
  /** The settings and data it ran with, to run it again when the data change; absent before StatLab could. */
  source?: AnalysisSource
  /** When it last ran again on changed data. */
  updatedAt?: string
}

/** A comment someone typed into the output. */
export interface NoteEntry extends EntryBase {
  kind: 'note'
  text: string
  /** When the note was last changed, if it was. */
  editedAt?: string
}

export type OutputEntry = PlannedEntry | MessageEntry | AnalysisEntry | NoteEntry

type WithoutBase<T> = T extends unknown ? Omit<T, keyof EntryBase> : never
/** An entry to add to the log; the log gives it an id, a time and the author. */
export type NewOutputEntry = WithoutBase<OutputEntry>

/** The entries a project keeps. */
export type SavedEntry = MessageEntry | AnalysisEntry | NoteEntry

export const isSaved = (entry: OutputEntry): entry is SavedEntry =>
  entry.kind !== 'planned' && !(entry.kind === 'message' && entry.transient)

/** A new entry id, unique across computers so merged and shared logs never collide. */
export function newEntryId(): string {
  const random =
    typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
      ? crypto.randomUUID()
      : `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`
  return `e-${random}`
}

/** Notes and names longer than this are cut when a file is read, to keep a damaged file from stalling the app. */
const MAX_TEXT = 100_000
const MAX_NAME = 200

/**
 * The entries to save, in order. An analysis still running is saved as interrupted:
 * its result would arrive after the file was written.
 */
export function saveEntries(entries: readonly OutputEntry[]): SavedEntry[] {
  return entries.filter(isSaved).map((entry) =>
    entry.kind === 'analysis' && entry.status.state === 'running'
      ? { ...entry, status: { state: 'failed', reason: 'interrupted', message: '' } }
      : entry,
  )
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)
const isText = (value: unknown, max = MAX_TEXT): value is string => typeof value === 'string' && value.length <= max
const isLocalized = (value: unknown): value is Localized => isRecord(value) && isText(value.en) && isText(value.es)
const isTime = (value: unknown): value is string => isText(value, 40) && !Number.isNaN(Date.parse(value))
const isVars = (value: unknown): value is Record<string, string> =>
  isRecord(value) && Object.values(value).every((item) => isText(item))

function readStatus(value: unknown): AnalysisStatus | null {
  if (!isRecord(value)) return null
  if (value.state === 'done') return isAnalysisResult(value.result) ? { state: 'done', result: value.result } : null
  if (value.state === 'failed') {
    const { reason, message } = value
    if ((reason === 'start' || reason === 'python' || reason === 'result' || reason === 'interrupted') && isText(message)) {
      return { state: 'failed', reason, message }
    }
    return null
  }
  if (value.state === 'running') return { state: 'failed', reason: 'interrupted', message: '' }
  return null
}

/** One saved entry, checked field by field; null if anything is missing or wrong. */
function readEntry(value: unknown): SavedEntry | null {
  if (!isRecord(value) || !isText(value.id, 100) || !value.id || !isTime(value.createdAt)) return null
  if (value.author !== undefined && !isText(value.author, MAX_NAME)) return null
  const base: EntryBase = { id: value.id, createdAt: value.createdAt, ...(value.author ? { author: value.author as string } : {}) }
  switch (value.kind) {
    case 'message': {
      const { title, text, vars, tone } = value
      if (!isLocalized(title) || !isLocalized(text) || (tone !== 'info' && tone !== 'error')) return null
      if (vars !== undefined && !isVars(vars)) return null
      return { ...base, kind: 'message', title, text, tone, ...(vars ? { vars } : {}) }
    }
    case 'analysis': {
      const { analysis, title, code, fileName, updatedAt } = value
      const status = readStatus(value.status)
      if (!isAnalysisId(analysis) || !isLocalized(title) || !isText(code, 50_000_000) || !isText(fileName, MAX_NAME) || !status) return null
      if (updatedAt !== undefined && !isTime(updatedAt)) return null
      // A damaged source only means the result cannot follow its data any more.
      const source = value.source === undefined ? null : readSource(value.source)
      return { ...base, kind: 'analysis', analysis, title, code, fileName, status, ...(source ? { source } : {}), ...(updatedAt ? { updatedAt: updatedAt as string } : {}) }
    }
    case 'note': {
      const { text, editedAt } = value
      if (!isText(text)) return null
      if (editedAt !== undefined && !isTime(editedAt)) return null
      return { ...base, kind: 'note', text, ...(editedAt ? { editedAt: editedAt as string } : {}) }
    }
    default:
      return null
  }
}

/**
 * Saved entries read back from a project file or autosave. Entries that are damaged, or that
 * a newer StatLab wrote in a form this one does not know, are left out and counted.
 */
export function readEntries(data: unknown): { entries: SavedEntry[]; skipped: number } {
  if (!Array.isArray(data)) return { entries: [], skipped: 0 }
  const entries: SavedEntry[] = []
  const seen = new Set<string>()
  let skipped = 0
  for (const item of data) {
    const entry = readEntry(item)
    if (entry && !seen.has(entry.id)) {
      seen.add(entry.id)
      entries.push(entry)
    } else skipped++
  }
  return { entries, skipped }
}

/** The project's title and description, shown on the report's first page. */
export interface ProjectInfo {
  title: string
  description: string
}

export const EMPTY_INFO: ProjectInfo = { title: '', description: '' }

export function readInfo(data: unknown): ProjectInfo {
  if (!isRecord(data)) return EMPTY_INFO
  return {
    title: isText(data.title, 500) ? data.title : '',
    description: isText(data.description) ? data.description : '',
  }
}
