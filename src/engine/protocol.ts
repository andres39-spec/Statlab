/** A Python script for the engine, and the packages it imports. */
export interface PythonScript {
  code: string
  /** Pyodide packages to load first, such as numpy. */
  packages: readonly string[]
}

/**
 * A command for the Rust engine (crates/statlab-engine): its menu id, and its input, the
 * variables its Python script starts with, as plain data.
 */
export interface RustCall {
  command: string
  input: unknown
}

/** What a script gave back: its `result` variable as plain data, and what it printed. */
export interface PythonOutcome {
  value: unknown
  stdout: string
}

/** Messages to the engine's worker. */
export type EngineRequest = { type: 'start' } | { type: 'run'; id: number; script: PythonScript } | { type: 'rust'; id: number; call: RustCall }

/** Messages from the engine's worker. */
export type EngineMessage =
  | { type: 'ready' }
  | { type: 'failed'; message: string }
  | { type: 'done'; id: number; outcome: PythonOutcome }
  /**
   * `start`: the engine could not load; `restart`: the Rust engine stopped (a WebAssembly trap)
   * and the worker must be replaced before it runs anything else.
   */
  | { type: 'error'; id: number; message: string; start?: true; restart?: true }
