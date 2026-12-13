// The app in jsdom, as the page starts it (src/main.ts): the interface's WebAssembly, which
// src/test/setup.ts loads, drawn into the document, with stores, an engine and links the test gives.
import userEvent from '@testing-library/user-event'
import learnSummaries from 'virtual:learn-summaries'
import formulaLinks from 'virtual:learn-formulas'
import learnLinks from 'virtual:learn-links'
import guideEn from '../app/rust/guide.en.json'
import guideEs from '../app/rust/guide.es.json'
import { startApp, type Mounted } from '../app/shell'
import type { AppUpdate } from '../app/serviceWorker'
import type { Regional } from '../data/regional'
import { deserialize, serialize, type RecordStore, type WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import type { EngineMessage, EngineRequest } from '../engine/protocol'
import { runRust } from '../node/rustEngine'
import type { SessionStore } from '../output/session'

/** What the engine's worker is to the app. */
export interface WorkerLike {
  onmessage: ((event: { data: EngineMessage }) => void) | null
  onerror: ((event: unknown) => void) | null
  postMessage(request: EngineRequest): void
  terminate(): void
}

export interface AppOptions {
  /** The worksheet the app starts with, as if autosaved. */
  worksheet?: Worksheet
  store?: WorksheetStore
  session?: SessionStore
  regional?: Regional
  author?: string
  follow?: boolean
  updates?: AppUpdate
  /** The engine's worker; by default the Rust engine, run in Node. */
  makeWorker?: () => WorkerLike
}

const mounted: Mounted[] = []

/** Take every app the test started out of the page. */
export function unmountApps(): void {
  for (const app of mounted.splice(0)) app.unmount()
  document.body.replaceChildren()
}

/** A worker that runs each request in the Rust engine in Node, in order, a moment later. */
export function nodeWorker(): WorkerLike {
  const worker: WorkerLike = {
    onmessage: null,
    onerror: null,
    postMessage(request) {
      setTimeout(() => {
        if (request.type !== 'rust') return
        let message: EngineMessage
        try {
          message = { type: 'done', id: request.id, outcome: runRust(request.call) }
        } catch (error) {
          message = { type: 'error', id: request.id, message: error instanceof Error ? error.message : String(error) }
        }
        worker.onmessage?.({ data: message })
      }, 0)
    },
    terminate() {},
  }
  return worker
}

/** A worker that keeps each request until the test answers it. */
export function controlledWorker() {
  const requests: EngineRequest[] = []
  let worker: WorkerLike | null = null
  const makeWorker = () => {
    worker = { onmessage: null, onerror: null, postMessage: (request) => requests.push(request), terminate: () => {} }
    return worker
  }
  const reply = (message: EngineMessage) => worker?.onmessage?.({ data: message })
  const lastRust = () => requests.filter((request) => request.type === 'rust').at(-1) as Extract<EngineRequest, { type: 'rust' }>
  return { makeWorker, requests, reply, lastRust }
}

/** A store that keeps its value in memory. */
export function memoryStore<T>(initial: T | null = null): RecordStore<T> & { value: T | null } {
  const store = {
    value: initial,
    load: async () => store.value,
    save: async (value: T) => {
      store.value = value
    },
  }
  return store
}

/** Start the app in the page; the returned user types and clicks as a person does. */
export function renderApp(options: AppOptions = {}) {
  const user = userEvent.setup()
  const sheet = options.store ?? memoryStore<Worksheet>(options.worksheet ?? null)
  // The app keeps the worksheet as its stored form ({ version: 1, columns }).
  const store = {
    load: async () => {
      const worksheet = await sheet.load()
      return worksheet ? serialize(worksheet) : null
    },
    save: async (value: unknown) => {
      const worksheet = deserialize(value)
      if (worksheet) await sheet.save(worksheet)
    },
    flush: (value: unknown) => {
      const worksheet = deserialize(value)
      // A store without flush saves instead, so a test that flushes is not silently left unsaved.
      if (worksheet) void (sheet.flush ? sheet.flush(worksheet) : sheet.save(worksheet))
    },
  }
  const root = document.createElement('div')
  root.id = 'root'
  document.body.append(root)
  const app = startApp(root, {
    store,
    session: options.session ?? memoryStore(),
    regional: options.regional,
    author: options.author,
    follow: options.follow,
    updates: options.updates,
    makeWorker: options.makeWorker ?? nodeWorker,
    guides: { en: guideEn, es: guideEs },
    learnLinks,
    formulaLinks,
    learnSummaries,
    commit: 'test',
  })
  mounted.push(app)
  return { user, root, app }
}
