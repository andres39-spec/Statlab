import { deserialize, serialize, type StoredWorksheet } from '../data/storage'
import type { Worksheet } from '../data/worksheet'

export const PROJECT_EXTENSION = '.statlab'
const FORMAT = 'statlab-project'
const VERSION = 1

/**
 * A StatLab project file: versioned JSON. Today it holds the worksheet; later
 * phases add analyses, graphs and the project workspace next to it.
 */
export interface ProjectFile {
  format: typeof FORMAT
  version: typeof VERSION
  savedAt: string
  worksheet: StoredWorksheet
}

export type ProjectError = 'not-a-project' | 'newer-version' | 'damaged'

export function projectToJson(worksheet: Worksheet, now = new Date()): string {
  const project: ProjectFile = { format: FORMAT, version: VERSION, savedAt: now.toISOString(), worksheet: serialize(worksheet) }
  return JSON.stringify(project)
}

export function parseProject(text: string): { worksheet: Worksheet } | { error: ProjectError } {
  let data: unknown
  try {
    data = JSON.parse(text)
  } catch {
    return { error: 'not-a-project' }
  }
  if (typeof data !== 'object' || data === null || !('format' in data) || data.format !== FORMAT) {
    return { error: 'not-a-project' }
  }
  const version = 'version' in data ? data.version : undefined
  if (typeof version === 'number' && version > VERSION) return { error: 'newer-version' }
  if (version !== VERSION) return { error: 'damaged' }
  const worksheet = deserialize('worksheet' in data ? data.worksheet : undefined)
  return worksheet ? { worksheet } : { error: 'damaged' }
}
