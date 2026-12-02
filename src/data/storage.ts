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

/** Where the worksheet is kept between visits. */
export interface WorksheetStore {
  load(): Promise<Worksheet | null>
  save(worksheet: Worksheet): Promise<void>
  /** Save right now, synchronously where possible, as the page closes. */
  flush?(worksheet: Worksheet): void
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

export const newestAutosave = (a: Autosave | null, b: Autosave | null): Autosave | null =>
  !a ? b : !b ? a : b.savedAt > a.savedAt ? b : a

const DB_NAME = 'statlab'
const STORE = 'autosave'
const KEY = 'worksheet'
/** Backup written synchronously as the page closes, since an IndexedDB write may not finish in time. */
const BACKUP_KEY = 'statlab.worksheetBackup'
/** Larger worksheets skip the backup: localStorage holds only a few megabytes. */
const BACKUP_MAX_CHARS = 3_000_000

function openDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, 1)
    request.onupgradeneeded = () => request.result.createObjectStore(STORE)
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })
}

function readBackup(): Autosave | null {
  try {
    const text = localStorage.getItem(BACKUP_KEY)
    return text ? readAutosave(JSON.parse(text)) : null
  } catch {
    return null
  }
}

function removeBackup() {
  try {
    localStorage.removeItem(BACKUP_KEY)
  } catch {
    // Storage blocked: nothing to remove.
  }
}

/**
 * Autosave in the browser's IndexedDB: on this computer only, nothing is uploaded.
 * As the page closes, a synchronous localStorage backup covers a write that may not
 * finish; loading takes whichever copy is newer. Fails quietly where storage is
 * blocked (private windows); the worksheet still works.
 */
export function browserStore(): WorksheetStore {
  if (typeof indexedDB === 'undefined') {
    return { load: async () => readBackup()?.worksheet ?? null, save: async () => {} }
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
  const run = <T>(mode: IDBTransactionMode, action: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> =>
    database().then(
      (db) =>
        new Promise<T>((resolve, reject) => {
          const tx = db.transaction(STORE, mode)
          const request = action(tx.objectStore(STORE))
          tx.oncomplete = () => resolve(request.result)
          tx.onerror = tx.onabort = () => reject(tx.error)
        }),
    )

  const save = async (worksheet: Worksheet, savedAt = Date.now()) => {
    try {
      await run('readwrite', (store) => store.put({ savedAt, worksheet: serialize(worksheet) }, KEY))
      if (backupAt !== null && backupAt <= savedAt) {
        removeBackup()
        backupAt = null
      }
    } catch {
      // Not saved; the next change tries again.
    }
  }

  return {
    async load() {
      const stored = await run('readonly', (store) => store.get(KEY)).then(readAutosave, () => null)
      const backup = readBackup()
      backupAt = backup?.savedAt ?? null
      const newest = newestAutosave(stored, backup)
      if (newest && newest === backup) await save(backup.worksheet, backup.savedAt)
      return newest?.worksheet ?? null
    },
    save: (worksheet) => save(worksheet),
    flush(worksheet) {
      const savedAt = Date.now()
      try {
        const text = JSON.stringify({ savedAt, worksheet: serialize(worksheet) })
        if (text.length <= BACKUP_MAX_CHARS) {
          localStorage.setItem(BACKUP_KEY, text)
          backupAt = savedAt
        }
      } catch {
        // Too big or blocked: the IndexedDB save below is the only copy.
      }
      void save(worksheet, savedAt)
    },
  }
}
