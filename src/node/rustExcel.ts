// The Excel Rust in Node: the WebAssembly built into src/files/rust/ by `cargo xtask wasm`
// (crates/statlab-data's workbooks through crates/statlab-web's `excel` feature), loaded from its
// file. src/files/xlsx.differential.test.ts runs it beside v1's TypeScript.
import { readFileSync } from 'node:fs'
import { initSync, readWorkbook, worksheetToXlsx } from '../files/rust/statlab_excel'
import type { WorkbookSheet } from '../files/xlsx'
import type { Worksheet } from '../data/worksheet'

let loaded = false
const load = () => {
  if (loaded) return
  initSync({ module: readFileSync(new URL('../files/rust/statlab_excel_bg.wasm', import.meta.url)) })
  loaded = true
}

/** Every sheet of an .xlsx workbook, read in Rust. */
export function rustReadWorkbook(bytes: Uint8Array): WorkbookSheet[] {
  load()
  return JSON.parse(readWorkbook(bytes)) as WorkbookSheet[]
}

/** The worksheet as an .xlsx workbook, written in Rust. */
export function rustWorksheetToXlsx(worksheet: Worksheet): Uint8Array {
  load()
  return worksheetToXlsx(JSON.stringify(worksheet))
}
