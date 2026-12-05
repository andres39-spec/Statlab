// The Rust engine in Node: the WebAssembly the browser's worker runs (built into src/engine/rust/
// by `cargo xtask wasm`), loaded from its file. The differential tests run it beside Python; the
// command line moves to it in R7.
import { readFileSync } from 'node:fs'
import type { PythonOutcome, RustCall } from '../engine/protocol'
import { commands, initSync, run } from '../engine/rust/statlab_engine'
import { rustOutcome } from '../engine/rustRun'

let loaded = false
const load = () => {
  if (loaded) return
  initSync({ module: readFileSync(new URL('../engine/rust/statlab_engine_bg.wasm', import.meta.url)) })
  loaded = true
}

/** Run a command in the Rust engine, loading it first if need be. */
export function runRust(call: RustCall): PythonOutcome {
  load()
  return rustOutcome(run, call)
}

/** The commands the Rust engine runs, by their menu id. */
export function rustCommands(): string[] {
  load()
  return commands()
}
