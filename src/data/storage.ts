import { recordStore } from '../app/rust/statlab_interface'
import type { CellValue, Column, ColumnType, Worksheet } from './worksheet'

/** Versioned JSON form of a worksheet, for autosave and (later) project files. */
export interface StoredWorksheet {
  version: 1
  columns: { name: string; type: ColumnType; values: CellValue[] }[]
}

export function serialize(worksheet: Worksheet): StoredWorksheet {
  return {
    version: 1,
    columns: worksheet.columns.map((column) => ({ name: column.name, type: column.type, values: [...column.values] })),
  }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

const validValue = (value: unknown, type: ColumnType) =>
  value === null || (type === 'text' ? typeof value === 'string' : typeof value === 'number' && Number.isFinite(value))

/** Read stored data back, or null if it is not a valid worksheet. */
export function deserialize(data: unknown): Worksheet | null {
  if (!isRecord(data) || data.version !== 1 || !Array.isArray(data.columns)) return null
  const columns: Column[] = []
  for (const column of data.columns) {
    if (!isRecord(column) || typeof column.name !== 'string' || !Array.isArray(column.values)) return null
    const type = column.type
    if (type !== 'numeric' && type !== 'text' && type !== 'date') return null
    if (!column.values.every((value) => validValue(value, type))) return null
    columns.push({ name: column.name, type, values: column.values as CellValue[] })
  }
  return { columns }
}

/** Where something is kept between visits: the worksheet, or the rest of the project. */
export interface RecordStore<T> {
  load(): Promise<T | null>
  save(value: T): Promise<void>
  /** Save right now, synchronously where possible, as the page closes. */
  flush?(value: T): void
}

/** Where the worksheet is kept between visits. */
export type WorksheetStore = RecordStore<Worksheet>

/** An autosaved value and when it was saved. */
export interface Saved<T> {
  savedAt: number
  value: T
}

/** An autosaved worksheet and when it was saved. */
export interface Autosave {
  savedAt: number
  worksheet: Worksheet
}

/** Read an autosave record. A bare worksheet (saved before records had times) counts as oldest. */
export function readAutosave(data: unknown): Autosave | null {
  if (isRecord(data) && typeof data.savedAt === 'number') {
    const worksheet = deserialize(data.worksheet)
    return worksheet ? { savedAt: data.savedAt, worksheet } : null
  }
  const worksheet = deserialize(data)
  return worksheet ? { savedAt: 0, worksheet } : null
}

export const newestAutosave = <T extends { savedAt: number }>(a: T | null, b: T | null): T | null =>
  !a ? b : !b ? a : b.savedAt > a.savedAt ? b : a

/** How one kind of record is stored: its database key, its backup key, and its JSON form. */
interface RecordFormat<T> {
  key: string
  /** localStorage key of the copy written synchronously as the page closes. */
  backupKey: string
  /** The record as JSON, with its time: { savedAt, ... }. */
  write(value: T, savedAt: number): unknown
  read(data: unknown): Saved<T> | null
}

/**
 * Autosave in the browser's IndexedDB, with a localStorage backup written as the page closes; Rust
 * since R8 (crates/statlab-web/src/ui/autosave.rs), so the interface's WebAssembly must be loaded
 * first. Its methods are wrapped, so they work detached from the object too.
 */
function browserRecord<T>(format: RecordFormat<T>): RecordStore<T> {
  const store = recordStore(format.key, format.backupKey, format.write, format.read)
  return {
    load: () => store.load() as Promise<T | null>,
    save: (value) => store.save(value) as Promise<void>,
    flush: (value) => store.flush(value),
  }
}

/** The worksheet, autosaved in this browser. */
export const browserStore = (): WorksheetStore =>
  browserRecord<Worksheet>({
    key: 'worksheet',
    backupKey: 'statlab.worksheetBackup',
    write: (worksheet, savedAt) => ({ savedAt, worksheet: serialize(worksheet) }),
    read: (data) => {
      const saved = readAutosave(data)
      return saved && { savedAt: saved.savedAt, value: saved.worksheet }
    },
  })

/** Any other part of the project, autosaved in this browser under its own key. */
export const browserRecordStore = <T>(key: string, write: (value: T) => unknown, read: (data: unknown) => T | null): RecordStore<T> =>
  browserRecord<T>({
    key,
    backupKey: `statlab.${key}Backup`,
    write: (value, savedAt) => ({ savedAt, value: write(value) }),
    read: (data) => {
      if (!isRecord(data) || typeof data.savedAt !== 'number') return null
      const value = read(data.value)
      return value === null ? null : { savedAt: data.savedAt, value }
    },
  })
