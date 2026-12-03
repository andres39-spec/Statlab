// The Python engine: Pyodide in a web worker, so long analyses never freeze the page.
// Pyodide and its packages are served by StatLab itself, from /pyodide/<version>/
// (see scripts/pyodide/prepare.mjs), so no code is fetched from another site.
import type { PyodideAPI } from 'pyodide'
import config from './pyodide.json'
import type { EngineMessage, EngineRequest } from './protocol'
import { pythonErrorMessage, runScript } from './run'

const scope = self as unknown as {
  postMessage: (message: EngineMessage) => void
  onmessage: ((event: MessageEvent<EngineRequest>) => void) | null
}
const post = (message: EngineMessage) => scope.postMessage(message)

const indexURL = new URL(`/pyodide/${config.version}/`, self.location.origin).href
let pyodide: Promise<PyodideAPI> | null = null

function start(): Promise<PyodideAPI> {
  pyodide ??= (async () => {
    const module = (await import(/* @vite-ignore */ `${indexURL}pyodide.mjs`)) as typeof import('pyodide')
    return module.loadPyodide({ indexURL })
  })()
  return pyodide
}

/** Requests run one at a time, in order. */
let queue = Promise.resolve()

scope.onmessage = ({ data: request }) => {
  queue = queue.then(async () => {
    let engine: PyodideAPI
    try {
      engine = await start()
    } catch (error) {
      post({ type: 'failed', message: error instanceof Error ? error.message : String(error) })
      return
    }
    if (request.type === 'start') {
      post({ type: 'ready' })
      return
    }
    try {
      post({ type: 'done', id: request.id, outcome: await runScript(engine, request.script) })
    } catch (error) {
      post({ type: 'error', id: request.id, message: pythonErrorMessage(error) })
    }
  })
}
