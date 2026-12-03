import { deserialize, serialize, type StoredWorksheet } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { readEntries, readInfo, type ProjectInfo, type SavedEntry } from '../output/entries'
import { readReportSettings, type ReportSettings } from '../report/settings'

export const PROJECT_EXTENSION = '.statlab'
const FORMAT = 'statlab-project'
/** Version 2 added the output, the project details and the report settings. */
const VERSION = 2

/**
 * A StatLab project file: versioned JSON with everything needed to pick the work up on
 * another computer: the worksheet, the output (results, notes, what was done), the
 * project's details and the report settings.
 */
export interface ProjectFile {
  format: typeof FORMAT
  version: typeof VERSION
  savedAt: string
  /** Who saved it, from Project details; absent if they gave no name. */
  savedBy?: string
  /** The StatLab build that saved it. */
  app: string
  info: ProjectInfo
  worksheet: StoredWorksheet
  output: SavedEntry[]
  report: ReportSettings
}

/** What a project holds. */
export interface ProjectContent {
  worksheet: Worksheet
  info: ProjectInfo
  output: SavedEntry[]
  report: ReportSettings
}

export interface OpenedProject extends ProjectContent {
  savedAt: string | null
  savedBy: string | null
  /** Output entries left out because they were damaged or from a newer StatLab. */
  skipped: number
}

export type ProjectError = 'not-a-project' | 'newer-version' | 'damaged'

export function projectToJson(content: ProjectContent, saved: { now?: Date; savedBy: string; app: string }): string {
  const project: ProjectFile = {
    format: FORMAT,
    version: VERSION,
    savedAt: (saved.now ?? new Date()).toISOString(),
    ...(saved.savedBy.trim() ? { savedBy: saved.savedBy.trim() } : {}),
    app: saved.app,
    info: content.info,
    worksheet: serialize(content.worksheet),
    output: content.output,
    report: content.report,
  }
  return JSON.stringify(project)
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

/** Read a project file of any version up to this one. */
export function parseProject(text: string): OpenedProject | { error: ProjectError } {
  let data: unknown
  try {
    data = JSON.parse(text)
  } catch {
    return { error: 'not-a-project' }
  }
  if (!isRecord(data) || data.format !== FORMAT) return { error: 'not-a-project' }
  const version = data.version
  if (typeof version === 'number' && version > VERSION) return { error: 'newer-version' }
  if (version !== 1 && version !== 2) return { error: 'damaged' }
  const worksheet = deserialize(data.worksheet)
  if (!worksheet) return { error: 'damaged' }
  const { entries, skipped } = readEntries(data.output)
  return {
    worksheet,
    info: readInfo(data.info),
    output: entries,
    report: readReportSettings(data.report),
    savedAt: typeof data.savedAt === 'string' && !Number.isNaN(Date.parse(data.savedAt)) ? data.savedAt : null,
    savedBy: typeof data.savedBy === 'string' && data.savedBy.trim() ? data.savedBy.trim().slice(0, 200) : null,
    skipped,
  }
}
