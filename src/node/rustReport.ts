// The outputs' Rust in Node: the WebAssembly built into src/report/rust/ by `cargo xtask wasm`
// (crates/statlab-report through crates/statlab-web's `report` feature), loaded from its file.
// src/charts/charts.differential.test.ts runs it beside v1's TypeScript.
import { readFileSync } from 'node:fs'
import { commands, initSync, run } from '../report/rust/statlab_report'

let loaded = false
const load = () => {
  if (loaded) return
  initSync({ module: readFileSync(new URL('../report/rust/statlab_report_bg.wasm', import.meta.url)) })
  loaded = true
}

/** Run an output command in Rust on its input, and give back its output. */
export function runReport(command: string, input: unknown): unknown {
  load()
  return JSON.parse(run(command, JSON.stringify(input)))
}

/** The output commands the Rust runs. */
export function reportCommands(): string[] {
  load()
  return commands()
}
