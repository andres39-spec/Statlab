import { browserRecordStore, type RecordStore } from '../data/storage'
import { DEFAULT_REPORT, readReportSettings, type ReportSettings } from '../report/settings'
import { EMPTY_INFO, readEntries, readInfo, type ProjectInfo, type SavedEntry } from './entries'

/** Everything in a project besides the worksheet. */
export interface ProjectSession {
  info: ProjectInfo
  output: SavedEntry[]
  report: ReportSettings
}

export const EMPTY_SESSION: ProjectSession = { info: EMPTY_INFO, output: [], report: DEFAULT_REPORT }

export type SessionStore = RecordStore<ProjectSession>

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

export function readSession(data: unknown): ProjectSession | null {
  if (!isRecord(data)) return null
  return { info: readInfo(data.info), output: readEntries(data.output).entries, report: readReportSettings(data.report) }
}

/** The output, project details and report settings, autosaved in this browser next to the worksheet. */
export const browserSessionStore = (): SessionStore => browserRecordStore<ProjectSession>('session', (session) => session, readSession)
