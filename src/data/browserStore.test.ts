// Autosave in the browser (crates/statlab-web/src/ui/autosave.rs, v1's browserRecord): IndexedDB
// with a localStorage backup written as the page closes. jsdom has no IndexedDB, so these tests
// give it a small one in memory, with the same order of events: a request's callbacks and a
// transaction's completion come on later tasks.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { browserRecordStore } from './storage'

type Handler = (() => void) | null

class FakeRequest {
  result: unknown = undefined
  error: unknown = null
  onsuccess: Handler = null
  onerror: Handler = null
  onupgradeneeded: Handler = null
}

class FakeDatabase {
  stores = new Map<string, Map<string, unknown>>()
  createObjectStore(name: string) {
    this.stores.set(name, new Map())
  }
  transaction(name: string, mode: string) {
    const data = this.stores.get(name)
    if (!data) throw new Error(`no store ${name}`)
    const tx = {
      oncomplete: null as Handler,
      onerror: null as Handler,
      onabort: null as Handler,
      error: null,
      objectStore: () => ({
        get(key: string) {
          return finish(() => structuredClone(data.get(key)))
        },
        put(value: unknown, key: string) {
          if (mode !== 'readwrite') throw new Error('read-only transaction')
          return finish(() => {
            data.set(key, structuredClone(value))
            return key
          })
        },
      }),
    }
    const finish = (work: () => unknown) => {
      const request = new FakeRequest()
      setTimeout(() => {
        request.result = work()
        setTimeout(() => tx.oncomplete?.())
      })
      return request
    }
    return tx
  }
}

/** An IndexedDB with one database; `failNext` makes the next open fail. */
function fakeIndexedDB() {
  let db: FakeDatabase | null = null
  const factory = {
    opens: 0,
    failNext: false,
    get database() {
      return db
    },
    open(name: string, version: number) {
      expect([name, version]).toEqual(['statlab', 1])
      factory.opens += 1
      const request = new FakeRequest()
      const failing = factory.failNext
      factory.failNext = false
      setTimeout(() => {
        if (failing) {
          request.error = new Error('blocked')
          request.onerror?.()
          return
        }
        if (!db) {
          db = new FakeDatabase()
          request.result = db
          request.onupgradeneeded?.()
        }
        request.result = db
        request.onsuccess?.()
      })
      return request
    },
  }
  return factory
}

const BACKUP = 'statlab.testBackup'
const store = () =>
  browserRecordStore<string>(
    'test',
    (value) => value,
    (data) => (typeof data === 'string' ? data : null),
  )
const stored = (factory: ReturnType<typeof fakeIndexedDB>) => factory.database?.stores.get('autosave')?.get('test')
const backup = () => localStorage.getItem(BACKUP)
const setBackup = (savedAt: number, value: string) => localStorage.setItem(BACKUP, JSON.stringify({ savedAt, value }))
/** Lets the store's own promises and timers run out. */
const settled = () => new Promise((resolve) => setTimeout(resolve, 20))

let factory: ReturnType<typeof fakeIndexedDB>

beforeEach(() => {
  factory = fakeIndexedDB()
  vi.stubGlobal('indexedDB', factory)
  localStorage.clear()
})

afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  localStorage.clear()
})

describe('browser autosave', () => {
  it('saves into IndexedDB and loads it back, with its time', async () => {
    vi.spyOn(Date, 'now').mockReturnValue(1_000)
    await store().save('first')
    expect(stored(factory)).toEqual({ savedAt: 1_000, value: 'first' })
    expect(await store().load()).toBe('first')
    expect(backup()).toBeNull()
  })

  it('loads nothing from an empty database', async () => {
    expect(await store().load()).toBeNull()
  })

  it('opens the database once for the whole visit', async () => {
    const records = store()
    await records.save('a')
    await records.save('b')
    await records.load()
    expect(factory.opens).toBe(1)
  })

  it('takes a newer backup, writes it to the database and removes it', async () => {
    vi.spyOn(Date, 'now').mockReturnValue(100)
    await store().save('older')
    setBackup(200, 'newer')
    expect(await store().load()).toBe('newer')
    expect(stored(factory)).toEqual({ savedAt: 200, value: 'newer' })
    expect(backup()).toBeNull()
  })

  it('keeps an older backup until a later save supersedes it', async () => {
    const now = vi.spyOn(Date, 'now').mockReturnValue(200)
    await store().save('newer')
    setBackup(100, 'older')
    const records = store()
    expect(await records.load()).toBe('newer')
    expect(backup()).not.toBeNull()
    now.mockReturnValue(300)
    await records.save('latest')
    expect(backup()).toBeNull()
  })

  it('as the page closes, writes the backup at once and the database after', async () => {
    vi.spyOn(Date, 'now').mockReturnValue(500)
    const records = store()
    records.flush?.('closing')
    expect(JSON.parse(backup() ?? 'null')).toEqual({ savedAt: 500, value: 'closing' })
    await settled()
    expect(stored(factory)).toEqual({ savedAt: 500, value: 'closing' })
    // Written to the database too, so the backup goes.
    expect(backup()).toBeNull()
  })

  it('skips the backup of a record over 3,000,000 characters', async () => {
    vi.spyOn(Date, 'now').mockReturnValue(500)
    const records = store()
    const big = 'x'.repeat(3_000_001)
    records.flush?.(big)
    expect(backup()).toBeNull()
    await settled()
    expect(stored(factory)).toMatchObject({ value: big })
    // Just under the limit, with its JSON, still fits.
    const fits = 'x'.repeat(3_000_000 - JSON.stringify({ savedAt: 500, value: '' }).length)
    records.flush?.(fits)
    expect(backup()).not.toBeNull()
  })

  it('tries the database again after it failed to open', async () => {
    factory.failNext = true
    const records = store()
    setBackup(100, 'backup')
    // The database could not open: the backup still loads.
    expect(await records.load()).toBe('backup')
    vi.spyOn(Date, 'now').mockReturnValue(300)
    await records.save('saved')
    expect(factory.opens).toBe(2)
    expect(stored(factory)).toEqual({ savedAt: 300, value: 'saved' })
  })

  it('without IndexedDB, loads only a backup and saves nothing', async () => {
    vi.stubGlobal('indexedDB', undefined)
    setBackup(100, 'left earlier')
    const records = store()
    expect(await records.load()).toBe('left earlier')
    localStorage.clear()
    await records.save('ignored')
    records.flush?.('ignored')
    expect(backup()).toBeNull()
    expect(await records.load()).toBeNull()
  })
})
