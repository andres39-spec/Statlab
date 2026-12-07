// The worksheet's Rust in Node: the WebAssembly built into src/data/rust/ by `cargo xtask wasm`
// (crates/statlab-data through crates/statlab-web's `data` feature), loaded from its file. The
// differential tests in src/data/*.differential.test.ts run it beside v1's TypeScript.
import { readFileSync } from 'node:fs'
import { commands, initSync, run } from '../data/rust/statlab_data'

let loaded = false
const load = () => {
  if (loaded) return
  initSync({ module: readFileSync(new URL('../data/rust/statlab_data_bg.wasm', import.meta.url)) })
  loaded = true
}

/** Run a worksheet command in Rust on its input, and give back its output. */
export function runData(command: string, input: unknown): unknown {
  load()
  return JSON.parse(run(command, JSON.stringify(input)))
}

/** The worksheet commands the Rust runs. */
export function dataCommands(): string[] {
  load()
  return commands()
}

/**
 * The places where v1's TypeScript result and the Rust's differ. Numbers must be the same number,
 * −0 apart from 0, except that the TypeScript's NaN (or ±∞) is the Rust's null, as JSON writes it;
 * a field the TypeScript leaves undefined is one the Rust leaves out. With `digits`, numbers need
 * only agree to that many significant digits.
 */
export function differences(typescript: unknown, rust: unknown, path = '', digits = Infinity): string[] {
  if (typeof typescript === 'number') {
    if (Object.is(typescript, rust) || (!Number.isFinite(typescript) && rust === null)) return []
    if (typeof rust === 'number' && Math.abs(typescript - rust) <= 10 ** -digits * Math.max(Math.abs(typescript), Math.abs(rust))) return []
    return [`${path}: ${String(typescript)} ≠ ${JSON.stringify(rust)}`]
  }
  if (Array.isArray(typescript)) {
    if (!Array.isArray(rust) || rust.length !== typescript.length) return [`${path}: ${JSON.stringify(typescript)} ≠ ${JSON.stringify(rust)}`]
    return typescript.flatMap((item, i) => differences(item, rust[i], `${path}[${i}]`, digits))
  }
  if (typescript !== null && typeof typescript === 'object') {
    if (rust === null || typeof rust !== 'object' || Array.isArray(rust)) return [`${path}: ${JSON.stringify(typescript)} ≠ ${JSON.stringify(rust)}`]
    const keys = new Set([...Object.keys(typescript), ...Object.keys(rust)])
    return [...keys].flatMap((key) => {
      const [t, r] = [(typescript as Record<string, unknown>)[key], (rust as Record<string, unknown>)[key]]
      return t === undefined && r === undefined ? [] : differences(t, r, `${path}.${key}`, digits)
    })
  }
  return typescript === rust || (typescript === undefined && rust === null) ? [] : [`${path}: ${JSON.stringify(typescript)} ≠ ${JSON.stringify(rust)}`]
}
