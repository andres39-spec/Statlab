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

const DB_NAME = 'statlab'
const STORE = 'autosave'
/** Larger records skip the backup: localStorage holds only a few megabytes. */
const BACKUP_MAX_CHARS = 3_000_000

function openDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, 1)
    request.onupgradeneeded = () => request.result.createObjectStore(STORE)
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })
}

/** How one kind of record is stored: its database key, its backup key, and its JSON form. */
interface RecordFormat<T> {
  key: string
  /** localStorage key of the copy written synchronously as the page closes. */
  backupKey: string
  /** The record as JSON, with its time: { savedAt, ... }. */
  write(value: T, savedAt: number): unknown
  read(data: unknown): Saved<T> | null
}

function readBackup<T>(format: RecordFormat<T>): Saved<T> | null {
  try {
    const text = localStorage.getItem(format.backupKey)
    return text ? format.read(JSON.parse(text)) : null
  } catch {
    return null
  }
}

function removeBackup(key: string) {
  try {
    localStorage.removeItem(key)
  } catch {
    // Storage blocked: nothing to remove.
  }
}

/**
 * Autosave in the browser's IndexedDB: on this computer only, nothing is uploaded.
 * As the page closes, a synchronous localStorage backup covers a write that may not
 * finish; loading takes whichever copy is newer. Fails quietly where storage is
 * blocked (private windows); the app still works.
 */
function browserRecord<T>(format: RecordFormat<T>): RecordStore<T> {
  if (typeof indexedDB === 'undefined') {
    return { load: async () => readBackup(format)?.value ?? null, save: async () => {} }
  }
  // One connection for the whole visit, so a save as the page closes starts at once.
  let connection: Promise<IDBDatabase> | null = null
  /** When the backup in localStorage was taken, if there is one. */
  let backupAt: number | null = null
  const database = () => {
    connection ??= openDb().catch((error: unknown) => {
      connection = null
      throw error
    })
    return connection
  }
  const run = <R>(mode: IDBTransactionMode, action: (store: IDBObjectStore) => IDBRequest<R>): Promise<R> =>
    database().then(
      (db) =>
        new Promise<R>((resolve, reject) => {
          const tx = db.transaction(STORE, mode)
          const request = action(tx.objectStore(STORE))
          tx.oncomplete = () => resolve(request.result)
          tx.onerror = tx.onabort = () => reject(tx.error)
        }),
    )

  const save = async (value: T, savedAt = Date.now()) => {
    try {
      await run('readwrite', (store) => store.put(format.write(value, savedAt), format.key))
      if (backupAt !== null && backupAt <= savedAt) {
        removeBackup(format.backupKey)
        backupAt = null
      }
    } catch {
      // Not saved; the next change tries again.
    }
  }

  return {
    async load() {
      const stored = await run('readonly', (store) => store.get(format.key)).then(format.read, () => null)
      const backup = readBackup(format)
      backupAt = backup?.savedAt ?? null
      const newest = newestAutosave(stored, backup)
      if (newest && newest === backup) await save(backup.value, backup.savedAt)
      return newest?.value ?? null
    },
    save: (value) => save(value),
    flush(value) {
      const savedAt = Date.now()
      try {
        const text = JSON.stringify(format.write(value, savedAt))
        if (text.length <= BACKUP_MAX_CHARS) {
          localStorage.setItem(format.backupKey, text)
          backupAt = savedAt
        }
      } catch {
        // Too big or blocked: the IndexedDB save below is the only copy.
      }
      void save(value, savedAt)
    },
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
