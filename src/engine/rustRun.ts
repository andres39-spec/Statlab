import type { PythonOutcome, RustCall } from './protocol'

/**
 * Run a command in the Rust engine (its `run(command, input)` export, in the browser's worker or
 * in Node) and give back its result as the Python engine would: plain data, with nothing printed.
 */
export function rustOutcome(run: (command: string, input: string) => string, call: RustCall): PythonOutcome {
  return { value: JSON.parse(run(call.command, JSON.stringify(call.input))) as unknown, stdout: '' }
}
