/** A Python script for the engine, and the packages it imports. */
export interface PythonScript {
  code: string
  /** Pyodide packages to load first, such as numpy. */
  packages: readonly string[]
}

/** What a script gave back: its `result` variable as plain data, and what it printed. */
export interface PythonOutcome {
  value: unknown
  stdout: string
}

/** Messages to the engine's worker. */
export type EngineRequest = { type: 'start' } | { type: 'run'; id: number; script: PythonScript }

/** Messages from the engine's worker. */
export type EngineMessage =
  | { type: 'ready' }
  | { type: 'failed'; message: string }
  | { type: 'done'; id: number; outcome: PythonOutcome }
  | { type: 'error'; id: number; message: string }
