// What a result needs to run again when its data change: the settings it ran with (columns by
// name), the columns it read and a fingerprint of their contents at the time. The app compares the
// fingerprint with the worksheet as it is now to tell when a result no longer matches its data;
// commands.ts, loaded with the dialogs, rebuilds the script. Kept small, since the app loads it.
import type { Column, Worksheet } from '../data/worksheet'
import { variableName } from './descriptive'
import type { Json } from './shape'

export interface AnalysisSource {
  /** The settings, with every column by name (shape.ts). */
  settings: Json
  /** The columns the analysis reads, by name. */
  columns: string[]
  /** A fingerprint of those columns' names, types and values when it ran. */
  data: string
}

/** How settings name a column: its name, or C1, C2… for a column without one, as results show it. */
export const columnRef = (worksheet: Worksheet, index: number): string => variableName(worksheet, index)

/** The position of the column a name refers to, or -1. Names are unique whatever their case. */
export function findColumn(worksheet: Worksheet, ref: string): number {
  const lower = ref.toLowerCase()
  const named = worksheet.columns.findIndex((column) => column.name.toLowerCase() === lower)
  if (named >= 0) return named
  return worksheet.columns.findIndex((column, index) => !column.name && columnRef(worksheet, index) === ref)
}

/** A 64-bit hash (two 32-bit lanes, after cyrb53), fed piece by piece. */
function hasher() {
  let h1 = 0xdeadbeef
  let h2 = 0x41c6ce57
  return {
    add(text: string) {
      for (let i = 0; i < text.length; i++) {
        const code = text.charCodeAt(i)
        h1 = Math.imul(h1 ^ code, 2654435761)
        h2 = Math.imul(h2 ^ code, 1597334677)
      }
    },
    done(): string {
      h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909)
      h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909)
      return (h2 >>> 0).toString(16).padStart(8, '0') + (h1 >>> 0).toString(16).padStart(8, '0')
    },
  }
}

/** Each column's own hash, kept while the column is (columns are never changed, only replaced). */
const columnHashes = new WeakMap<Column, string>()

function columnHash(column: Column): string {
  let hash = columnHashes.get(column)
  if (hash === undefined) {
    const h = hasher()
    h.add(column.type)
    for (const value of column.values) h.add(value === null ? '\u0002' : `\u0003${String(value)}`)
    hash = h.done()
    columnHashes.set(column, hash)
  }
  return hash
}

/**
 * The fingerprint of the named columns as the worksheet holds them now, or the names it no longer
 * has. Values are hashed exactly (a number as its shortest round-trip text), so any change counts.
 */
export function dataFingerprint(worksheet: Worksheet, refs: readonly string[]): { data: string } | { missing: string[] } {
  const hash = hasher()
  const missing: string[] = []
  for (const ref of refs) {
    const index = findColumn(worksheet, ref)
    if (index < 0) missing.push(ref)
    else hash.add(`\u0001${ref}\u0001${columnHash(worksheet.columns[index])}`)
  }
  return missing.length > 0 ? { missing } : { data: hash.done() }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

/** Plain JSON, no deeper than 12 levels and no more than 20,000 values, as settings are. */
function isJson(value: unknown, depth = 0, budget = { left: 20_000 }): value is Json {
  if (--budget.left < 0 || depth > 12) return false
  if (value === null || typeof value === 'boolean' || typeof value === 'string') return true
  if (typeof value === 'number') return Number.isFinite(value)
  if (Array.isArray(value)) return value.every((item) => isJson(item, depth + 1, budget))
  return isRecord(value) && Object.values(value).every((item) => isJson(item, depth + 1, budget))
}

/** A source read back from a project file; null if anything is missing or wrong. The settings are checked again, against their shape, before they run. */
export function readSource(value: unknown): AnalysisSource | null {
  if (!isRecord(value)) return null
  const { settings, columns, data } = value
  if (!isJson(settings) || typeof data !== 'string' || !/^[0-9a-f]{16}$/.test(data)) return null
  if (!Array.isArray(columns) || columns.length > 1000 || !columns.every((ref) => typeof ref === 'string' && ref.length > 0 && ref.length <= 200)) return null
  return { settings, columns: columns as string[], data }
}
