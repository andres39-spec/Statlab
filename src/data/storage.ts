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
}

const DB_NAME = 'statlab'
const STORE = 'autosave'
const KEY = 'worksheet'

function openDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, 1)
    request.onupgradeneeded = () => request.result.createObjectStore(STORE)
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })
}

function run<T>(mode: IDBTransactionMode, action: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  return openDb().then(
    (db) =>
      new Promise<T>((resolve, reject) => {
        const tx = db.transaction(STORE, mode)
        const request = action(tx.objectStore(STORE))
        tx.oncomplete = () => {
          db.close()
          resolve(request.result)
        }
        tx.onerror = tx.onabort = () => {
          db.close()
          reject(tx.error)
        }
      }),
  )
}

/**
 * Autosave in the browser's IndexedDB: on this computer only, nothing is uploaded.
 * Fails quietly (private windows, blocked storage); the worksheet still works.
 */
export function browserStore(): WorksheetStore {
  if (typeof indexedDB === 'undefined') {
    return { load: async () => null, save: async () => {} }
  }
  return {
    load: () => run('readonly', (store) => store.get(KEY)).then(deserialize, () => null),
    save: (worksheet) =>
      run('readwrite', (store) => store.put(serialize(worksheet), KEY)).then(
        () => {},
        () => {},
      ),
  }
}
